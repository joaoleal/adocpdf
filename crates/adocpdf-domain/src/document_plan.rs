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
use adocpdf_core::header::{Author, Revision};
use adocpdf_core::presentation::{ListPresentation, ParagraphPresentation};
use adocpdf_core::theme::{Theme, ThemeId, ThemeSet, ThemeTransition};

use crate::error::DomainError;

/// One step in a laid-out document.
#[derive(Debug, Clone, PartialEq)]
pub enum PlanItem {
    /// The document title.
    Title(InlineText),
    /// The header of a book, on a page of its own: its title and whatever else
    /// the header says, already planned.
    TitlePage(Vec<Self>),
    /// The subtitle, set apart from the title above it.
    Subtitle(InlineText),
    /// Who wrote the document. Never empty.
    Authors(Vec<Author>),
    /// Which version of the document this is. Never empty.
    Revision(Revision),
    /// The heading of a part of a book, above its chapters.
    Part {
        /// The heading text, its signifier and number included.
        text: InlineText,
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
        text: InlineText,
        /// How the table of contents treats it.
        listing: Listing,
        /// How deeply it is nested, which is how it is set.
        level: HeadingLevel,
        /// Where it sits in the document's outline, counted from one.
        ///
        /// One more than the level for a section inside a part, since the part
        /// is at the top. The two are kept apart so that a chapter is set the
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
    /// Everything after this point is set under a different theme.
    ThemeChange {
        /// The theme now in effect.
        theme: Theme,
        /// What kind of change it is, and so whether a page break follows.
        transition: ThemeTransition,
    },
}

/// What a table of contents makes of a heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Listing {
    /// The document has no table of contents.
    Unasked,
    /// The table of contents does not go this deep.
    TooDeep,
    /// The table of contents has this as its entry: the heading without its
    /// signifier.
    Entry(InlineText),
}

/// What a [`PlanItem::Group`] is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupKind {
    /// A labelled passage set apart from the text.
    Admonition(AdmonitionKind),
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
    items: Vec<PlanItem>,
}

impl LayoutPlan {
    /// The theme in effect before the first item.
    #[must_use]
    pub fn initial_theme(&self) -> &Theme {
        &self.initial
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
    let mut planner = Planner {
        current: themes.default_theme().clone(),
        owed: Owed::default(),
        book: document.doctype() == Doctype::Book,
        contents: contents_depth(document.body()),
        outline_offset: 0,
        outline_depth: 0,
        in_group: false,
        opened_by_break: false,
        items: Vec::new(),
    };

    planner.header(document);

    planner.walk(document.body(), themes)?;

    Ok(LayoutPlan {
        initial: themes.default_theme().clone(),
        items: planner.items,
    })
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

/// A group's content, planned but not yet placed.
struct Planned {
    children: Vec<PlanItem>,
    /// Whether a page break opened it, which is for whatever holds the group
    /// to make: the engine makes none before the first item of a container.
    opened_by_break: bool,
    /// What it left owed to whatever follows it.
    owed: Owed,
}

/// Builds the plan while tracking which theme is in effect.
struct Planner {
    current: Theme,
    owed: Owed,
    book: bool,
    /// How deep the document's table of contents goes, if it has one.
    contents: Option<ContentsDepth>,
    /// How much deeper than its level a heading sits in the outline: one
    /// inside a part, which is above it there and has no level of its own.
    outline_offset: u8,
    /// The outline depth of the heading this content is under, zero for none.
    outline_depth: u8,
    /// Whether a group is being planned.
    in_group: bool,
    /// Whether a page break opened the group being planned.
    opened_by_break: bool,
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
            } else if self.in_group {
                self.opened_by_break = true;
            }
        }

        if let (Some(theme), Some(transition)) = (owed.theme, transition) {
            if transition.requires_emission() {
                self.items.push(PlanItem::ThemeChange {
                    theme: theme.clone(),
                    transition,
                });
            }
            self.current = theme;
        }
        self.items.extend(owed.lead);
    }

    /// Plans the title and whatever the header says beneath it, on a page of
    /// its own in a book.
    fn header(&mut self, document: &Document) {
        let mut header = Vec::new();
        if let Some(title) = document.title() {
            header.push(PlanItem::Title(title.clone()));
        }
        if let Some(subtitle) = document.subtitle() {
            header.push(PlanItem::Subtitle(subtitle.clone()));
        }
        if !document.authors().is_empty() {
            header.push(PlanItem::Authors(document.authors().to_vec()));
        }
        if !document.revision().is_empty() {
            header.push(PlanItem::Revision(document.revision().clone()));
        }

        if !self.book {
            self.items.append(&mut header);
        } else if !header.is_empty() {
            self.push(PlanItem::TitlePage(header));
            self.start_page();
        }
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
                self.push(PlanItem::Contents {
                    title: contents.title().cloned(),
                    depth: self.outline_depth + 1,
                });
                self.start_page();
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
                    GroupKind::Admonition(admonition.kind()),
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

    /// Plans a group, with a page break at either edge of it outside it.
    fn walk_group(
        &mut self,
        kind: GroupKind,
        body: &[Block],
        themes: &ThemeSet,
    ) -> Result<(), DomainError> {
        let planned = self.group(body, themes)?;
        let only_a_break = planned.children.is_empty() && planned.owed.page;
        if only_a_break && matches!(kind, GroupKind::Container(_)) && self.owed.lead.is_empty() {
            // An empty box beside the break would be all there was of it.
            self.owed.page = true;
            return Ok(());
        }
        self.owed.page |= planned.opened_by_break;
        self.push(PlanItem::Group {
            kind,
            children: planned.children,
        });
        self.owed = planned.owed;
        Ok(())
    }

    /// Plans a list and its items.
    ///
    /// Each item's number is counted here, from whatever start the list
    /// declared, rather than left to the layout engine to infer from the text
    /// it was handed.
    ///
    /// A page break between two items goes at the end of the first of them,
    /// there being no place between them to put one.
    fn walk_list(&mut self, list: &List, themes: &ThemeSet) -> Result<(), DomainError> {
        let start = list.presentation().start();
        let mut items: Vec<PlanItem> = Vec::new();
        let mut between = Owed::default();

        for (index, item) in list.items().iter().enumerate() {
            let planned = self.group(item.body(), themes)?;

            if between.page || planned.opened_by_break {
                match items.last_mut() {
                    Some(PlanItem::Group { children, .. }) => {
                        children.push(PlanItem::Break(BreakKind::Page));
                    }
                    _ => self.owed.page = true,
                }
            }
            between.lead.extend(planned.children);
            items.push(PlanItem::Group {
                kind: GroupKind::ListItem {
                    term: item.term().cloned(),
                    position: start.position_of(index),
                    checkbox: item.checkbox(),
                },
                children: between.lead,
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
        let in_group = std::mem::replace(&mut self.in_group, true);
        let opened_by_break = std::mem::take(&mut self.opened_by_break);

        self.walk(blocks, themes)?;

        self.in_group = in_group;
        Ok(Planned {
            children: std::mem::replace(&mut self.items, items),
            opened_by_break: std::mem::replace(&mut self.opened_by_break, opened_by_break),
            owed: std::mem::replace(&mut self.owed, owed),
        })
    }

    /// What the table of contents, if there is one, makes of a heading.
    fn listing(&self, listed: impl FnOnce(ContentsDepth) -> bool, entry: InlineText) -> Listing {
        match self.contents {
            None => Listing::Unasked,
            Some(depth) if listed(depth) => Listing::Entry(entry),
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
            text: spaced([part.signifier(), number.as_ref(), Some(part.heading())]),
            listing: self.listing(|_| true, spaced([number.as_ref(), Some(part.heading())])),
        });

        self.outline_offset = 1;
        self.outline_depth = 1;
        self.walk(part.body(), themes)?;
        self.outline_depth = 0;
        self.outline_offset = 0;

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
        let depth = level.get() + self.outline_offset;
        if level.get() == HeadingLevel::MIN {
            self.start_page();
        }
        self.push(PlanItem::Heading {
            text: spaced([
                section.signifier(),
                number.as_ref(),
                Some(section.heading()),
            ]),
            listing: self.listing(
                |contents| contents.includes(level),
                spaced([number.as_ref(), Some(section.heading())]),
            ),
            level,
            depth,
        });

        self.outline_depth = depth;
        self.walk(section.body(), themes)?;
        self.outline_depth = enclosing;

        self.set_theme(outer);
        Ok(())
    }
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
    use adocpdf_core::document::TableOfContents;
    use adocpdf_core::geometry::{Margins, PageGeometry};
    use adocpdf_core::length::Length;
    use adocpdf_core::numbering::{PartNumber, SectionNumber};
    use adocpdf_core::theme::{ThemeId, built_in_default_theme};
    use adocpdf_core::typography::{FontFamily, Typography};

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
        Theme::new(geometry, built_in_default_theme().typography().clone())
    }

    fn restyled_theme() -> Theme {
        Theme::new(
            *built_in_default_theme().geometry(),
            Typography::new(
                FontFamily::new("Noto Serif").unwrap(),
                Length::from_points(13.0).unwrap(),
                Length::from_points(18.0).unwrap(),
            ),
        )
    }

    fn themes() -> ThemeSet {
        ThemeSet::default()
            .with(ThemeId::new("wide").unwrap(), wide_theme())
            .with(ThemeId::new("restyled").unwrap(), restyled_theme())
            .with(ThemeId::new("same").unwrap(), built_in_default_theme())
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

        assert_eq!(plan.initial_theme(), &built_in_default_theme());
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
        assert_eq!(theme, &wide_theme());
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
                PlanItem::ThemeChange { theme, .. } => Some(theme),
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
                PlanItem::ThemeChange { theme, .. } => Some(theme),
                _ => None,
            })
            .expect("the outer theme must be restored");

        assert_eq!(last_change, &built_in_default_theme());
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

        assert_eq!(transitions(&plan), vec![ThemeTransition::PageGeometry]);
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

    #[test]
    fn the_header_is_planned_beneath_the_title_in_order() {
        let author = Author::new(text("Ann"));
        let revision = Revision::new().with_number(text("1.2"));
        let document = Document::new()
            .with_title(text("Report"))
            .with_subtitle(text("A draft"))
            .with_author(author.clone())
            .with_revision(revision.clone())
            .with_block(paragraph("Intro."));

        let plan = plan_document(&document, &themes()).unwrap();

        assert_eq!(
            plan.items()[..4],
            [
                PlanItem::Title(text("Report")),
                PlanItem::Subtitle(text("A draft")),
                PlanItem::Authors(vec![author]),
                PlanItem::Revision(revision),
            ]
        );
        assert_eq!(plan.items().len(), 5);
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
                PlanItem::Heading { text, .. } => Some(text.plain_text()),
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

    fn book() -> Document {
        Document::new().with_doctype(Doctype::Book)
    }

    /// The plan as a list of what kind of step each is, headings by their
    /// text, for the tests about where pages begin.
    fn outline(plan: &LayoutPlan) -> Vec<String> {
        plan.items()
            .iter()
            .map(|item| match item {
                PlanItem::TitlePage(_) => "title page".to_owned(),
                PlanItem::Title(_) => "title".to_owned(),
                PlanItem::Break(BreakKind::Page) => "break".to_owned(),
                PlanItem::ThemeChange { transition, .. } if transition.forces_page_break() => {
                    "new geometry".to_owned()
                }
                PlanItem::ThemeChange { .. } => "new type".to_owned(),
                PlanItem::Part { text, .. } | PlanItem::Heading { text, .. } => text.plain_text(),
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
            .with_title(text("Report"))
            .with_subtitle(text("A draft"))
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
        let PlanItem::Group { children, .. } = &plan.items()[2] else {
            panic!("expected the sidebar, got {:?}", plan.items()[2]);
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

    /// Each part and section heading with what the table of contents makes of
    /// it.
    fn listings(document: &Document) -> Vec<(String, Listing)> {
        plan_document(document, &themes())
            .unwrap()
            .items()
            .iter()
            .filter_map(|item| match item {
                PlanItem::Part { text, listing } | PlanItem::Heading { text, listing, .. } => {
                    Some((text.plain_text(), listing.clone()))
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

    #[test]
    fn a_page_break_goes_where_the_engine_can_make_it() {
        let a = || paragraph("A");
        let b = || paragraph("B");
        let titled = |block| Block::Titled {
            title: text("Title"),
            block: Box::new(block),
        };
        let cases = [
            (vec![a(), PAGE, b()], "A|B"),
            (vec![PAGE, a(), PAGE], "A"),
            (vec![a(), PAGE, PAGE, b()], "A|B"),
            (vec![sidebar(vec![a(), PAGE, b()])], "[A|B]"),
            (vec![a(), sidebar(vec![PAGE, b()])], "A|[B]"),
            (vec![sidebar(vec![a(), PAGE]), b()], "[A]|B"),
            (vec![a(), sidebar(vec![PAGE]), b()], "A|B"),
            (vec![a(), titled(sidebar(vec![PAGE, b()]))], "A|t[B]"),
            (vec![a(), PAGE, titled(b())], "A|tB"),
            (
                vec![a(), sidebar(vec![sidebar(vec![PAGE, b()])])],
                "A|[[B]]",
            ),
            (
                vec![sidebar(vec![sidebar(vec![a(), PAGE])]), b()],
                "[[A]]|B",
            ),
            (
                vec![sidebar(vec![a(), sidebar(vec![PAGE, b()])])],
                "[A|[B]]",
            ),
        ];

        for (blocks, expected) in cases {
            assert_eq!(shape_of(Document::new(), blocks), expected);
        }
    }

    #[test]
    fn a_page_break_between_two_items_ends_the_first() {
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
            (vec![list(vec![vec![a()], vec![PAGE, b()]])], "[[A|][B]]"),
            (vec![list(vec![vec![a(), PAGE, b()]])], "[[A|B]]"),
            (vec![a(), list(vec![vec![PAGE, b()]])], "A|[[B]]"),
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
            "A|[#]|B"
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
                    text: text("Body"),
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
