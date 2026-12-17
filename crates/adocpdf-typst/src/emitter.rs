//! Turning a layout plan into engine markup.
//!
//! Two rules govern everything here:
//!
//! 1. Text from the source reaches the output only through
//!    [`crate::markup::string_literal`]. Nothing else interpolates it.
//! 2. Structural instructions are built only from validated model values — a
//!    [`Length`](adocpdf_core::length::Length) formats as a number, a font
//!    family has already been restricted to a closed alphabet. So the set of
//!    characters that can appear in a structural position is finite and known.
//!
//! Everything is emitted in code mode, as function calls, rather than as
//! markup. Markup is whitespace- and position-sensitive — a `-` starting a line
//! makes a list, an indent can nest a block — and generated text has no
//! business depending on that.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use adocpdf_core::document::{
    AdmonitionKind, BreakKind, ContainerKind, InlineNode, InlineText, Verbatim,
};
use adocpdf_core::look::{AbstractLook, FirstLineLook, HeadingLook, HeadingRank, TitlePagePart};
use adocpdf_core::presentation::{Alignment, ParagraphPresentation};
use adocpdf_core::style::{Distance, FontStyle, Place, TextChange, TextStyle};
use adocpdf_core::theme::{Theme, ThemeTransition};
use adocpdf_core::title::Title;
use adocpdf_core::typography::FontFamily;
use adocpdf_domain::document_plan::{GroupKind, LayoutPlan, Listing, PlanItem};

use crate::fonts::Fonts;
use crate::inline::{Formatting, Inline, Word, words};
use crate::markup::string_literal;
use crate::page;
use crate::style::{Arguments, Styles, half_leading, listed, points};

/// The role whose look the subtitle of a heading has.
const SUBTITLE_ROLE: &str = "subtitle";

/// The role whose look a lead paragraph has.
const LEAD_ROLE: &str = "lead";

/// A plan as engine source, and what that source needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emitted {
    /// The engine source.
    pub markup: String,
    /// Every face it sets text in. The engine takes another, without a word,
    /// for one that is missing, so whoever compiles it looks first.
    pub faces: BTreeSet<(FontFamily, FontStyle)>,
}

/// Renders a plan as engine source, to be set in `fonts`.
#[must_use]
pub fn emit(plan: &LayoutPlan, fonts: &Fonts) -> Emitted {
    let theme = plan.initial_theme();
    let styles = Styles::new(fonts, plan.fonts());
    let mut emitter = Emitter {
        out: String::new(),
        styles: &styles,
        surroundings: vec![Surroundings::of(theme)],
        theme: theme.clone(),
        depth: 0,
        owed: Owed::default(),
        opens: false,
    };

    emitter.out.push_str(BLOCKS_STAND_APART_AS_TOLD);
    emitter.page_style();
    page::pagination(&mut emitter.out, plan.pagination(), theme, &styles);
    page::set(&mut emitter.out, theme);
    emitter.items(plan.items());

    Emitted {
        markup: emitter.out,
        faces: styles.used(),
    }
}

/// The engine's own idea of the space between blocks, turned off: every space
/// on a page is one this file writes.
const BLOCKS_STAND_APART_AS_TOLD: &str = "#set block(above: 0pt, below: 0pt)\n";

/// How the text around a block is set.
#[derive(Debug, Clone, PartialEq)]
struct Surroundings {
    style: TextStyle,
    alignment: Alignment,
}

impl Surroundings {
    fn of(theme: &Theme) -> Self {
        Self {
            style: theme.typography().text.clone(),
            alignment: theme.typography().alignment,
        }
    }
}

/// A block of text to be written.
pub(crate) struct TextBlock<'a> {
    /// What it says, as a content expression.
    pub(crate) content: &'a str,
    pub(crate) style: &'a TextStyle,
    pub(crate) alignment: Alignment,
    /// How far in its first line is.
    pub(crate) indent: Distance,
}

/// The space below what was written last.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Owed {
    /// The half of its last line's leading, which belongs to the line.
    pub(crate) leading: f64,
    /// What its theme leaves below it, which is for what follows.
    pub(crate) margin: f64,
}

/// Accumulates markup while tracking the style currently in effect.
///
/// Styles come from the theme as changes to the text around, so emission has to
/// know what is around. Keeping that here means the plan does not have to carry
/// resolved styles for every item.
pub(crate) struct Emitter<'a> {
    pub(crate) out: String,
    styles: &'a Styles<'a>,
    /// The theme in effect.
    pub(crate) theme: Theme,
    /// The text around what is being written, the nearest last.
    surroundings: Vec<Surroundings>,
    /// How many groups the item being emitted is inside.
    depth: usize,
    /// The space below what was written last, which is not written until
    /// something follows: at the end of a page or of a box there is none.
    pub(crate) owed: Owed,
    /// Whether what comes next is the first thing in a container, where a space
    /// above it is kept. At the top of a page it is not.
    pub(crate) opens: bool,
}

impl Emitter<'_> {
    pub(crate) fn items(&mut self, items: &[PlanItem]) {
        for (index, item) in items.iter().enumerate() {
            self.item(item, items.get(index + 1));
        }
    }

    pub(crate) fn item(&mut self, item: &PlanItem, next: Option<&PlanItem>) {
        match item {
            PlanItem::Title(text) => self.title(text),
            PlanItem::TitlePage(header) => self.title_page(header),
            // Reached only through `title_page`, which knows how each is set.
            PlanItem::Subtitle(text) | PlanItem::Authors(text) | PlanItem::Revision(text) => {
                self.title_page_part(text, &TitlePagePart::default(), &TextChange::default());
            }
            PlanItem::Mark(mark) => {
                let _ = writeln!(self.out, "#[#metadata(none) <{}>]", page::label_of(*mark));
            }
            PlanItem::Part { text, listing } => {
                let heading = Heading {
                    text,
                    // At the top of the outline, whatever the chapters in it
                    // are.
                    depth: 1,
                    rank: HeadingRank::TOP,
                    place: &listed_as(listing, HeadingRank::TOP, |text| self.plain(text)),
                };
                self.heading(&heading, next);
            }
            PlanItem::Contents { title, depth } => self.contents(title.as_ref(), *depth),
            PlanItem::Heading {
                text,
                listing,
                level,
                depth,
            } => {
                let rank = HeadingRank::of(*level);
                let heading = Heading {
                    text,
                    depth: *depth,
                    rank,
                    place: &listed_as(listing, rank, |text| self.plain(text)),
                };
                self.heading(&heading, next);
            }
            PlanItem::DiscreteHeading { text, level, depth } => {
                // Set as a heading and nothing else: a discrete heading takes
                // no part in the document's structure, and an outline entry is
                // exactly the structure it is asking to stay out of.
                let heading = Heading {
                    text: &Title::new(text.clone()),
                    depth: *depth,
                    rank: HeadingRank::of(*level),
                    place: UNLISTED,
                };
                self.heading(&heading, next);
            }
            PlanItem::Paragraph { text, presentation } => {
                self.paragraph(text, *presentation);
                self.owe_below_paragraph(next);
            }
            PlanItem::Verbatim(verbatim) => self.verbatim(verbatim),
            PlanItem::Break(kind) => self.block_break(*kind),
            PlanItem::BlockTitle(text) => self.block_title(text, next),
            PlanItem::Group { kind, children } => self.group(kind, children),
            PlanItem::ThemeChange { theme, transition } => self.theme_change(theme, *transition),
        }
    }

    /// The style of the text around what comes next.
    pub(crate) fn style(&self) -> &TextStyle {
        self.surroundings
            .last()
            .map_or_else(|| &self.theme.typography().text, |around| &around.style)
    }

    pub(crate) fn alignment(&self) -> Alignment {
        self.surroundings.last().map_or_else(
            || self.theme.typography().alignment,
            |around| around.alignment,
        )
    }

    pub(crate) fn size(&self) -> f64 {
        self.style().size.points()
    }

    /// The text as it is, with its formatting and nothing from a theme's block
    /// styles.
    fn plain(&self, text: &InlineText) -> String {
        self.inline(text, self.style(), Formatting::Replaces)
    }

    pub(crate) fn inline(
        &self,
        text: &InlineText,
        style: &TextStyle,
        formatting: Formatting,
    ) -> String {
        Inline::new(self.styles, self.theme.look()).write(text, style, formatting)
    }

    /// Writes the space between what came before and a block that wants `above`
    /// more.
    pub(crate) fn space(&mut self, above: f64) {
        let owed = std::mem::take(&mut self.owed);
        let space = owed.leading + owed.margin + above;
        let opens = std::mem::take(&mut self.opens);
        if space == 0.0 {
            return;
        }
        // A weak space is dropped at the top of a page, and at the foot of one.
        let weak = if opens { "" } else { ", weak: true" };
        let _ = writeln!(self.out, "#v({}{weak})", points(space));
    }

    /// Writes one block of text, whose last line is then owed the half of its
    /// leading that belongs below it.
    pub(crate) fn text_block(&mut self, block: &TextBlock<'_>) {
        let expression = self.text_expression(block);
        let _ = writeln!(self.out, "#{expression}");
        self.owed = Owed {
            leading: half_leading(block.style),
            margin: 0.0,
        };
    }

    /// A block of text as an expression, saying only what is not so around it.
    fn text_expression(&self, block: &TextBlock<'_>) -> String {
        let around = self.style();
        let mut paragraph = Vec::new();
        if (half_leading(block.style) - half_leading(around)).abs() > f64::EPSILON {
            paragraph.push(("leading", points(half_leading(block.style))));
        }
        let justified = |alignment| alignment == Alignment::Justify;
        if justified(block.alignment) != justified(self.alignment()) {
            paragraph.push(("justify", justified(block.alignment).to_string()));
        }
        if block.indent.points() > 0.0 {
            paragraph.push((
                "first-line-indent",
                format!("(amount: {}, all: true)", points(block.indent.points())),
            ));
        }
        let changed = self.changes(&Surroundings {
            style: block.style.clone(),
            alignment: block.alignment,
        });
        let content = if changed.is_empty() {
            block.content.to_owned()
        } else {
            format!("text({}, {})", listed(&changed), block.content)
        };
        let paragraph = if paragraph.is_empty() {
            format!("par({content})")
        } else {
            format!("par({}, {content})", listed(&paragraph))
        };
        match side(block.alignment) {
            side if side == self::side(self.alignment()) => paragraph,
            side => format!("align({side}, {paragraph})"),
        }
    }

    /// Emits a heading that takes part in the document's structure, or looks as
    /// if it did.
    ///
    /// The heading holds the whole of its title, because that is what the PDF's
    /// outline shows. What is drawn is a block of its own, by a rule that the
    /// braces keep to this heading.
    ///
    /// Where the theme wants room below a heading, the block is made that much
    /// taller and cannot be divided, so without the room it goes to the next
    /// page; the space after it is then taken back.
    fn heading(&mut self, heading: &Heading<'_>, next: Option<&PlanItem>) {
        let look = self.theme.look().headings.of(heading.rank).clone();
        let style = self.style().changed(&look.text);
        self.space(look.margin_top.points());

        let mut content = self.inline(heading.text.main(), &style, Formatting::Adds);
        if let Some(subtitle) = heading.text.subtitle() {
            let inline = Inline::new(self.styles, self.theme.look());
            let subtitle = inline.line_below(subtitle, SUBTITLE_ROLE, &style);
            content = format!("{content} + linebreak() + {subtitle}");
        }
        let alignment = look.alignment.unwrap_or_else(|| self.alignment());
        let drawn = self.heading_block(&content, &style, alignment);

        let below = half_leading(&style) + look.margin_bottom.points();
        let reserved = if followed(heading.depth, next) {
            self.theme.look().headings.min_height_after.points()
        } else {
            0.0
        };
        self.structured(
            heading,
            &format!("{drawn}\n    v({})", points(below + reserved)),
        );
        if reserved > 0.0 {
            let _ = writeln!(self.out, "#v({})", points(-reserved));
        }
        self.owed = Owed::default();
    }

    /// Wraps what is drawn for a heading in the heading itself.
    fn structured(&mut self, heading: &Heading<'_>, drawn: &str) {
        let outlined = self.plain(heading.text.whole());
        let _ = writeln!(
            self.out,
            "#{{\n  show heading: it => block(width: 100%, above: 0pt, below: 0pt, sticky: true, breakable: false, {{\n    \
             {drawn}\n  }})\n  heading(level: {}, {}{outlined})\n}}",
            heading.depth, heading.place,
        );
    }

    /// The text of a heading, which says all there is to say about its style:
    /// the engine has ideas of its own about the size and the weight.
    fn heading_block(&self, content: &str, style: &TextStyle, alignment: Alignment) -> String {
        format!(
            "align({}, par(leading: {}, justify: {}, text({}, {content})))",
            side(alignment),
            points(half_leading(style)),
            alignment == Alignment::Justify,
            listed(&self.styles.arguments(style, false)),
        )
    }

    /// Emits the table of contents: its title, then an entry for each heading
    /// that has one.
    fn contents(&mut self, title: Option<&InlineText>, depth: u8) {
        let look = self.theme.look().clone();
        if let Some(title) = title {
            let rank = HeadingRank::CHAPTER;
            let chapter = look.headings.of(rank);
            let style = self
                .style()
                .changed(&chapter.text)
                .changed(&look.contents.title);
            self.space(chapter.margin_top.points());
            let content = self.inline(title, &style, Formatting::Adds);
            let alignment = look
                .contents
                .title_alignment
                .or(chapter.alignment)
                .unwrap_or_else(|| self.alignment());
            let drawn = self.heading_block(&content, &style, alignment);
            let heading = Heading {
                text: &Title::new(title.clone()),
                depth,
                rank,
                place: "outlined: false, bookmarked: true, ",
            };
            let below = half_leading(&style) + chapter.margin_bottom.points();
            self.structured(&heading, &format!("{drawn}\n    v({})", points(below)));
        }
        self.space(look.contents.margin_top.points());
        let around = self.style().clone();
        page::contents(&mut self.out, &look.contents, &around, self.styles);
        self.owed = Owed {
            leading: 0.0,
            margin: look.block_margin.points(),
        };
    }

    /// Emits the title of a document that has no title page, above its text.
    fn title(&mut self, text: &InlineText) {
        let headings = &self.theme.look().headings;
        let HeadingLook {
            text: change,
            margin_top,
            margin_bottom,
            ..
        } = headings.of(HeadingRank::TOP).clone();
        let alignment = headings.title_alignment;
        let style = self.style().changed(&change);
        self.space(margin_top.points());
        let content = self.inline(text, &style, Formatting::Adds);
        self.text_block(&TextBlock {
            content: &content,
            style: &style,
            alignment,
            indent: Distance::ZERO,
        });
        self.owed.margin += margin_bottom.points();
    }

    /// Emits the header of a document on its own page. The page's end is the
    /// plan's business, as every other page's is.
    fn title_page(&mut self, header: &[PlanItem]) {
        let look = self.theme.look().title_page.clone();
        if look.background.is_some() {
            page::fill(&mut self.out, look.background);
        }
        let geometry = self.theme.geometry();
        match look.title_top {
            Some(Place::PercentOfArea(share)) => {
                let _ = writeln!(self.out, "#v({}%)", share.points());
            }
            Some(Place::PercentOfPage(share)) => {
                let down = geometry.height().points() * share.points() / 100.0;
                let down = down - geometry.margins().top.points();
                let _ = writeln!(self.out, "#v({})", points(down));
            }
            Some(Place::Below(distance)) => {
                let _ = writeln!(self.out, "#v({})", points(distance.points()));
            }
            None => {}
        }
        // Every space on this page is kept, the one above its first line
        // included.
        for item in header {
            let (part, text) = match item {
                PlanItem::Title(text) => (&look.title, text),
                PlanItem::Subtitle(text) => (&look.subtitle, text),
                PlanItem::Authors(text) => (&look.authors, text),
                PlanItem::Revision(text) => (&look.revision, text),
                other => {
                    self.item(other, None);
                    continue;
                }
            };
            if !part.hidden {
                self.opens = true;
                self.title_page_part(text, part, &look.text);
            }
        }
        if look.background.is_some() {
            page::fill(&mut self.out, self.theme.background());
        }
    }

    /// Emits one line of a title page.
    fn title_page_part(&mut self, text: &InlineText, part: &TitlePagePart, shared: &TextChange) {
        let style = self.style().changed(shared).changed(&part.text);
        let alignment = self
            .theme
            .look()
            .title_page
            .alignment
            .unwrap_or_else(|| self.alignment());
        self.space(part.margin.top.points());
        let content = self.inline(text, &style, Formatting::Replaces);
        let expression = self.text_expression(&TextBlock {
            content: &content,
            style: &style,
            alignment,
            indent: Distance::ZERO,
        });
        let (left, right) = (part.margin.left.points(), part.margin.right.points());
        let _ = if left == 0.0 && right == 0.0 {
            writeln!(self.out, "#{expression}")
        } else {
            writeln!(
                self.out,
                "#pad(left: {}, right: {}, {expression})",
                points(left),
                points(right)
            )
        };
        self.owed = Owed {
            leading: half_leading(&style),
            margin: part.margin.bottom.points(),
        };
    }

    /// Emits a paragraph, honouring whatever its attribute list asked for.
    ///
    /// A declared alignment names its own justification: an author asking for
    /// centred text is asking for it whatever the theme does, and leaving
    /// justification to the theme would centre lines that are also stretched to
    /// the measure.
    fn paragraph(&mut self, text: &InlineText, presentation: ParagraphPresentation) {
        let look = self.theme.look();
        let indent = look.prose.indent;
        let mut style = self.style().clone();
        if presentation.is_lead()
            && let Some(lead) = look.role(LEAD_ROLE)
        {
            style = style.changed(&lead.text);
        }
        let alignment = presentation.alignment().unwrap_or_else(|| self.alignment());
        self.space(0.0);
        let content = self.inline(text, &style, Formatting::Replaces);
        self.text_block(&TextBlock {
            content: &content,
            style: &style,
            alignment,
            // Only lines that begin at the margin can be set in from it.
            indent: match alignment {
                Alignment::Left | Alignment::Justify => indent,
                Alignment::Center | Alignment::Right => Distance::ZERO,
            },
        });
    }

    fn owe_below_paragraph(&mut self, next: Option<&PlanItem>) {
        let prose = self.theme.look().prose;
        let margin = match (prose.margin_inner, next) {
            (Some(inner), Some(PlanItem::Paragraph { .. })) => inner,
            _ => prose.margin_bottom,
        };
        self.owed.margin += margin.points();
    }

    /// Emits the title of the block that follows.
    fn block_title(&mut self, text: &InlineText, next: Option<&PlanItem>) {
        let look = self.theme.look();
        let of_an_abstract = matches!(
            next,
            Some(PlanItem::Group {
                kind: GroupKind::Container(ContainerKind::Abstract),
                ..
            })
        );
        let (change, alignment, above, below) = if of_an_abstract {
            let AbstractLook {
                title,
                title_alignment,
                title_margin_top,
                title_margin_bottom,
                ..
            } = &look.abstract_block;
            (
                title,
                title_alignment,
                title_margin_top,
                title_margin_bottom,
            )
        } else {
            let caption = &look.caption;
            (
                &caption.text,
                &caption.alignment,
                &caption.margin_outside,
                &caption.margin_inside,
            )
        };
        let (change, alignment) = (change.clone(), *alignment);
        let (above, below) = (above.points(), below.points());
        let style = self.style().changed(&change);
        self.space(above);
        let content = self.inline(text, &style, Formatting::Replaces);
        let expression = self.text_expression(&TextBlock {
            content: &content,
            style: &style,
            alignment: alignment.unwrap_or_else(|| self.alignment()),
            indent: Distance::ZERO,
        });
        let _ = writeln!(self.out, "#block(width: 100%, sticky: true, {expression})");
        self.owed = Owed {
            leading: half_leading(&style),
            margin: below,
        };
    }

    /// Emits content that must reach the page exactly as written.
    ///
    /// `raw` is the engine's own verbatim element: it keeps every space and
    /// line break, and it does not reflow. The text still goes through
    /// [`string_literal`], so the escaping story is unchanged — what differs is
    /// that the engine is told not to interpret the result.
    ///
    /// The face comes from a show rule: `raw` carries a rule of its own that
    /// names a family and a size, and that beats an enclosing `text(font: …)`.
    fn verbatim(&mut self, verbatim: &Verbatim) {
        let style = self.style().changed(&self.theme.look().code);
        let half = half_leading(&style);
        let padding = self.size() * 0.5;
        self.space(0.0);
        let _ = writeln!(
            self.out,
            "#{{\n  show raw: set text({})\n  set par(leading: {}, justify: false)\n  \
             block(width: 100%, inset: (x: {}, top: {}, bottom: {}), \
             raw(block: true, lang: none, {}))\n}}",
            listed(&self.styles.arguments(&style, false)),
            points(half),
            points(padding),
            points(padding),
            points(padding + half),
            string_literal(verbatim.content()),
        );
        self.owe_below_block();
    }

    fn owe_below_block(&mut self) {
        self.owed = Owed {
            leading: 0.0,
            margin: self.theme.look().block_margin.points(),
        };
    }

    fn block_break(&mut self, kind: BreakKind) {
        if kind == BreakKind::Thematic {
            let space = self.size();
            self.space(space);
            let _ = writeln!(self.out, "#align(center, line(length: 30%))");
            self.owed = Owed {
                leading: 0.0,
                margin: space,
            };
            return;
        }
        self.owed = Owed::default();
        let _ = match kind {
            // The engine refuses a page break inside a container, and allows a
            // column break there. A page has one column, so the next is on the
            // next page.
            BreakKind::Page if self.depth > 0 => writeln!(self.out, "#v(1fr)#colbreak(weak: true)"),
            BreakKind::Page | BreakKind::Thematic => {
                writeln!(self.out, "#pagebreak(weak: true)")
            }
        };
    }

    /// Emits a page break that nothing comes before in its container.
    ///
    /// The engine drops a weak one there. It also moves a container whose first
    /// piece is empty to the next page, so that piece is given something that
    /// cannot be seen.
    pub(crate) fn opening_break(&mut self) {
        let _ = writeln!(self.out, "#box()#v(1fr)#colbreak()");
    }

    /// Emits a group and everything inside it.
    fn group(&mut self, kind: &GroupKind, children: &[PlanItem]) {
        self.depth += 1;
        match kind {
            GroupKind::Admonition(admonition) => self.admonition(*admonition, children),
            GroupKind::Quotation {
                attribution,
                citation,
                ..
            } => self.quotation(attribution.as_ref(), citation.as_ref(), children),
            GroupKind::Container(container) => self.container(*container, children),
            GroupKind::List { kind, presentation } => self.list(*kind, *presentation, children),
            // Reached only through `list`, which knows which list the item is
            // in and so which element it becomes.
            GroupKind::ListItem { .. } => self.children(children),
        }
        self.depth -= 1;
    }

    /// Emits what is in a container, between `opening` and the bracket that
    /// closes it.
    ///
    /// The space above the first thing in it is kept, and that below the last
    /// is dropped, but for the half of a line's leading that belongs to the
    /// line.
    fn enclosed(&mut self, opening: &str, children: &[PlanItem]) {
        self.begin(opening);
        self.children(children);
        self.finish();
    }

    fn begin(&mut self, opening: &str) {
        self.space(0.0);
        let _ = writeln!(self.out, "{opening}[");
        self.opens = true;
    }

    fn finish(&mut self) {
        if self.owed.leading != 0.0 {
            let _ = writeln!(self.out, "#v({})", points(self.owed.leading));
        }
        let _ = writeln!(self.out, "])");
        self.opens = false;
        self.owe_below_block();
    }

    fn admonition(&mut self, admonition: AdmonitionKind, children: &[PlanItem]) {
        // The label and the rule are what set it apart. There is no icon: an
        // icon would need a face to draw it from.
        let size = self.size();
        self.begin(&format!(
            "#block(width: 100%, inset: (left: {}, top: {}, bottom: {}), \
             stroke: (left: 2pt + gray), ",
            points(size),
            points(size * 0.4),
            points(size * 0.4),
        ));
        let label = TextStyle {
            style: FontStyle::Bold,
            ..self.style().clone()
        };
        self.text_block(&TextBlock {
            content: &string_literal(admonition.label()),
            style: &label,
            alignment: self.alignment(),
            indent: Distance::ZERO,
        });
        self.opens = false;
        self.children(children);
        self.finish();
    }

    fn quotation(
        &mut self,
        attribution: Option<&InlineText>,
        citation: Option<&InlineText>,
        children: &[PlanItem],
    ) {
        let inset = points(self.size() * 2.0);
        self.begin(&format!(
            "#block(width: 100%, inset: (left: {inset}, right: {inset}), "
        ));
        self.children(children);
        self.attribution(attribution, citation);
        self.finish();
    }

    fn container(&mut self, container: ContainerKind, children: &[PlanItem]) {
        let inset = points(self.size() * 0.8);
        match container {
            ContainerKind::Sidebar => self.enclosed(
                &format!(
                    "#block(width: 100%, inset: {inset}, fill: luma(240), stroke: 0.5pt + gray, "
                ),
                children,
            ),
            ContainerKind::Example => self.enclosed(
                &format!("#block(width: 100%, inset: {inset}, stroke: 0.5pt + gray, "),
                children,
            ),
            // An open block groups without a presentation of its own, so it
            // emits a container with nothing set on it.
            ContainerKind::Open => self.enclosed("#block(width: 100%, ", children),
            ContainerKind::Abstract => self.abstract_block(children),
        }
    }

    /// Emits an abstract, whose first line can have a style of its own.
    fn abstract_block(&mut self, children: &[PlanItem]) {
        let look = self.theme.look().abstract_block.clone();
        let around = Surroundings {
            style: self.style().changed(&look.text),
            alignment: look.alignment.unwrap_or_else(|| self.alignment()),
        };
        let [top, right, bottom, left] = [
            look.padding.top,
            look.padding.right,
            look.padding.bottom,
            look.padding.left,
        ]
        .map(|side| points(side.points()));
        self.begin(&format!(
            "#block(width: 100%, \
             inset: (top: {top}, right: {right}, bottom: {bottom}, left: {left}), "
        ));
        let set = listed(&self.changes(&around));
        if !set.is_empty() {
            let _ = writeln!(self.out, "#set text({set})");
        }
        let _ = writeln!(
            self.out,
            "#set par(leading: {}, justify: {})",
            points(half_leading(&around.style)),
            around.alignment == Alignment::Justify,
        );
        let _ = writeln!(self.out, "#set align({})", side(around.alignment));
        self.surroundings.push(around);

        match children {
            [PlanItem::Paragraph { text, presentation }, rest @ ..]
                if presentation.is_body() && !look.first_line.is_plain() =>
            {
                self.first_line(text, &look.first_line);
                self.owe_below_paragraph(rest.first());
                self.items(rest);
            }
            _ => self.children(children),
        }

        self.surroundings.pop();
        self.finish();
    }

    /// Emits a paragraph whose first line has a style of its own.
    ///
    /// The engine selects no first line, so the words that fit on one in that
    /// style are found by measuring, and the line is broken after them. The
    /// search halves what is left each time: the more words, the wider.
    fn first_line(&mut self, text: &InlineText, look: &FirstLineLook) {
        let mut style = self.style().clone();
        if let Some(face) = look.style {
            style.style = match face {
                FontStyle::Normal => face,
                face => style.style.and(face),
            };
        }
        style.color = look.color.unwrap_or(style.color);
        style.letter_case = look.letter_case.or(style.letter_case);

        self.space(0.0);
        let around = self.style().clone();
        let words = words(text);
        // A line the source ends is never longer than that.
        let most = words
            .iter()
            .position(|word| word.text.nodes().contains(&InlineNode::LineBreak))
            .map_or(words.len(), |last| last + 1);
        let in_first = |text: &InlineText| {
            let content = self.inline(text, &style, Formatting::Replaces);
            self.styles.text(&content, &around, &style, false)
        };
        let in_rest = |text: &InlineText| self.inline(text, &around, Formatting::Replaces);
        // A pair for each word, since the space after the last one on the line
        // is not set.
        let pairs = |words: &[Word], write: &dyn Fn(&InlineText) -> String| {
            let pairs: Vec<_> = words
                .iter()
                .map(|word| format!("({}, {}),", write(&word.text), write(&word.space)))
                .collect();
            format!("({})", pairs.join(" "))
        };
        let first = pairs(words.get(..most).unwrap_or(&words), &in_first);
        let rest = pairs(&words, &in_rest);
        let _ = writeln!(
            self.out,
            "#layout(line => {{\n  let first = {first}\n  let rest = {rest}\n  \
             let begin(count) = first.slice(0, count - 1).flatten().join() + first.at(count - 1).at(0)\n  \
             let (few, many) = (1, first.len())\n  \
             while few < many {{\n    let half = calc.div-euclid(few + many + 1, 2)\n    \
             if measure(begin(half)).width <= line.width {{ few = half }} \
             else {{ many = half - 1 }}\n  }}\n  \
             par(begin(few) + if few < first.len() {{ linebreak(justify: {}) }} \
             + rest.slice(few).flatten().join())\n}})",
            self.alignment() == Alignment::Justify,
        );
        self.owed = Owed {
            leading: half_leading(&around),
            margin: 0.0,
        };
    }

    /// Emits the attribution line under a quotation.
    fn attribution(&mut self, attribution: Option<&InlineText>, citation: Option<&InlineText>) {
        let style = TextStyle {
            style: FontStyle::Italic,
            ..self.style().clone()
        };
        let parts: Vec<String> = [attribution, citation]
            .into_iter()
            .flatten()
            .map(|text| self.inline(text, &style, Formatting::Replaces))
            .collect();

        // No attribution and no citation means no line at all, rather than an
        // empty dash sitting under the quotation.
        if parts.is_empty() {
            return;
        }

        self.space(0.0);
        self.text_block(&TextBlock {
            content: &format!("\"\\u{{2014}} \" + {}", parts.join(r#" + ", " + "#)),
            style: &style,
            alignment: Alignment::Left,
            indent: Distance::ZERO,
        });
    }

    /// Emits a group's contents.
    pub(crate) fn children(&mut self, children: &[PlanItem]) {
        let mut children = children;
        if let [PlanItem::Break(BreakKind::Page), rest @ ..] = children {
            self.opening_break();
            children = rest;
        }
        self.items(children);
    }

    fn theme_change(&mut self, theme: &Theme, transition: ThemeTransition) {
        self.theme = theme.clone();
        self.surroundings = vec![Surroundings::of(theme)];
        // A page instruction is what makes the engine start a new page, so it
        // is emitted only when the plan says a break is intended. Emitting it
        // for a typography-only change would break the page against the
        // specification.
        if transition.forces_page_break() {
            page::set(&mut self.out, theme);
            self.owed = Owed::default();
        }
        self.page_style();
    }

    /// The style of the text around what comes next, as changes to what the
    /// engine has.
    fn changes(&self, to: &Surroundings) -> Arguments {
        let before = self.styles.arguments(self.style(), false);
        self.styles
            .arguments(&to.style, false)
            .into_iter()
            .filter(|argument| !before.contains(argument))
            .collect()
    }

    /// Writes how the body text of the theme in effect is set.
    ///
    /// No face but those named is ever used for a character, words are divided
    /// only in a language the theme names, and letters are never drawn as one:
    /// the reference does none of these, and the first would let a document
    /// look different where other fonts are at hand.
    ///
    /// `linebreaks: "optimized"` is asked for explicitly rather than being
    /// reached by turning justification on. The engine selects its optimal
    /// breaker only when `justify` is set and otherwise falls back to a greedy
    /// first-fit pass, so leaving this to `justify` would mean an unjustified
    /// document silently gets the worse algorithm.
    fn page_style(&mut self) {
        let typography = self.theme.typography();
        let avoidance = typography.avoidance.percent();
        let language = typography.hyphenation.as_ref();
        let _ = writeln!(
            self.out,
            "#set text({}, fallback: false, ligatures: false, overhang: false, hyphenate: {}{}, \
             costs: (orphan: {avoidance}%, widow: {avoidance}%))",
            listed(&self.styles.arguments(&typography.text, false)),
            language.is_some(),
            language.map_or_else(String::new, |tag| format!(
                ", lang: {}",
                string_literal(tag.as_str())
            )),
        );
        let _ = writeln!(
            self.out,
            "#set par(spacing: 0pt, leading: {}, linebreaks: \"optimized\", justify: {})",
            points(half_leading(&typography.text)),
            typography.alignment == Alignment::Justify,
        );
        let _ = writeln!(self.out, "#set align({})", side(typography.alignment));
    }
}

/// A heading to be written.
struct Heading<'a> {
    text: &'a Title,
    /// Where it is in the document's outline, counted from one.
    depth: u8,
    /// Which look it has.
    rank: HeadingRank,
    /// Where it is listed, as arguments of the engine's heading.
    place: &'a str,
}

/// The arguments of a heading that is in no list.
const UNLISTED: &str = "outlined: false, bookmarked: false, ";

/// What a heading says about where it is listed, as the arguments of the
/// engine's heading.
///
/// The supplement is what the engine would put before a reference to the
/// heading. None is ever made, so it is free to carry the entry to the table of
/// contents, which reads it back along with the rank of the heading.
fn listed_as(
    listing: &Listing,
    rank: HeadingRank,
    write: impl FnOnce(&InlineText) -> String,
) -> String {
    match listing {
        Listing::Unasked => String::new(),
        // Out of the table of contents, still in the PDF's own outline.
        Listing::TooDeep => "outlined: false, bookmarked: true, ".to_owned(),
        Listing::Hidden => UNLISTED.to_owned(),
        Listing::Entry(entry) => {
            format!("supplement: metadata(({}, {})), ", rank.get(), write(entry))
        }
    }
}

/// Whether something belongs under a heading `depth` deep that `next` follows.
const fn followed(depth: u8, next: Option<&PlanItem>) -> bool {
    match next {
        None | Some(PlanItem::Part { .. }) => false,
        Some(PlanItem::Heading { depth: other, .. }) => *other > depth,
        Some(_) => true,
    }
}

/// The side lines begin or end at, as the engine names it.
const fn side(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Left | Alignment::Justify => "left",
        Alignment::Center => "center",
        Alignment::Right => "right",
    }
}

#[cfg(test)]
mod tests {
    use adocpdf_core::document::{
        Block, Doctype, Document, HeadingLevel, InlineStyle, InlineText, Paragraph, Section,
    };
    use adocpdf_core::geometry::{Margins, PageGeometry};
    use adocpdf_core::header::{Author, Revision};
    use adocpdf_core::length::Length;
    use adocpdf_core::numbering::SectionNumber;
    use adocpdf_core::theme::{ThemeId, ThemeSet};
    use adocpdf_core::typography::Typography;
    use adocpdf_domain::document_plan::plan_document;

    use super::*;
    use crate::testing::{self, CODE, theme};

    fn wide_theme() -> Theme {
        Theme::new(
            PageGeometry::new(
                Length::from_millimeters(420.0).unwrap(),
                Length::from_millimeters(297.0).unwrap(),
                Margins::uniform(Length::from_millimeters(20.0).unwrap()),
            )
            .unwrap(),
            theme().typography().clone(),
        )
    }

    fn restyled_theme() -> Theme {
        Theme::new(
            *theme().geometry(),
            Typography::new(TextStyle {
                size: Length::from_points(13.0).unwrap(),
                ..theme().typography().text.clone()
            }),
        )
    }

    fn themes() -> ThemeSet {
        testing::themes()
            .with(ThemeId::new("wide").unwrap(), wide_theme())
            .with(ThemeId::new("restyled").unwrap(), restyled_theme())
    }

    fn emitted(plan: &LayoutPlan) -> String {
        emit(plan, &Fonts::load(plan.fonts()).unwrap()).markup
    }

    fn emit_document(document: &Document) -> String {
        emitted(&plan_document(document, &themes()).unwrap())
    }

    /// Counts the instructions about a page's size that the engine will act on.
    ///
    /// Every instruction the emitter produces starts its own line, so anything
    /// mid-line is inside a string literal and is inert content. Counting raw
    /// substrings would conflate the two and let an injection look like a pass.
    fn page_instructions(markup: &str) -> usize {
        markup
            .lines()
            .filter(|line| line.starts_with("#set page(width"))
            .count()
    }

    fn themed_section(theme: &str) -> Block {
        Block::Section(
            Section::new(InlineText::new("Section"), HeadingLevel::new(1).unwrap())
                .with_theme(ThemeId::new(theme).unwrap())
                .with_block(Block::Paragraph(Paragraph::new(InlineText::new("Body.")))),
        )
    }

    #[test]
    fn a_plain_document_sets_page_and_text_once() {
        let document = Document::new()
            .with_title(InlineText::new("Report"))
            .with_block(Block::Paragraph(Paragraph::new(InlineText::new("Body."))));

        let markup = emit_document(&document);

        assert_eq!(
            page_instructions(&markup),
            1,
            "an unthemed document needs exactly one page instruction, got:\n{markup}"
        );
        assert!(markup.contains(r#"#par("Body.")"#), "got:\n{markup}");
    }

    #[test]
    fn a_geometry_change_emits_a_second_page_instruction() {
        let document = Document::new().with_block(themed_section("wide"));

        let markup = emit_document(&document);

        assert_eq!(
            page_instructions(&markup),
            2,
            "the page instruction is what starts the new page, got:\n{markup}"
        );
    }

    #[test]
    fn a_typography_change_emits_no_page_instruction() {
        let document = Document::new().with_block(themed_section("restyled"));

        let markup = emit_document(&document);

        assert_eq!(
            page_instructions(&markup),
            1,
            "restyling must not break the page, got:\n{markup}"
        );
        assert!(markup.contains("size: 13pt"), "got:\n{markup}");
    }

    #[test]
    fn a_heading_carries_its_level() {
        let document = Document::new().with_block(Block::Section(Section::new(
            InlineText::new("Overview"),
            HeadingLevel::new(2).unwrap(),
        )));
        let document = Document::new().with_block(Block::Section(
            Section::new(InlineText::new("Above"), HeadingLevel::new(1).unwrap())
                .with_block(document.body()[0].clone()),
        ));

        let markup = emit_document(&document);

        // The level for the PDF's outline, and the size for the page: the rule
        // that draws the heading takes nothing from the engine's own.
        assert!(
            markup.contains(r#"heading(level: 2, "Overview")"#),
            "got:\n{markup}"
        );
        let drawn = markup
            .lines()
            .find(|line| line.contains("\"Overview\"") && line.contains("align("))
            .unwrap();
        assert!(drawn.contains("size: 20pt"), "got:\n{drawn}");
    }

    #[test]
    fn a_number_and_a_caption_are_emitted_as_literals_before_the_heading() {
        let section =
            |heading| Section::new(InlineText::new(heading), HeadingLevel::new(1).unwrap());
        let document = Document::new()
            .with_block(Block::Section(
                section("One").with_number(SectionNumber::new(vec![1, 2]).unwrap()),
            ))
            .with_block(Block::Section(
                section("Two").with_caption(InlineText::new("Annex \"A\":")),
            ));

        let markup = emit_document(&document);

        assert!(
            markup.contains(r#""1.2." + " " + "One")"#),
            "got:\n{markup}"
        );
        assert!(
            markup.contains(r#""Annex \"A\":" + " " + "Two")"#),
            "got:\n{markup}"
        );
    }

    #[test]
    fn source_text_reaches_the_output_only_as_a_literal() {
        let attack = r#"") #set page(width: 1cm) #par(""#;
        let document =
            Document::new().with_block(Block::Paragraph(Paragraph::new(InlineText::new(attack))));

        let markup = emit_document(&document);

        assert_eq!(
            page_instructions(&markup),
            1,
            "content must not be able to introduce a page instruction, got:\n{markup}"
        );
    }

    #[test]
    fn a_heading_cannot_smuggle_an_instruction() {
        let document = Document::new().with_block(Block::Section(Section::new(
            InlineText::new(r#"Innocent") #set page(width: 1cm) #heading(level: 1, ""#),
            HeadingLevel::new(1).unwrap(),
        )));

        let markup = emit_document(&document);

        assert_eq!(page_instructions(&markup), 1, "got:\n{markup}");
    }

    #[test]
    fn the_same_plan_always_emits_the_same_characters() {
        let document = Document::new()
            .with_title(InlineText::new("Report"))
            .with_block(themed_section("wide"));

        assert_eq!(
            emit_document(&document),
            emit_document(&document),
            "emission must be deterministic for output to be byte-identical"
        );
    }

    #[test]
    fn the_title_is_set_larger_than_body_text() {
        let document = Document::new().with_title(InlineText::new("Report"));

        let markup = emit_document(&document);

        assert!(markup.contains("size: 30pt"), "got:\n{markup}");
    }

    #[test]
    fn a_title_page_emits_each_part_of_the_header_as_planned() {
        let markup = emit_document(
            &Document::new()
                .with_doctype(Doctype::Book)
                .with_title(Title::new(InlineText::new("Main: Sub")).divided_at(":"))
                .with_author(Author::new(InlineText::new("Ann")))
                .with_author(Author::new(InlineText::new("Bob")))
                .with_revision(Revision::new().with_number(InlineText::new("7"))),
        );

        for expected in [
            r#"#par("Main")"#,
            r#"#par("Sub")"#,
            r#"#par("Ann" + ", " + "Bob")"#,
            r#"#par("7")"#,
        ] {
            assert!(markup.contains(expected), "no {expected} in:\n{markup}");
        }
    }

    #[test]
    fn a_divided_heading_is_outlined_whole_and_drawn_in_two_lines() {
        let title = Title::new(InlineText::new("One | Two")).divided_at(" |");
        let markup = emit_document(&Document::new().with_block(Block::Section(Section::new(
            title,
            HeadingLevel::new(1).unwrap(),
        ))));

        assert!(
            markup.contains(r#""One" + linebreak() + text("#) && markup.contains(r#", "Two")"#),
            "got:\n{markup}"
        );
        assert!(
            markup.contains(r#"heading(level: 1, "One | Two")"#),
            "got:\n{markup}"
        );
    }

    #[test]
    fn lengths_are_emitted_in_points() {
        assert_eq!(points(11.0), "11pt");
        assert_eq!(points(15.4), "15.4pt");
    }

    fn styled(style: InlineStyle, text: &str) -> InlineText {
        InlineText::from_nodes(vec![InlineNode::styled(
            style,
            vec![InlineNode::text(text)],
        )])
    }

    fn emit_paragraph(text: InlineText) -> String {
        let document = Document::new().with_block(Block::Paragraph(Paragraph::new(text)));
        let plan = plan_document(&document, &themes()).unwrap();
        emitted(&plan)
    }

    #[test]
    fn each_style_emits_its_own_engine_function() {
        for (style, expected) in [
            (InlineStyle::Strong, r"strong("),
            (InlineStyle::Emphasis, r#"emph("word")"#),
            (InlineStyle::Superscript, r"super("),
            (InlineStyle::Subscript, r"sub("),
            (InlineStyle::Highlight, r"highlight("),
        ] {
            let markup = emit_paragraph(styled(style, "word"));

            assert!(
                markup.contains(expected) && markup.contains(r#""word")"#),
                "expected {expected} for {style:?}, got:\n{markup}"
            );
        }
    }

    #[test]
    fn monospace_names_the_theme_s_monospace_family() {
        let markup = emit_paragraph(styled(InlineStyle::Monospace, "code"));

        assert!(
            markup.contains(&format!(r#"text(font: ("{CODE}", "DejaVu Sans"), "code")"#)),
            "monospace is a face change, and the face comes from the theme, got:\n{markup}"
        );
    }

    #[test]
    fn a_sequence_of_nodes_is_concatenated() {
        let text = InlineText::from_nodes(vec![
            InlineNode::text("Hello "),
            InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("world")]),
            InlineNode::text("."),
        ]);

        let markup = emit_paragraph(text);

        assert!(
            markup.contains(
                r#"#par("Hello " + strong(delta: 0, text(weight: "bold", "world")) + ".")"#
            ),
            "got:\n{markup}"
        );
    }

    #[test]
    fn nested_styles_nest_their_calls() {
        let text = InlineText::from_nodes(vec![InlineNode::styled(
            InlineStyle::Strong,
            vec![InlineNode::styled(
                InlineStyle::Emphasis,
                vec![InlineNode::text("both")],
            )],
        )]);

        assert!(
            emit_paragraph(text)
                .contains(r#"strong(delta: 0, text(weight: "bold", emph("both")))"#)
        );
    }

    #[test]
    fn a_hard_line_break_emits_a_break_call() {
        let text = InlineText::from_nodes(vec![
            InlineNode::text("one"),
            InlineNode::LineBreak,
            InlineNode::text("two"),
        ]);

        assert!(
            emit_paragraph(text).contains(r#"#par("one" + linebreak() + "two")"#),
            "a break the author asked for is an instruction, not a newline in a literal"
        );
    }

    #[test]
    fn styled_text_still_reaches_the_output_through_the_escaper() {
        // The injection boundary does not move because the text is inside a
        // style: every run is still a string literal.
        let attack = r#"") #set page(width: 1cm) #text(""#;
        let markup = emit_paragraph(styled(InlineStyle::Strong, attack));

        assert!(
            markup.contains(&string_literal(attack)),
            "the attack text must appear escaped, got:\n{markup}"
        );
        // The attack text does appear in the output — inside a string
        // literal, which is the point. What must not appear is a second page
        // *instruction*, so count instructions rather than substrings.
        let instructions = markup
            .lines()
            .filter(|line| line.starts_with("#set page(width"))
            .count();
        assert_eq!(
            instructions, 1,
            "only the emitter's own page instruction may appear, got:\n{markup}"
        );
    }

    #[test]
    fn empty_inline_content_still_emits_a_valid_expression() {
        let markup = emit_paragraph(InlineText::default());

        assert!(
            markup.contains(r#"#par("")"#),
            "an empty paragraph must still be a well-formed call, got:\n{markup}"
        );
    }
}
