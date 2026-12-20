//! Deciding which theme applies where, and flattening the result.
//!
//! Theme resolution is a business rule, so it happens here rather than inside a
//! rendering adapter. What comes out is a [`LayoutPlan`]: a flat sequence in
//! document order, with theme changes already positioned and already classified
//! as page-breaking or not. An adapter consuming it needs no notion of scope,
//! inheritance, or precedence.

use adocpdf_core::document::{
    AdmonitionKind, Block, BreakKind, ContainerKind, ContentsDepth, Doctype, Document,
    HeadingLevel, InlineNode, InlineText, List, ListKind, Part, QuotationKind, Section, Verbatim,
};
use adocpdf_core::fonts::FontCatalog;
use adocpdf_core::header::Revision;
use adocpdf_core::presentation::{ListPresentation, ParagraphPresentation};
use adocpdf_core::settings::{DocumentSettings, StartAt, TitlePage};
use adocpdf_core::theme::{Theme, ThemeId, ThemeSet, ThemeTransition};
use adocpdf_core::title::Title;

use crate::error::DomainError;

/// One step in a laid-out document.
#[derive(Debug, Clone, PartialEq)]
pub enum PlanItem {
    /// The document title.
    Title(InlineText),
    /// The header on a page of its own: the title and whatever else the header
    /// says, already planned.
    TitlePage(Vec<Self>),
    /// The subtitle, set apart from the title above it.
    Subtitle(InlineText),
    /// Who wrote the document.
    Authors(InlineText),
    /// Which version of the document this is.
    Revision(InlineText),
    /// A place the pages are counted from, or that the footer starts at.
    Mark(PageMark),
    /// The heading of a part of a book, above its chapters.
    Part {
        /// The heading text, its signifier and number included.
        text: Title,
        /// How the table of contents treats it.
        listing: Listing,
    },
    /// The table of contents.
    Contents {
        /// What it is headed, if anything.
        title: Option<InlineText>,
        /// Where its title sits in the document's outline, counted from one.
        depth: u8,
    },
    /// A section heading.
    Heading {
        /// The heading text, with its caption, or its signifier and number.
        text: Title,
        /// How the table of contents treats it.
        listing: Listing,
        /// How deeply it is nested, which is how it is set.
        level: HeadingLevel,
        /// Where it sits in the document's outline, counted from one.
        ///
        /// One more than the heading it is under, whatever the two levels are:
        /// the source may skip one, and a chapter in a part is under a heading
        /// that has none. The two are kept apart so that a chapter is set the
        /// same whether or not its book has parts.
        depth: u8,
    },
    /// A heading that opens no section.
    ///
    /// Kept apart from [`PlanItem::Heading`] rather than flagged on it: the two
    /// are set alike but mean different things, and a flag is something a
    /// consumer can forget to read. A discrete heading must not reach the
    /// document's outline, and the distinction is what says so.
    DiscreteHeading {
        /// The heading text.
        text: InlineText,
        /// How deeply it appears to be nested.
        level: HeadingLevel,
        /// Where it would sit in the document's outline if it were in it.
        ///
        /// At least one below the heading it is under. An engine told it was
        /// any higher would take the sections after it to be inside it, and
        /// leave them without a parent in the outline it is left out of.
        depth: u8,
    },
    /// A paragraph of body text.
    Paragraph {
        /// The paragraph's text.
        text: InlineText,
        /// How the source asked for it to be set.
        presentation: ParagraphPresentation,
    },
    /// Content preserved exactly as written.
    Verbatim(Verbatim),
    /// A break in the flow of the document.
    Break(BreakKind),
    /// A title belonging to the item that follows it.
    BlockTitle(InlineText),
    /// A group of items, set according to what kind of group it is.
    ///
    /// The plan is otherwise flat, and stays flat wherever it can: theme
    /// resolution needs no notion of scope, and flattening is what frees an
    /// adapter from having to model one. Groups are the exception because a
    /// list, an admonition and a sidebar genuinely contain other blocks, and
    /// an adapter given a depth number instead would have to reconstruct the
    /// nesting to emit it — with nothing to catch a depth sequence that made
    /// no sense.
    Group {
        /// What kind of group it is.
        kind: GroupKind,
        /// What it contains, already planned.
        children: Vec<Self>,
    },
    /// The rest of the page. It is the last thing in a group that a page break
    /// closes: the break itself is after the group, and what is drawn around
    /// the group reaches the foot of the page all the same.
    Fill,
    /// Everything after this point is set under a different theme.
    ThemeChange {
        /// The theme now in effect.
        theme: Box<Theme>,
        /// What kind of change it is, and so whether a page break follows.
        transition: ThemeTransition,
    },
}

/// What starts where a [`PlanItem::Mark`] is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageMark {
    /// The count of pages.
    Count,
    /// The footer.
    Footer,
}

/// The page something starts at: so many pages after a place in the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageStart {
    /// Whether the place is where the plan has its mark, rather than the first
    /// page. A mark that is nowhere in the plan is a place the document does
    /// not reach, and what starts there never does.
    pub marked: bool,
    /// How many pages after it.
    pub skipped: u32,
}

/// How the pages of a document are numbered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pagination {
    /// The page numbered one. Those before it have numbers of another kind.
    pub counted_from: PageStart,
    /// The first page with its number at its foot, if any has.
    pub footer_from: Option<PageStart>,
}

/// What a table of contents makes of a heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listing {
    /// The document has no table of contents.
    Unasked,
    /// The table of contents does not go this deep.
    TooDeep,
    /// It is in neither the table of contents nor the outline.
    Hidden,
    /// The table of contents has this as its entry: the heading without its
    /// signifier.
    Entry(InlineText),
}

/// What a [`PlanItem::Group`] is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupKind {
    /// A labelled passage set apart from the text, and its label.
    Admonition(AdmonitionKind, InlineText),
    /// A quotation, with whatever attribution the source supplied.
    Quotation {
        /// Whether it is prose or verse.
        kind: QuotationKind,
        /// Who is being quoted.
        attribution: Option<InlineText>,
        /// The work being quoted from.
        citation: Option<InlineText>,
    },
    /// A container holding other blocks.
    Container(ContainerKind),
    /// A list. Its children are its items, each of them an
    /// [`GroupKind::ListItem`] group.
    List {
        /// What kind of list it is.
        kind: ListKind,
        /// How the source asked for it to be set.
        presentation: ListPresentation,
    },
    /// One item of a list.
    ListItem {
        /// The term this item describes, for a description list.
        term: Option<InlineText>,
        /// The number this item carries, for an ordered list.
        ///
        /// Counted here rather than left to the layout engine, and counted
        /// from whatever start the list declared: a number the renderer did
        /// not choose is a number it cannot promise.
        position: usize,
        /// Whether the item shows a state, and which.
        checkbox: Option<bool>,
    },
}

/// A document flattened into the order it will be laid out in.
#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPlan {
    initial: Theme,
    fonts: FontCatalog,
    pagination: Pagination,
    items: Vec<PlanItem>,
}

impl LayoutPlan {
    /// The theme in effect before the first item.
    #[must_use]
    pub fn initial_theme(&self) -> &Theme {
        &self.initial
    }

    /// The fonts the themes in the plan bring with them.
    #[must_use]
    pub const fn fonts(&self) -> &FontCatalog {
        &self.fonts
    }

    /// How the pages are numbered.
    #[must_use]
    pub const fn pagination(&self) -> Pagination {
        self.pagination
    }

    /// The items, in document order.
    #[must_use]
    pub fn items(&self) -> &[PlanItem] {
        &self.items
    }

    /// How many page breaks the theme changes in this plan force.
    ///
    /// Lets an author be told what a theme choice will do before rendering,
    /// which the theming specification requires.
    #[must_use]
    pub fn forced_page_breaks(&self) -> usize {
        self.items
            .iter()
            .filter(|item| {
                matches!(
                    item,
                    PlanItem::ThemeChange { transition, .. } if transition.forces_page_break()
                )
            })
            .count()
    }
}

/// Resolves themes across a document and flattens it into a plan.
///
/// A section's declared theme applies to that section and everything nested
/// inside it, unless a nested section declares its own. Leaving a section
/// restores the theme that was in effect outside it.
///
/// # Errors
///
/// Returns [`DomainError::UnknownTheme`] when a section names a theme the theme
/// set does not define.
pub fn plan_document(document: &Document, themes: &ThemeSet) -> Result<LayoutPlan, DomainError> {
    let settings = document
        .settings()
        .iter()
        .cloned()
        .fold(themes.default_theme().settings().clone(), |all, setting| {
            all.with(setting)
        });
    let book = document.doctype() == Doctype::Book;
    let apart = book || settings.title_page() == TitlePage::Always;

    let mut planner = Planner {
        current: themes.default_theme().clone(),
        owed: Owed::default(),
        book,
        apart,
        marks: Vec::new(),
        contents: contents_depth(document.body()),
        outline_depth: 0,
        hidden: false,
        group: None,
        items: Vec::new(),
    };

    planner.header(document, &settings);
    let front = FrontMatter {
        apart,
        contents: ContentsPlace::of(document.body()),
    };
    let pagination = planner.paginate(&settings, front);

    let mut rest = document.body();
    if front.contents == ContentsPlace::Top
        && let Some((contents, body)) = rest.split_first()
    {
        planner.walk_block(contents, themes)?;
        rest = body;
    }
    planner.mark(Anchor::Body);
    planner.walk(rest, themes)?;

    Ok(LayoutPlan {
        initial: themes.default_theme().clone(),
        fonts: themes.fonts().clone(),
        pagination,
        items: planner.items,
    })
}

/// Where a document's table of contents is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ContentsPlace {
    Nowhere,
    /// Before the body.
    Top,
    /// In the body, which it may begin.
    Within,
}

impl ContentsPlace {
    fn of(body: &[Block]) -> Self {
        match body {
            [Block::Contents(contents), ..] if contents.is_before_body() => Self::Top,
            _ if contents_depth(body).is_some() => Self::Within,
            _ => Self::Nowhere,
        }
    }
}

/// What a document has before its body.
#[derive(Debug, Clone, Copy)]
struct FrontMatter {
    /// Whether it is set apart from the body, on pages of its own.
    apart: bool,
    contents: ContentsPlace,
}

/// A place in a document that something can start at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Anchor {
    FirstPage,
    Contents,
    AfterContents,
    Body,
}

impl Anchor {
    /// The place `start` names in a document with this front matter, or what
    /// Asciidoctor PDF takes instead where there is no such place.
    fn of(start: StartAt, front: FrontMatter) -> Self {
        if !front.apart {
            // There is nothing before the body to tell from it.
            return Self::FirstPage;
        }
        match (start, front.contents) {
            // With no title page, the first page is whatever there is instead.
            (StartAt::Cover | StartAt::Title, _) => Self::FirstPage,
            (StartAt::Contents, ContentsPlace::Top | ContentsPlace::Within) => Self::Contents,
            (StartAt::AfterContents, ContentsPlace::Within) => Self::AfterContents,
            _ => Self::Body,
        }
    }
}

/// What comes before the next item, and is planned only once there is one.
///
/// Without that, leaving the last themed section of a document would emit a
/// change with nothing after it — and, if the geometry differed, a page break
/// producing a blank final page. A page break is held back for the same
/// reason, and so that a theme change starting a page of its own can stand in
/// for it.
#[derive(Default)]
struct Owed {
    /// Whether the next item begins a new page.
    page: bool,
    /// The theme the next item is set under, if it changes.
    theme: Option<Theme>,
    /// What belongs with the next item and goes on the same page.
    lead: Vec<PlanItem>,
}

/// What has happened so far in the group being planned.
#[derive(Debug, Clone, Copy, Default)]
struct GroupState {
    opened_by_break: bool,
}

/// A group's content, planned but not yet placed.
struct Planned {
    children: Vec<PlanItem>,
    /// Whether a page break opened it, which is for whatever places the group
    /// to make.
    opened_by_break: bool,
    /// What it left owed to whatever follows it.
    owed: Owed,
}

/// Builds the plan while tracking which theme is in effect.
struct Planner {
    current: Theme,
    owed: Owed,
    book: bool,
    /// Whether the header and the contents are apart from the body, on pages of
    /// their own.
    apart: bool,
    /// What starts where, until the place is reached.
    marks: Vec<(Anchor, PageMark)>,
    /// How deep the document's table of contents goes, if it has one.
    contents: Option<ContentsDepth>,
    /// The outline depth of the heading this content is under, zero for none.
    outline_depth: u8,
    /// Whether the section this content is in is kept out of the outline.
    hidden: bool,
    /// The group being planned, if one is.
    group: Option<GroupState>,
    items: Vec<PlanItem>,
}

impl Planner {
    fn set_theme(&mut self, theme: Theme) {
        self.owed.theme = Some(theme);
    }

    /// Asks for what comes next to begin a new page, as far as a book does.
    const fn start_page(&mut self) {
        self.owed.page |= self.book;
    }

    fn push(&mut self, item: PlanItem) {
        self.commit();
        self.items.push(item);
    }

    /// Plans what was held back until something followed it.
    ///
    /// One new page at most: a theme change that alters the page starts one,
    /// and the break is then already made.
    fn commit(&mut self) {
        let owed = std::mem::take(&mut self.owed);
        let transition = owed
            .theme
            .as_ref()
            .map(|theme| ThemeTransition::classify(&self.current, theme));

        let broken = transition.is_some_and(ThemeTransition::forces_page_break);
        if owed.page && !broken {
            if !self.items.is_empty() {
                self.items.push(PlanItem::Break(BreakKind::Page));
            } else if let Some(group) = &mut self.group {
                group.opened_by_break = true;
            }
        }

        if let (Some(theme), Some(transition)) = (owed.theme, transition) {
            if transition.requires_emission() {
                self.items.push(PlanItem::ThemeChange {
                    theme: Box::new(theme.clone()),
                    transition,
                });
            }
            self.current = theme;
        }
        self.items.extend(owed.lead);
    }

    /// Plans the header: the title alone at the top of the first page, or all
    /// of it on a page of its own.
    ///
    /// A document whose header belongs on a page of its own, and is not to have
    /// one, shows no header, which is what Asciidoctor PDF does.
    fn header(&mut self, document: &Document, settings: &DocumentSettings) {
        let Some(title) = document.title() else {
            return;
        };
        if !self.apart {
            self.push(PlanItem::Title(title.whole().clone()));
            return;
        }
        if settings.title_page() == TitlePage::Never {
            return;
        }

        let mut header = Vec::new();
        if !title.main().is_empty() {
            header.push(PlanItem::Title(title.main().clone()));
        }
        if let Some(subtitle) = title.subtitle() {
            header.push(PlanItem::Subtitle(subtitle.clone()));
        }
        if let Some(authors) = settings.authors_line(document.authors()) {
            header.push(PlanItem::Authors(authors));
        }
        if let Some(delimiter) = settings.revision_delimiter()
            && let Some(revision) = revision_line(document.revision(), delimiter)
        {
            header.push(PlanItem::Revision(revision));
        }
        self.push(PlanItem::TitlePage(header));
        self.owed.page = true;
    }

    /// Decides where the count of pages and the footer start, and remembers
    /// the marks to leave on the way.
    fn paginate(&mut self, settings: &DocumentSettings, front: FrontMatter) -> Pagination {
        let coverless = settings.footer_from() == Some(StartAt::Cover);
        let mut start = |start: StartAt, mark: PageMark| {
            let anchor = Anchor::of(start, front);
            let marked = anchor != Anchor::FirstPage;
            if marked {
                self.marks.push((anchor, mark));
            }
            PageStart {
                marked,
                skipped: match start {
                    StartAt::BodyPage(page) => page.get() - 1,
                    _ => 0,
                },
            }
        };
        // A footer asked for from the cover is one asked for from nowhere, and
        // Asciidoctor PDF then loses where the count starts too, unless it is
        // in the body.
        let counted_from = match settings.pages_counted_from() {
            StartAt::Cover | StartAt::Title if coverless => StartAt::Body,
            StartAt::Contents if coverless && front.contents == ContentsPlace::Top => StartAt::Body,
            place => place,
        };
        Pagination {
            counted_from: start(counted_from, PageMark::Count),
            footer_from: settings.footer_from().map(|place| {
                let place = match place {
                    StartAt::Cover => StartAt::Body,
                    place => place,
                };
                start(place, PageMark::Footer)
            }),
        }
    }

    /// Leaves the marks that belong at `anchor` before whatever comes next.
    fn mark(&mut self, anchor: Anchor) {
        let here = self.marks.extract_if(.., |(place, _)| *place == anchor);
        self.owed
            .lead
            .extend(here.map(|(_, mark)| PlanItem::Mark(mark)));
    }

    fn walk(&mut self, blocks: &[Block], themes: &ThemeSet) -> Result<(), DomainError> {
        for block in blocks {
            self.walk_block(block, themes)?;
        }
        Ok(())
    }

    fn walk_block(&mut self, block: &Block, themes: &ThemeSet) -> Result<(), DomainError> {
        match block {
            Block::Paragraph(paragraph) => {
                self.push(PlanItem::Paragraph {
                    text: paragraph.text().clone(),
                    presentation: paragraph.presentation(),
                });
            }
            Block::Heading { text, level } => {
                self.push(PlanItem::DiscreteHeading {
                    text: text.clone(),
                    level: *level,
                    depth: level.get().max(self.outline_depth + 1),
                });
            }
            Block::Part(part) => self.walk_part(part, themes)?,
            Block::Contents(contents) => {
                self.start_page();
                self.mark(Anchor::Contents);
                self.push(PlanItem::Contents {
                    title: contents.title().cloned(),
                    depth: self.outline_depth + 1,
                });
                self.owed.page |= self.apart;
                self.mark(Anchor::AfterContents);
            }
            Block::Section(section) => self.walk_section(section, themes)?,
            Block::Verbatim(verbatim) => self.push(PlanItem::Verbatim(verbatim.clone())),
            Block::Break(BreakKind::Page) => self.owed.page = true,
            Block::Break(kind @ BreakKind::Thematic) => self.push(PlanItem::Break(*kind)),
            Block::Titled { title, block } => {
                self.owed.lead.push(PlanItem::BlockTitle(title.clone()));
                self.walk_block(block, themes)?;
            }
            Block::Admonition(admonition) => {
                self.walk_group(
                    GroupKind::Admonition(admonition.kind(), admonition.caption().clone()),
                    admonition.body(),
                    themes,
                )?;
            }
            Block::Quotation(quotation) => {
                let kind = GroupKind::Quotation {
                    kind: quotation.kind(),
                    attribution: quotation.attribution().cloned(),
                    citation: quotation.citation().cloned(),
                };
                self.walk_group(kind, quotation.body(), themes)?;
            }
            Block::Container(container) => {
                self.walk_group(
                    GroupKind::Container(container.kind()),
                    container.body(),
                    themes,
                )?;
            }
            Block::List(list) => self.walk_list(list, themes)?,
        }
        Ok(())
    }

    /// Plans a group, with a page break at either edge of it.
    ///
    /// A break that closes a group is made after it. One that opens a group is
    /// made twice, as Asciidoctor PDF does: nothing of the group fits before
    /// it, so the group begins a new page, and there it is divided, which
    /// leaves a box with nothing in it. A break that is all there is does both.
    fn walk_group(
        &mut self,
        kind: GroupKind,
        body: &[Block],
        themes: &ThemeSet,
    ) -> Result<(), DomainError> {
        let Planned {
            mut children,
            opened_by_break,
            mut owed,
        } = self.group(body, themes)?;
        let only_a_break = children.is_empty() && owed.page;
        let moved = opened_by_break || only_a_break;
        let titled = (self.owed.lead.iter()).any(|item| matches!(item, PlanItem::BlockTitle(_)));

        match &kind {
            // They draw nothing, so a break inside is as good as beside them.
            GroupKind::Container(ContainerKind::Open | ContainerKind::Abstract) if !titled => {
                self.owed.page |= moved;
                if only_a_break {
                    return Ok(());
                }
            }
            _ => {
                if opened_by_break {
                    children.insert(0, PlanItem::Break(BreakKind::Page));
                }
                // Asciidoctor PDF sets the title of these as part of what they
                // say, which is enough to keep them where they are.
                let holds_its_title = matches!(
                    kind,
                    GroupKind::Admonition(..) | GroupKind::Container(ContainerKind::Abstract)
                );
                self.owed.page |= moved && !(titled && holds_its_title);
            }
        }
        // Who a quotation is from follows what it says, break and all.
        if let GroupKind::Quotation {
            attribution,
            citation,
            ..
        } = &kind
            && (attribution.is_some() || citation.is_some())
            && std::mem::take(&mut owed.page)
        {
            children.push(PlanItem::Break(BreakKind::Page));
        }
        if owed.page {
            children.push(PlanItem::Fill);
        }

        self.push(PlanItem::Group { kind, children });
        self.owed = owed;
        Ok(())
    }

    /// Plans a list and its items.
    ///
    /// Each item's number is counted here, from whatever start the list
    /// declared, rather than left to the layout engine to infer from the text
    /// it was handed.
    ///
    /// A page break is made where it is in an item, whose marker or term stays
    /// on the page before if there is nothing else between. One between two
    /// items goes at the end of the first of them, there being no place between
    /// them to put one.
    fn walk_list(&mut self, list: &List, themes: &ThemeSet) -> Result<(), DomainError> {
        let start = list.presentation().start();
        let mut items: Vec<PlanItem> = Vec::new();
        let mut between = Owed::default();

        for (index, item) in list.items().iter().enumerate() {
            let planned = self.group(item.body(), themes)?;

            if between.page
                && let Some(PlanItem::Group { children, .. }) = items.last_mut()
            {
                children.push(PlanItem::Break(BreakKind::Page));
            }
            let mut children = between.lead;
            if planned.opened_by_break {
                children.push(PlanItem::Break(BreakKind::Page));
            }
            children.extend(planned.children);
            items.push(PlanItem::Group {
                kind: GroupKind::ListItem {
                    term: item.term().cloned(),
                    position: start.position_of(index),
                    checkbox: item.checkbox(),
                },
                children,
            });
            between = planned.owed;
        }

        self.push(PlanItem::Group {
            kind: GroupKind::List {
                kind: list.kind(),
                presentation: list.presentation(),
            },
            children: items,
        });
        self.owed = between;
        Ok(())
    }

    /// Plans a group's content into its own sequence.
    ///
    /// What is owed on entry is set aside, for whoever places the group to
    /// plan before it. Only a section can change the theme, and a section
    /// cannot be nested in a group, so a group's content is always set under
    /// one theme.
    fn group(&mut self, blocks: &[Block], themes: &ThemeSet) -> Result<Planned, DomainError> {
        let owed = std::mem::take(&mut self.owed);
        let items = std::mem::take(&mut self.items);
        let group = self.group.replace(GroupState::default());

        self.walk(blocks, themes)?;

        let state = std::mem::replace(&mut self.group, group);
        Ok(Planned {
            children: std::mem::replace(&mut self.items, items),
            opened_by_break: state.is_some_and(|state| state.opened_by_break),
            owed: std::mem::replace(&mut self.owed, owed),
        })
    }

    /// What the table of contents, if there is one, makes of a heading.
    fn listing(&self, listed: impl FnOnce(ContentsDepth) -> bool, entry: &InlineText) -> Listing {
        match self.contents {
            _ if self.hidden => Listing::Hidden,
            None => Listing::Unasked,
            Some(depth) if listed(depth) => Listing::Entry(without_last_breaks(entry)),
            Some(_) => Listing::TooDeep,
        }
    }

    /// Puts a declared theme into effect, and returns the one to go back to.
    fn enter_theme(
        &mut self,
        declared: Option<&ThemeId>,
        heading: &InlineText,
        themes: &ThemeSet,
    ) -> Result<Theme, DomainError> {
        let outer = self
            .owed
            .theme
            .clone()
            .unwrap_or_else(|| self.current.clone());

        if let Some(id) = declared {
            let theme = themes
                .get(id)
                .ok_or_else(|| DomainError::UnknownTheme {
                    id: id.to_string(),
                    section: heading.to_string(),
                })?
                .clone();
            self.set_theme(theme);
        }
        Ok(outer)
    }

    fn walk_part(&mut self, part: &Part, themes: &ThemeSet) -> Result<(), DomainError> {
        let outer = self.enter_theme(part.theme(), part.heading(), themes)?;

        let number = part
            .number()
            .map(|number| InlineText::new(format!("{number}:")));
        self.start_page();
        self.push(PlanItem::Part {
            text: part
                .title()
                .prefixed(|title| spaced([part.signifier(), number.as_ref(), Some(title)])),
            listing: self.listing(|_| true, &spaced([number.as_ref(), Some(part.heading())])),
        });

        self.outline_depth = 1;
        self.walk(part.body(), themes)?;
        self.outline_depth = 0;

        self.set_theme(outer);
        Ok(())
    }

    fn walk_section(&mut self, section: &Section, themes: &ThemeSet) -> Result<(), DomainError> {
        let outer = self.enter_theme(section.theme(), section.heading(), themes)?;

        // A caption says everything a number would, so it stands alone.
        let number = section.caption().cloned().or_else(|| {
            section
                .number()
                .map(|number| InlineText::new(number.to_string()))
        });
        let level = section.level();
        let enclosing = self.outline_depth;
        let depth = enclosing + 1;
        if level.get() == HeadingLevel::MIN {
            self.start_page();
        }
        let hidden = self.hidden;
        self.hidden |= !section.is_listed();
        self.push(PlanItem::Heading {
            text: section
                .title()
                .prefixed(|title| spaced([section.signifier(), number.as_ref(), Some(title)])),
            listing: self.listing(
                |contents| contents.includes(level),
                &spaced([number.as_ref(), Some(section.heading())]),
            ),
            level,
            depth,
        });

        self.outline_depth = depth;
        self.walk(section.body(), themes)?;
        self.outline_depth = enclosing;
        self.hidden = hidden;

        self.set_theme(outer);
        Ok(())
    }
}

/// The revision as `Version 1.2, 2026-01-02: the remark`, leaving out whatever
/// the source did not give along with what would stand beside it.
fn revision_line(revision: &Revision, delimiter: &InlineText) -> Option<InlineText> {
    let mut nodes = revision.number().map_or_else(Vec::new, |number| {
        spaced([revision.label(), Some(number)]).nodes().to_vec()
    });
    if let Some(date) = revision.date() {
        if !nodes.is_empty() {
            nodes.extend_from_slice(delimiter.nodes());
        }
        nodes.extend_from_slice(date.nodes());
    }
    if let Some(remark) = revision.remark() {
        if !nodes.is_empty() {
            nodes.push(InlineNode::text(": "));
        }
        nodes.extend_from_slice(remark.nodes());
    }
    (!nodes.is_empty()).then(|| InlineText::from_nodes(nodes))
}

/// How deep the table of contents in `blocks` goes, wherever it is.
fn contents_depth(blocks: &[Block]) -> Option<ContentsDepth> {
    blocks.iter().find_map(|block| match block {
        Block::Contents(contents) => Some(contents.depth()),
        Block::Part(part) => contents_depth(part.body()),
        Block::Section(section) => contents_depth(section.body()),
        Block::Admonition(admonition) => contents_depth(admonition.body()),
        Block::Quotation(quotation) => contents_depth(quotation.body()),
        Block::Container(container) => contents_depth(container.body()),
        Block::List(list) => list
            .items()
            .iter()
            .find_map(|item| contents_depth(item.body())),
        Block::Titled { block, .. } => contents_depth(std::slice::from_ref(block)),
        Block::Paragraph(_) | Block::Verbatim(_) | Block::Heading { .. } | Block::Break(_) => None,
    })
}

/// `entry` without the line breaks it ends in, which would put what the table
/// of contents sets after it on a line of its own.
fn without_last_breaks(entry: &InlineText) -> InlineText {
    let nodes = entry.nodes();
    let end = nodes
        .iter()
        .rposition(|node| *node != InlineNode::LineBreak)
        .map_or(0, |last| last + 1);
    InlineText::from_nodes(nodes.iter().take(end).cloned().collect())
}

/// Whichever runs of text there are, one after another with a space between.
fn spaced<'a>(runs: impl IntoIterator<Item = Option<&'a InlineText>>) -> InlineText {
    let mut nodes = Vec::new();
    for run in runs.into_iter().flatten() {
        if !nodes.is_empty() {
            nodes.push(InlineNode::text(" "));
        }
        nodes.extend_from_slice(run.nodes());
    }
    InlineText::from_nodes(nodes)
}

#[cfg(test)]
mod tests {
    use adocpdf_core::document::Paragraph;
    use adocpdf_core::document::Quotation;
    use adocpdf_core::document::TableOfContents;
    use adocpdf_core::geometry::{Margins, PageGeometry};
    use adocpdf_core::header::Author;
    use adocpdf_core::length::Length;
    use adocpdf_core::numbering::{PartNumber, SectionNumber};
    use adocpdf_core::settings::Setting;
    use adocpdf_core::theme::{ThemeId, plain_theme};
    use adocpdf_core::typography::FontFamily;

    use super::*;

    fn text(value: &str) -> InlineText {
        InlineText::new(value)
    }

    fn paragraph(value: &str) -> Block {
        Block::Paragraph(Paragraph::new(text(value)))
    }

    fn section(heading: &str) -> Section {
        Section::new(text(heading), HeadingLevel::new(1).unwrap())
    }

    fn wide_theme() -> Theme {
        let geometry = PageGeometry::new(
            Length::from_millimeters(420.0).unwrap(),
            Length::from_millimeters(297.0).unwrap(),
            Margins::uniform(Length::from_millimeters(20.0).unwrap()),
        )
        .unwrap();
        Theme::new(geometry, plain_theme().typography().clone())
    }

    fn restyled_theme() -> Theme {
        let mut typography = plain_theme().typography().clone();
        typography.text.family = FontFamily::new("Noto Serif").unwrap();
        typography.text.size = Length::from_points(13.0).unwrap();
        Theme::new(*plain_theme().geometry(), typography)
    }

    fn themes() -> ThemeSet {
        ThemeSet::default()
            .with(ThemeId::new("wide").unwrap(), wide_theme())
            .with(ThemeId::new("restyled").unwrap(), restyled_theme())
            .with(ThemeId::new("same").unwrap(), plain_theme())
    }

    fn transitions(plan: &LayoutPlan) -> Vec<ThemeTransition> {
        plan.items()
            .iter()
            .filter_map(|item| match item {
                PlanItem::ThemeChange { transition, .. } => Some(*transition),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn an_unthemed_document_uses_the_default_throughout() {
        let document = Document::new()
            .with_title(text("Report"))
            .with_block(paragraph("Body."));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(plan.initial_theme(), &plain_theme());
        assert!(
            transitions(&plan).is_empty(),
            "nothing overrides the default, so nothing should change"
        );
    }

    #[test]
    fn a_section_theme_applies_to_its_nested_content() {
        let inner = section("Details").with_block(paragraph("Nested body."));
        let outer = section("Overview")
            .with_theme(ThemeId::new("wide").unwrap())
            .with_block(Block::Section(inner));
        let document = Document::new().with_block(Block::Section(outer));

        let plan = plan_document(&document, &themes()).unwrap();

        let PlanItem::ThemeChange { theme, .. } = &plan.items()[0] else {
            panic!("expected the theme change to come before the heading");
        };
        assert_eq!(**theme, wide_theme());
        assert_eq!(
            transitions(&plan).len(),
            1,
            "the nested section inherits, so it must not cause a second change"
        );
    }

    #[test]
    fn a_nested_override_wins_over_its_parent() {
        let inner = section("Details")
            .with_theme(ThemeId::new("restyled").unwrap())
            .with_block(paragraph("Nested body."));
        let outer = section("Overview")
            .with_theme(ThemeId::new("wide").unwrap())
            .with_block(Block::Section(inner));
        let document = Document::new().with_block(Block::Section(outer));

        let plan = plan_document(&document, &themes()).unwrap();
        let changed: Vec<&Theme> = plan
            .items()
            .iter()
            .filter_map(|item| match item {
                PlanItem::ThemeChange { theme, .. } => Some(&**theme),
                _ => None,
            })
            .collect();

        assert_eq!(changed, vec![&wide_theme(), &restyled_theme()]);
    }

    #[test]
    fn leaving_a_themed_section_restores_the_outer_theme() {
        let themed = section("Aside")
            .with_theme(ThemeId::new("wide").unwrap())
            .with_block(paragraph("Aside body."));
        let document = Document::new()
            .with_block(Block::Section(themed))
            .with_block(paragraph("Back to normal."));

        let plan = plan_document(&document, &themes()).unwrap();

        let last_change = plan
            .items()
            .iter()
            .rev()
            .find_map(|item| match item {
                PlanItem::ThemeChange { theme, .. } => Some(&**theme),
                _ => None,
            })
            .expect("the outer theme must be restored");

        assert_eq!(last_change, &plain_theme());
    }

    #[test]
    fn a_themed_section_at_the_end_does_not_emit_a_trailing_change() {
        let themed = section("Appendix")
            .with_theme(ThemeId::new("wide").unwrap())
            .with_block(paragraph("Last words."));
        let document = Document::new().with_block(Block::Section(themed));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(
            transitions(&plan).len(),
            1,
            "restoring a theme with no content after it would leave a blank page"
        );
    }

    #[test]
    fn a_geometry_change_is_planned_as_a_page_break() {
        let themed = section("Wide")
            .with_theme(ThemeId::new("wide").unwrap())
            .with_block(paragraph("Wide body."));
        let document = Document::new().with_block(Block::Section(themed));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(transitions(&plan), vec![ThemeTransition::Page]);
        assert_eq!(plan.forced_page_breaks(), 1);
    }

    #[test]
    fn a_typography_change_is_planned_without_a_page_break() {
        let themed = section("Restyled")
            .with_theme(ThemeId::new("restyled").unwrap())
            .with_block(paragraph("Restyled body."));
        let document = Document::new().with_block(Block::Section(themed));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(transitions(&plan), vec![ThemeTransition::TypographyOnly]);
        assert_eq!(plan.forced_page_breaks(), 0);
    }

    #[test]
    fn declaring_the_theme_already_in_effect_changes_nothing() {
        let themed = section("Same")
            .with_theme(ThemeId::new("same").unwrap())
            .with_block(paragraph("Body."));
        let plain = section("Plain").with_block(paragraph("Body."));

        let with_redundant = plan_document(
            &Document::new().with_block(Block::Section(themed)),
            &themes(),
        )
        .unwrap();
        let without = plan_document(
            &Document::new().with_block(Block::Section(plain)),
            &themes(),
        )
        .unwrap();

        assert_eq!(
            with_redundant.items().len(),
            without.items().len(),
            "a redundant declaration must not reach the output at all"
        );
        assert!(transitions(&with_redundant).is_empty());
    }

    #[test]
    fn a_section_naming_an_undefined_theme_is_rejected() {
        let themed = section("Appendix").with_theme(ThemeId::new("absent").unwrap());
        let document = Document::new().with_block(Block::Section(themed));

        let error = plan_document(&document, &themes()).unwrap_err();

        assert_eq!(
            error,
            DomainError::UnknownTheme {
                id: "absent".to_owned(),
                section: "Appendix".to_owned(),
            }
        );
    }

    /// A document whose header says everything a header can.
    fn headed(document: Document) -> Document {
        document
            .with_title(Title::new(text("Report: A draft")).divided_at(":"))
            .with_author(Author::new(text("Ann")).with_email(text("ann@example.org")))
            .with_author(Author::new(text("Bob")))
            .with_revision(
                Revision::new()
                    .with_label(text("Version"))
                    .with_number(text("1.2"))
                    .with_date(text("May"))
                    .with_remark(text("rough")),
            )
            .with_block(paragraph("Intro."))
    }

    /// What is planned for the title page of `document`, line by line.
    fn title_page(document: &Document) -> Vec<String> {
        let plan = plan_document(document, &themes()).unwrap();
        let Some(PlanItem::TitlePage(header)) = plan.items().first() else {
            return Vec::new();
        };
        header
            .iter()
            .map(|item| match item {
                PlanItem::Title(text) => format!("title {text}"),
                PlanItem::Subtitle(text) => format!("subtitle {text}"),
                PlanItem::Authors(text) | PlanItem::Revision(text) => text.plain_text(),
                other => panic!("not part of a header: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn an_article_shows_its_whole_title_and_nothing_else_of_its_header() {
        let plan = plan_document(&headed(Document::new()), &themes()).unwrap();

        assert_eq!(plan.items()[0], PlanItem::Title(text("Report: A draft")));
        assert_eq!(plan.items().len(), 2, "got {:?}", plan.items());
    }

    #[test]
    fn a_title_page_shows_the_header_in_order() {
        let expected = [
            "title Report",
            "subtitle A draft",
            "Ann, Bob",
            "Version 1.2, May: rough",
        ];

        assert_eq!(title_page(&headed(book())), expected);
        let article = headed(Document::new()).with_setting(Setting::TitlePage(TitlePage::Always));
        assert_eq!(title_page(&article), expected);
        assert_eq!(outline_of(&article), ["title page", "break", "(Intro.)"]);
    }

    #[test]
    fn a_title_page_leaves_out_what_it_is_told_to() {
        let document = headed(book())
            .with_setting(Setting::AuthorsShown(false))
            .with_setting(Setting::RevisionDelimiter(text(" of ")));
        assert_eq!(
            title_page(&document),
            [
                "title Report",
                "subtitle A draft",
                "Version 1.2 of May: rough"
            ]
        );

        let document = document.with_setting(Setting::RevisionShown(false));
        assert_eq!(title_page(&document), ["title Report", "subtitle A draft"]);
    }

    #[test]
    fn a_title_that_is_all_subtitle_is_shown() {
        let document = book().with_title(Title::new(text(": B")).divided_at(":"));

        assert_eq!(title_page(&document), ["subtitle B"]);
    }

    #[test]
    fn a_revision_is_whatever_was_given_of_it() {
        let revision = Revision::new;
        for (revision, expected) in [
            (revision(), None),
            (revision().with_label(text("Version")), None),
            (revision().with_number(text("7")), Some("7")),
            (revision().with_remark(text("draft")), Some("draft")),
            (
                revision().with_date(text("May")).with_remark(text("draft")),
                Some("May: draft"),
            ),
        ] {
            let line = revision_line(&revision, &text(", "));
            assert_eq!(
                line.map(|line| line.plain_text()).as_deref(),
                expected,
                "{revision:?}"
            );
        }
    }

    #[test]
    fn a_book_told_to_have_no_title_page_shows_no_header() {
        let document = headed(book()).with_setting(Setting::TitlePage(TitlePage::Never));
        assert_eq!(outline_of(&document), ["(Intro.)"]);

        let article = headed(Document::new()).with_setting(Setting::TitlePage(TitlePage::Never));
        assert_eq!(outline_of(&article), ["title", "(Intro.)"]);
    }

    #[test]
    fn a_document_s_settings_win_over_its_theme_s() {
        let theme = |title_page| {
            let theme = plain_theme();
            let settings = theme
                .settings()
                .clone()
                .with(Setting::TitlePage(title_page));
            ThemeSet::new(theme.with_settings(settings))
        };
        let starts_with_a_title_page = |document: &Document, themes: &ThemeSet| {
            let plan = plan_document(document, themes).unwrap();
            matches!(plan.items()[0], PlanItem::TitlePage(_))
        };
        let article = headed(Document::new());

        assert!(starts_with_a_title_page(
            &article,
            &theme(TitlePage::Always)
        ));
        assert!(!starts_with_a_title_page(
            &article
                .clone()
                .with_setting(Setting::TitlePage(TitlePage::Never)),
            &theme(TitlePage::Always)
        ));
        assert!(starts_with_a_title_page(
            &article.with_setting(Setting::TitlePage(TitlePage::Always)),
            &theme(TitlePage::Never)
        ));
    }

    #[test]
    fn a_section_s_theme_has_no_say_in_the_document_s_settings() {
        let quiet = plain_theme();
        let settings = quiet.settings().clone().with(Setting::FooterShown(false));
        let themes = ThemeSet::default().with(
            ThemeId::new("quiet").unwrap(),
            quiet.with_settings(settings),
        );
        let document = Document::new().with_block(Block::Section(
            section("One").with_theme(ThemeId::new("quiet").unwrap()),
        ));

        let plan = plan_document(&document, &themes).unwrap();

        assert!(plan.pagination().footer_from.is_some());
        assert!(transitions(&plan).is_empty());
    }

    /// The plan with the pages counted from `start`: what is on it, with `*`
    /// where the count starts, and how many pages are skipped after that.
    fn counted(document: Document, start: StartAt) -> (String, u32) {
        let document = document.with_setting(Setting::PagesCountedFrom(start));
        let plan = plan_document(&document, &themes()).unwrap();
        let mut found = String::new();
        for item in plan.items() {
            match item {
                PlanItem::TitlePage(_) => found.push('T'),
                PlanItem::Contents { .. } => found.push('#'),
                PlanItem::Break(_) => found.push('|'),
                PlanItem::Paragraph { .. } => found.push('p'),
                PlanItem::Title(_) => found.push('t'),
                PlanItem::Mark(PageMark::Count) => found.push('*'),
                PlanItem::Mark(PageMark::Footer) => {}
                other => panic!("no letter for {other:?}"),
            }
        }
        let start = plan.pagination().counted_from;
        assert_eq!(start.marked, found.contains('*'), "{found}");
        (found, start.skipped)
    }

    #[test]
    fn pages_are_counted_from_the_place_named_or_the_next_one_there_is() {
        let page = |number| StartAt::BodyPage(std::num::NonZeroU32::new(number).unwrap());
        let titled = || book().with_title(text("T"));
        let top = || {
            titled()
                .with_block(contents_on_top())
                .with_block(paragraph("p"))
        };
        let opening =
            |document: Document| document.with_block(contents(1)).with_block(paragraph("p"));
        let within = |document: Document| {
            document
                .with_block(paragraph("p"))
                .with_block(contents(1))
                .with_block(paragraph("p"))
        };
        let plain = || titled().with_block(paragraph("p"));
        let cases = [
            (top(), StartAt::Cover, "T|#|p"),
            (top(), StartAt::Title, "T|#|p"),
            (top(), StartAt::Contents, "T|*#|p"),
            (top(), StartAt::AfterContents, "T|#|*p"),
            (top(), StartAt::Body, "T|#|*p"),
            (top(), page(1), "T|#|*p"),
            (within(titled()), StartAt::Contents, "T|p|*#|p"),
            (within(titled()), StartAt::AfterContents, "T|p|#|*p"),
            (within(titled()), StartAt::Body, "T|*p|#|p"),
            (opening(titled()), StartAt::Title, "T|#|p"),
            (opening(titled()), StartAt::Contents, "T|*#|p"),
            (opening(titled()), StartAt::AfterContents, "T|#|*p"),
            (opening(titled()), StartAt::Body, "T|*#|p"),
            (opening(titled()), page(1), "T|*#|p"),
            (within(book()), StartAt::Title, "p|#|p"),
            (within(book()), StartAt::Cover, "p|#|p"),
            (plain(), StartAt::Contents, "T|*p"),
            (plain(), StartAt::AfterContents, "T|*p"),
            (book().with_block(paragraph("p")), StartAt::Title, "p"),
            (
                Document::new()
                    .with_title(text("T"))
                    .with_block(contents(1))
                    .with_block(paragraph("p")),
                StartAt::AfterContents,
                "t#p",
            ),
        ];

        for (document, start, expected) in cases {
            assert_eq!(
                counted(document, start),
                (expected.to_owned(), 0),
                "{start:?}"
            );
        }
        assert_eq!(counted(top(), page(3)), ("T|#|*p".to_owned(), 2));
        assert_eq!(
            counted(Document::new().with_block(paragraph("p")), page(2)),
            ("p".to_owned(), 1)
        );
    }

    #[test]
    fn a_footer_asked_for_from_the_cover_starts_at_the_body_and_takes_the_count_along() {
        let top = || book().with_title(text("T")).with_block(contents_on_top());
        let within = || {
            let document = book().with_title(text("T"));
            document.with_block(paragraph("p")).with_block(contents(1))
        };
        for (document, start, expected) in [
            (top(), StartAt::Title, "T|#|*p"),
            (top(), StartAt::Cover, "T|#|*p"),
            (top(), StartAt::Contents, "T|#|*p"),
            (top(), StartAt::AfterContents, "T|#|*p"),
            (within(), StartAt::Title, "T|*p|#|p"),
            (within(), StartAt::Contents, "T|p|*#|p"),
        ] {
            let document = document
                .with_block(paragraph("p"))
                .with_setting(Setting::FooterFrom(StartAt::Cover));
            let plan = plan_document(&document, &themes()).unwrap();

            assert!(plan.pagination().footer_from.unwrap().marked);
            assert_eq!(counted(document, start).0, expected, "{start:?}");
        }
    }

    #[test]
    fn the_footer_starts_where_it_is_told_to_apart_from_the_count() {
        let document = book()
            .with_title(text("T"))
            .with_setting(Setting::FooterFrom(StartAt::Title))
            .with_block(paragraph("p"));
        let start = |marked| PageStart { marked, skipped: 0 };

        let plan = plan_document(&document, &themes()).unwrap();
        assert_eq!(
            plan.pagination(),
            Pagination {
                counted_from: start(true),
                footer_from: Some(start(false)),
            }
        );

        let document = document.with_setting(Setting::FooterShown(false));
        let plan = plan_document(&document, &themes()).unwrap();
        assert_eq!(plan.pagination().footer_from, None);
    }

    #[test]
    fn a_header_with_only_a_title_plans_only_a_title() {
        let plan = plan_document(&Document::new().with_title(text("Report")), &themes()).unwrap();

        assert_eq!(plan.items(), [PlanItem::Title(text("Report"))]);
    }

    /// The text of every section heading in the plan.
    fn headings(plan: &LayoutPlan) -> Vec<String> {
        plan.items()
            .iter()
            .filter_map(|item| match item {
                PlanItem::Heading { text, .. } => Some(text.whole().plain_text()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_heading_begins_with_its_number_or_its_caption() {
        let number = SectionNumber::new(vec![1, 2]).unwrap();
        let document = Document::new()
            .with_block(Block::Section(section("Plain")))
            .with_block(Block::Section(section("Counted").with_number(number)))
            .with_block(Block::Section(
                section("Extra").with_caption(text("Appendix A:")),
            ));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(
            headings(&plan),
            ["Plain", "1.2. Counted", "Appendix A: Extra"]
        );
    }

    #[test]
    fn what_a_heading_begins_with_may_divide_it() {
        let parts = |document: Document| {
            let plan = plan_document(&document, &themes()).unwrap();
            match &plan.items()[0] {
                PlanItem::Heading { text, .. } | PlanItem::Part { text, .. } => {
                    let subtitle = text.subtitle().map(InlineText::plain_text);
                    (text.main().plain_text(), subtitle.unwrap_or_default())
                }
                other => panic!("expected a heading, got {other:?}"),
            }
        };
        let divided = |heading: &str, separator: &str| {
            let title = Title::new(text(heading)).divided_at(separator);
            Section::new(title, HeadingLevel::new(1).unwrap())
        };
        let part = Part::new(Title::new(text("Start")).divided_at(":"))
            .with_number(PartNumber::new(1).unwrap())
            .with_signifier(text("Part"));

        let appendix = divided("Extra", ":").with_caption(text("Appendix A:"));
        let numbered = divided("Intro", ".").with_number(SectionNumber::new(vec![1]).unwrap());
        for (block, main, subtitle) in [
            (Block::Section(appendix), "Appendix A", "Extra"),
            (Block::Section(numbered), "1", "Intro"),
            (Block::Part(part), "Part I", "Start"),
        ] {
            assert_eq!(
                parts(Document::new().with_block(block)),
                (main.to_owned(), subtitle.to_owned())
            );
        }
    }

    fn book() -> Document {
        Document::new().with_doctype(Doctype::Book)
    }

    /// The plan as a list of what kind of step each is, headings by their
    /// text, for the tests about where pages begin. Marks are left out: the
    /// tests of where pages are counted from ask about those.
    fn outline(plan: &LayoutPlan) -> Vec<String> {
        plan.items()
            .iter()
            .filter(|item| !matches!(item, PlanItem::Mark(_)))
            .map(|item| match item {
                PlanItem::TitlePage(_) => "title page".to_owned(),
                PlanItem::Title(_) => "title".to_owned(),
                PlanItem::Break(BreakKind::Page) => "break".to_owned(),
                PlanItem::ThemeChange { transition, .. } if transition.forces_page_break() => {
                    "new geometry".to_owned()
                }
                PlanItem::ThemeChange { .. } => "new type".to_owned(),
                PlanItem::Part { text, .. } | PlanItem::Heading { text, .. } => {
                    text.whole().plain_text()
                }
                PlanItem::Paragraph { text, .. } => format!("({text})"),
                other => format!("{other:?}"),
            })
            .collect()
    }

    fn outline_of(document: &Document) -> Vec<String> {
        outline(&plan_document(document, &themes()).unwrap())
    }

    #[test]
    fn a_book_has_a_title_page_holding_its_header_alone() {
        let document = book()
            .with_title(Title::new(text("Report: A draft")).divided_at(":"))
            .with_block(paragraph("Before the chapters."))
            .with_block(Block::Section(section("One")));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(
            plan.items()[0],
            PlanItem::TitlePage(vec![
                PlanItem::Title(text("Report")),
                PlanItem::Subtitle(text("A draft")),
            ])
        );
        assert_eq!(
            outline(&plan),
            [
                "title page",
                "break",
                "(Before the chapters.)",
                "break",
                "One"
            ]
        );
    }

    #[test]
    fn a_book_begins_every_part_and_chapter_on_a_new_page() {
        let inner = Section::new(text("Inside"), HeadingLevel::new(2).unwrap());
        let document = book()
            .with_title(text("Report"))
            .with_block(Block::Part(
                Part::new(text("First"))
                    .with_block(Block::Section(
                        section("One").with_block(Block::Section(inner)),
                    ))
                    .with_block(Block::Section(section("Two"))),
            ))
            .with_block(Block::Part(Part::new(text("Second"))));

        assert_eq!(
            outline_of(&document),
            [
                "title page",
                "break",
                "First",
                "break",
                "One",
                "Inside",
                "break",
                "Two",
                "break",
                "Second"
            ],
            "and one break is enough between the title page and what follows"
        );
    }

    #[test]
    fn a_book_that_opens_with_a_chapter_does_not_break_before_it() {
        assert_eq!(
            outline_of(&book().with_block(Block::Section(section("One")))),
            ["One"]
        );
    }

    #[test]
    fn a_title_page_with_nothing_after_it_is_not_followed_by_a_blank_one() {
        assert_eq!(
            outline_of(&book().with_title(text("Report"))),
            ["title page"]
        );
    }

    #[test]
    fn a_chapter_that_changes_geometry_breaks_once() {
        let document = book()
            .with_title(text("Report"))
            .with_block(Block::Section(section("One")))
            .with_block(Block::Section(
                section("Two").with_theme(ThemeId::new("wide").unwrap()),
            ))
            .with_block(Block::Section(section("Three")));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(
            outline(&plan),
            [
                "title page",
                "break",
                "One",
                "new geometry",
                "Two",
                "new geometry",
                "Three"
            ]
        );
        assert_eq!(
            plan.forced_page_breaks(),
            2,
            "the theme changes are what forced these two"
        );
    }

    #[test]
    fn a_chapter_that_changes_only_its_type_still_begins_a_page() {
        let document = book()
            .with_block(Block::Section(section("One")))
            .with_block(Block::Section(
                section("Two").with_theme(ThemeId::new("restyled").unwrap()),
            ));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(outline(&plan), ["One", "break", "new type", "Two"]);
        assert_eq!(plan.forced_page_breaks(), 0);
    }

    #[test]
    fn a_part_s_theme_reaches_its_chapters_and_ends_with_it() {
        let document = book()
            .with_block(Block::Part(
                Part::new(text("First"))
                    .with_theme(ThemeId::new("wide").unwrap())
                    .with_block(Block::Section(section("One"))),
            ))
            .with_block(Block::Part(Part::new(text("Second"))));

        assert_eq!(
            outline_of(&document),
            [
                "new geometry",
                "First",
                "break",
                "One",
                "new geometry",
                "Second"
            ]
        );
    }

    #[test]
    fn a_part_naming_an_undefined_theme_is_rejected() {
        let part = Part::new(text("First")).with_theme(ThemeId::new("absent").unwrap());

        assert_eq!(
            plan_document(&book().with_block(Block::Part(part)), &themes()),
            Err(DomainError::UnknownTheme {
                id: "absent".to_owned(),
                section: "First".to_owned(),
            })
        );
    }

    #[test]
    fn a_break_owed_to_a_group_comes_before_it() {
        use adocpdf_core::document::{Container, ContainerKind};

        let aside = Container::new(ContainerKind::Sidebar, vec![paragraph("Aside.")]);
        let document = book()
            .with_title(text("Report"))
            .with_block(Block::Container(aside));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(plan.items()[1], PlanItem::Break(BreakKind::Page));
        let [
            PlanItem::Mark(_),
            PlanItem::Mark(_),
            PlanItem::Group { children, .. },
        ] = &plan.items()[2..]
        else {
            panic!("expected the sidebar, got {:?}", plan.items());
        };
        assert_eq!(children.len(), 1, "and not inside it: {children:?}");
    }

    #[test]
    fn an_article_begins_no_page_of_its_own_accord() {
        let document = Document::new()
            .with_title(text("Report"))
            .with_block(Block::Section(section("One")))
            .with_block(Block::Section(section("Two")));

        assert_eq!(outline_of(&document), ["title", "One", "Two"]);
    }

    #[test]
    fn headings_sit_one_deeper_in_the_outline_inside_a_part() {
        let chapter = || {
            let inner = Section::new(text("Inside"), HeadingLevel::new(2).unwrap());
            Block::Section(section("Chapter").with_block(Block::Section(inner)))
        };
        let document = book()
            .with_block(Block::Part(Part::new(text("First")).with_block(chapter())))
            .with_block(chapter());

        let plan = plan_document(&document, &themes()).unwrap();
        let places: Vec<(u8, u8)> = plan
            .items()
            .iter()
            .filter_map(|item| match item {
                PlanItem::Heading { level, depth, .. } => Some((level.get(), *depth)),
                _ => None,
            })
            .collect();

        assert_eq!(
            places,
            [(1, 2), (2, 3), (1, 1), (2, 2)],
            "a chapter beside the parts is beside them in the outline too"
        );
    }

    fn contents(depth: u8) -> Block {
        Block::Contents(TableOfContents::new(ContentsDepth::new(depth).unwrap()))
    }

    fn contents_on_top() -> Block {
        Block::Contents(TableOfContents::new(ContentsDepth::new(1).unwrap()).placed_before_body())
    }

    #[test]
    fn a_section_kept_out_of_the_contents_takes_its_own_with_it() {
        let inner = |heading: &str| {
            let level = HeadingLevel::new(2).unwrap();
            Block::Section(Section::new(text(heading), level))
        };
        let document = Document::new()
            .with_block(contents(3))
            .with_block(Block::Section(
                section("Abstract").with_block(inner("Within")).unlisted(),
            ))
            .with_block(Block::Section(section("One").with_block(inner("Two"))));

        assert_eq!(
            listings(&document),
            [
                ("Abstract".to_owned(), Listing::Hidden),
                ("Within".to_owned(), Listing::Hidden),
                ("One".to_owned(), Listing::Entry(text("One"))),
                ("Two".to_owned(), Listing::Entry(text("Two"))),
            ]
        );
    }

    /// Each part and section heading with what the table of contents makes of
    /// it.
    fn listings(document: &Document) -> Vec<(String, Listing)> {
        plan_document(document, &themes())
            .unwrap()
            .items()
            .iter()
            .filter_map(|item| match item {
                PlanItem::Part { text, listing } | PlanItem::Heading { text, listing, .. } => {
                    Some((text.whole().plain_text(), listing.clone()))
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_signifier_is_in_the_heading_and_not_in_its_entry() {
        let chapter = section("Intro")
            .with_number(SectionNumber::new(vec![1]).unwrap())
            .with_signifier(text("Chapter"));
        let part = Part::new(text("Start"))
            .with_number(PartNumber::new(2).unwrap())
            .with_signifier(text("Part"))
            .with_block(Block::Section(chapter));
        let document = book().with_block(contents(1)).with_block(Block::Part(part));

        let entry = |title: &str| Listing::Entry(text(title));
        let found: Vec<(String, String)> = listings(&document)
            .into_iter()
            .map(|(heading, listing)| match listing {
                Listing::Entry(entry) => (heading, entry.plain_text()),
                other => panic!("expected an entry, got {other:?}"),
            })
            .collect();

        assert_eq!(
            found,
            [
                ("Part II: Start".to_owned(), "II: Start".to_owned()),
                ("Chapter 1. Intro".to_owned(), "1. Intro".to_owned()),
            ]
        );
        assert_eq!(
            listings(
                &Document::new()
                    .with_block(contents(1))
                    .with_block(Block::Section(section("A")))
            ),
            [("A".to_owned(), entry("A"))]
        );
    }

    #[test]
    fn only_the_levels_the_contents_goes_down_to_are_listed() {
        let inner = Section::new(text("Inner"), HeadingLevel::new(2).unwrap());
        let chapter = section("One").with_block(Block::Section(inner));
        let part = Part::new(text("Start")).with_block(Block::Section(chapter));
        let listed = |depth| {
            listings(
                &book()
                    .with_block(contents(depth))
                    .with_block(Block::Part(part.clone())),
            )
            .into_iter()
            .filter(|(_, listing)| *listing != Listing::TooDeep)
            .map(|(heading, _)| heading)
            .collect::<Vec<_>>()
        };

        assert_eq!(listed(0), ["Start"]);
        assert_eq!(listed(1), ["Start", "One"]);
        assert_eq!(listed(2), ["Start", "One", "Inner"]);
    }

    #[test]
    fn a_line_break_that_ends_a_heading_is_not_in_its_entry() {
        let heading = InlineText::from_nodes(vec![
            InlineNode::text("One"),
            InlineNode::LineBreak,
            InlineNode::text("more"),
            InlineNode::LineBreak,
        ]);
        let chapter = Section::new(heading, HeadingLevel::new(1).unwrap());
        let document = Document::new()
            .with_block(contents(1))
            .with_block(Block::Section(chapter));

        let (_, Listing::Entry(entry)) = &listings(&document)[0] else {
            panic!("expected an entry");
        };
        assert_eq!(
            entry.nodes(),
            [
                InlineNode::text("One"),
                InlineNode::LineBreak,
                InlineNode::text("more"),
            ]
        );
    }

    #[test]
    fn headings_before_the_contents_are_listed_too_however_deep_it_is() {
        use adocpdf_core::document::{Container, ContainerKind};

        let aside = Container::new(ContainerKind::Open, vec![contents(1)]);
        for block in [contents(1), Block::Container(aside)] {
            let document = Document::new()
                .with_block(Block::Section(section("One")))
                .with_block(Block::Section(section("Two").with_block(block)));

            assert_eq!(
                listings(&document)[0],
                ("One".to_owned(), Listing::Entry(text("One")))
            );
        }
    }

    #[test]
    fn a_document_with_no_contents_lists_nothing() {
        assert_eq!(
            listings(&Document::new().with_block(Block::Section(section("One")))),
            [("One".to_owned(), Listing::Unasked)]
        );
    }

    #[test]
    fn a_book_gives_its_contents_pages_of_their_own() {
        let pages = |document: Document| {
            outline_of(
                &document
                    .with_block(contents(1))
                    .with_block(paragraph("Opening."))
                    .with_block(Block::Section(section("One"))),
            )
        };

        let listed = "Contents { title: None, depth: 1 }";
        assert_eq!(
            pages(book().with_title(text("T"))),
            [
                "title page",
                "break",
                listed,
                "break",
                "(Opening.)",
                "break",
                "One"
            ]
        );
        assert_eq!(
            pages(Document::new().with_title(text("T"))),
            ["title", listed, "(Opening.)", "One"],
            "and an article does not"
        );
    }

    fn sidebar(body: Vec<Block>) -> Block {
        use adocpdf_core::document::{Container, ContainerKind};
        Block::Container(Container::new(ContainerKind::Sidebar, body))
    }

    /// The plan's shape: a letter for each paragraph, `|` for a page break,
    /// `t` for a block title, `#` for the contents, and brackets round a group.
    fn shape(items: &[PlanItem]) -> String {
        items
            .iter()
            .map(|item| match item {
                PlanItem::Paragraph { text, .. } => text.plain_text(),
                PlanItem::Break(BreakKind::Page) => "|".to_owned(),
                PlanItem::BlockTitle(_) => "t".to_owned(),
                PlanItem::Mark(_) | PlanItem::Fill => String::new(),
                PlanItem::Contents { .. } => "#".to_owned(),
                PlanItem::Group { children, .. } => format!("[{}]", shape(children)),
                other => panic!("no letter for {other:?}"),
            })
            .collect()
    }

    fn shape_of(document: Document, blocks: Vec<Block>) -> String {
        let document = blocks.into_iter().fold(document, Document::with_block);
        shape(plan_document(&document, &themes()).unwrap().items())
    }

    const PAGE: Block = Block::Break(BreakKind::Page);

    fn titled(block: Block) -> Block {
        Block::Titled {
            title: text("Title"),
            block: Box::new(block),
        }
    }

    fn open(body: Vec<Block>) -> Block {
        use adocpdf_core::document::Container;
        Block::Container(Container::new(ContainerKind::Open, body))
    }

    fn note(body: Vec<Block>) -> Block {
        use adocpdf_core::document::Admonition;
        Block::Admonition(Admonition::new(AdmonitionKind::Note, body))
    }

    fn quote(body: Vec<Block>) -> Quotation {
        Quotation::new(QuotationKind::Quote, body)
    }

    #[test]
    fn a_page_break_goes_where_the_engine_can_make_it() {
        let a = || paragraph("A");
        let b = || paragraph("B");
        let cases = [
            (vec![a(), PAGE, b()], "A|B"),
            (vec![PAGE, a(), PAGE], "A"),
            (vec![a(), PAGE, PAGE, b()], "A|B"),
            (vec![sidebar(vec![a(), PAGE, b()])], "[A|B]"),
            (vec![a(), sidebar(vec![PAGE, b()])], "A|[|B]"),
            (vec![sidebar(vec![a(), PAGE]), b()], "[A]|B"),
            (vec![a(), sidebar(vec![PAGE, PAGE, b()])], "A|[|B]"),
            (vec![a(), titled(sidebar(vec![PAGE, b()]))], "A|t[|B]"),
            (vec![a(), PAGE, titled(b())], "A|tB"),
            (
                vec![a(), sidebar(vec![sidebar(vec![PAGE, b()])])],
                "A|[|[|B]]",
            ),
            (
                vec![sidebar(vec![sidebar(vec![a(), PAGE])]), b()],
                "[[A]]|B",
            ),
            (
                vec![sidebar(vec![a(), sidebar(vec![PAGE, b()])])],
                "[A|[|B]]",
            ),
        ];

        for (blocks, expected) in cases {
            assert_eq!(shape_of(Document::new(), blocks), expected);
        }
    }

    #[test]
    fn a_group_holding_only_a_page_break_has_a_page_to_itself() {
        for (group, expected) in [
            (sidebar(vec![PAGE]), "A|[]|B"),
            (sidebar(vec![PAGE, PAGE]), "A|[]|B"),
            (titled(sidebar(vec![PAGE])), "A|t[]|B"),
            (Block::Quotation(quote(vec![PAGE])), "A|[]|B"),
            (note(vec![PAGE]), "A|[]|B"),
            (sidebar(vec![sidebar(vec![PAGE])]), "A|[|[]]|B"),
            (
                sidebar(vec![paragraph("C"), sidebar(vec![PAGE])]),
                "A[C|[]]|B",
            ),
        ] {
            let blocks = vec![paragraph("A"), group.clone(), paragraph("B")];
            assert_eq!(shape_of(Document::new(), blocks), expected, "{group:?}");

            // Nothing follows it, so nothing is moved by it.
            let last = expected.trim_end_matches("|B");
            let blocks = vec![paragraph("A"), group];
            assert_eq!(shape_of(Document::new(), blocks), last);
        }
    }

    #[test]
    fn a_group_a_page_break_closes_takes_up_the_rest_of_its_page() {
        let fills = |block: Block| {
            let document = Document::new().with_block(block).with_block(paragraph("B"));
            let plan = plan_document(&document, &themes()).unwrap();
            plan.items().iter().any(|item| {
                matches!(item, PlanItem::Group { children, .. }
                    if matches!(children.as_slice(), [.., PlanItem::Fill]))
            })
        };

        assert!(fills(sidebar(vec![paragraph("A"), PAGE])));
        assert!(fills(sidebar(vec![PAGE])));
        assert!(fills(sidebar(vec![sidebar(vec![paragraph("A"), PAGE])])));
        assert!(!fills(sidebar(vec![paragraph("A")])));
        assert!(!fills(sidebar(vec![PAGE, paragraph("A")])));
    }

    #[test]
    fn an_open_block_draws_nothing_a_page_break_could_leave_behind() {
        for (group, expected) in [
            (open(vec![PAGE]), "A|B"),
            (open(vec![PAGE, paragraph("C")]), "A|[C]B"),
            (sidebar(vec![open(vec![PAGE])]), "A|[]|B"),
            (titled(open(vec![PAGE])), "A|t[]|B"),
            (titled(open(vec![PAGE, paragraph("C")])), "A|t[|C]B"),
        ] {
            let blocks = vec![paragraph("A"), group.clone(), paragraph("B")];
            assert_eq!(shape_of(Document::new(), blocks), expected, "{group:?}");
        }
    }

    #[test]
    fn a_title_keeps_an_admonition_and_an_abstract_where_they_are() {
        use adocpdf_core::document::Container;
        let summary = |body| Block::Container(Container::new(ContainerKind::Abstract, body));

        for (body, expected) in [
            (vec![PAGE], "At[]|B"),
            (vec![PAGE, paragraph("C")], "At[|C]B"),
        ] {
            for block in [note(body.clone()), summary(body)] {
                let blocks = vec![paragraph("A"), titled(block), paragraph("B")];
                assert_eq!(shape_of(Document::new(), blocks), expected);
            }
        }
        let blocks = vec![paragraph("A"), summary(vec![PAGE]), paragraph("B")];
        assert_eq!(shape_of(Document::new(), blocks), "A|B");
    }

    #[test]
    fn who_a_quotation_is_from_goes_after_the_break_that_ends_it() {
        for quote in [
            quote(vec![paragraph("A"), PAGE]).with_attribution(text("Ann")),
            quote(vec![paragraph("A"), PAGE]).with_citation(text("Work")),
        ] {
            let blocks = vec![Block::Quotation(quote), paragraph("B")];
            assert_eq!(shape_of(Document::new(), blocks), "[A|]B");
        }
    }

    #[test]
    fn a_count_that_starts_at_the_body_starts_at_the_group_that_opens_it() {
        let start = |blocks: Vec<Block>| {
            let document = blocks
                .into_iter()
                .fold(book().with_title(text("T")), Document::with_block);
            let plan = plan_document(&document, &themes()).unwrap();
            let marks = |item: &PlanItem| matches!(item, PlanItem::Mark(PageMark::Count));
            let at = plan.items().iter().position(marks).unwrap();
            shape(&plan.items()[at + 1..])
        };

        assert_eq!(start(vec![sidebar(vec![PAGE]), paragraph("B")]), "[]|B");
        assert_eq!(start(vec![open(vec![PAGE]), paragraph("B")]), "B");
    }

    #[test]
    fn a_page_break_in_a_list_is_made_in_the_item_it_is_in() {
        use adocpdf_core::document::ListItem;

        let list = |items: Vec<Vec<Block>>| {
            Block::List(List::new(
                ListKind::Unordered,
                items.into_iter().map(ListItem::new).collect(),
            ))
        };
        let a = || paragraph("A");
        let b = || paragraph("B");
        let cases = [
            (vec![list(vec![vec![a(), PAGE], vec![b()]])], "[[A|][B]]"),
            (vec![list(vec![vec![a()], vec![PAGE, b()]])], "[[A][|B]]"),
            (vec![list(vec![vec![PAGE], vec![b()]])], "[[|][B]]"),
            (vec![list(vec![vec![a(), PAGE, b()]])], "[[A|B]]"),
            (vec![a(), list(vec![vec![PAGE, b()]])], "A[[|B]]"),
            (
                vec![a(), list(vec![vec![sidebar(vec![PAGE])], vec![b()]])],
                "A[[|[]|][B]]",
            ),
            (vec![list(vec![vec![a(), PAGE]]), b()], "[[A]]|B"),
            (
                vec![sidebar(vec![list(vec![vec![a(), PAGE]])]), b()],
                "[[[A]]]|B",
            ),
        ];

        for (blocks, expected) in cases {
            assert_eq!(shape_of(Document::new(), blocks), expected);
        }
    }

    #[test]
    fn the_contents_of_a_book_have_pages_of_their_own_inside_a_group() {
        let a = || paragraph("A");
        let b = || paragraph("B");
        assert_eq!(
            shape_of(book(), vec![sidebar(vec![a(), contents(1), b()])]),
            "[A|#|B]"
        );
        assert_eq!(
            shape_of(book(), vec![a(), sidebar(vec![contents(1)]), b()]),
            "A|[|#]|B"
        );
        assert_eq!(
            shape_of(Document::new(), vec![sidebar(vec![a(), contents(1), b()])]),
            "[A#B]",
            "an article's go where they are"
        );
    }

    #[test]
    fn a_contents_inside_a_section_has_its_title_beneath_it_in_the_outline() {
        let chapter = section("One").with_block(contents(1));
        let depth_in = |document: &Document| {
            plan_document(document, &themes())
                .unwrap()
                .items()
                .iter()
                .find_map(|item| match item {
                    PlanItem::Contents { depth, .. } => Some(*depth),
                    _ => None,
                })
                .unwrap()
        };

        assert_eq!(
            depth_in(&book().with_block(Block::Section(chapter.clone()))),
            2
        );
        let part = Part::new(text("P")).with_block(Block::Section(chapter));
        assert_eq!(depth_in(&book().with_block(Block::Part(part))), 3);
        assert_eq!(
            depth_in(
                &Document::new()
                    .with_block(Block::Section(section("One")))
                    .with_block(contents(1))
            ),
            1,
            "and it is at the top again after one"
        );
    }

    #[test]
    fn the_plan_keeps_the_document_in_order() {
        let document = Document::new()
            .with_title(text("Report"))
            .with_block(paragraph("Intro."))
            .with_block(Block::Section(
                section("Body").with_block(paragraph("Detail.")),
            ));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(
            plan.items(),
            &[
                PlanItem::Title(text("Report")),
                PlanItem::Paragraph {
                    text: text("Intro."),
                    presentation: ParagraphPresentation::body(),
                },
                PlanItem::Heading {
                    text: text("Body").into(),
                    listing: Listing::Unasked,
                    depth: 1,
                    level: HeadingLevel::new(1).unwrap(),
                },
                PlanItem::Paragraph {
                    text: text("Detail."),
                    presentation: ParagraphPresentation::body(),
                },
            ]
        );
    }
}
