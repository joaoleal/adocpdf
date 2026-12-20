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

use adocpdf_core::block_look::BoxLook;
use adocpdf_core::document::{BreakKind, ContainerKind, InlineNode, InlineText};
use adocpdf_core::look::{AbstractLook, FirstLineLook, HeadingLook, HeadingRank, TitlePagePart};
use adocpdf_core::presentation::{Alignment, ParagraphPresentation};
use adocpdf_core::style::{Distance, FontStyle, Place, TextChange, TextStyle};
use adocpdf_core::theme::{Theme, ThemeTransition};
use adocpdf_core::title::Title;
use adocpdf_core::typography::FontFamily;
use adocpdf_domain::document_plan::{GroupKind, LayoutPlan, Listing, PlanItem};
use typst::foundations::{Str, Value};

use crate::boxes::Cut;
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
#[derive(Debug, Clone, PartialEq)]
pub struct Emitted {
    /// The engine source.
    pub markup: String,
    /// Every face it sets text in. The engine takes another, without a word,
    /// for one that is missing, so whoever compiles it looks first.
    pub faces: BTreeSet<(FontFamily, FontStyle)>,
    /// What is drawn where a page divides each box the source labels, by the
    /// number in its label, less one.
    pub(crate) cuts: Vec<Cut>,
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
        nested: 0,
        cuts: Vec::new(),
        gutter: None,
        padded: false,
        title_inside: None,
        followed: None,
        inset: 0.0,
    };

    emitter.out.push_str(BLOCKS_STAND_APART_AS_TOLD);
    emitter.out.push_str(MIDDLE_DOTS_KEEP_THEIR_WIDTH);
    emitter.page_style();
    page::pagination(&mut emitter.out, plan.pagination(), theme, &styles);
    page::set(&mut emitter.out, theme);
    emitter.items(plan.items());

    Emitted {
        markup: emitter.out,
        faces: styles.used(),
        cuts: emitter.cuts,
    }
}

/// The engine's own idea of the space between blocks, turned off: every space
/// on a page is one this crate writes. So is its idea of what is bold.
const BLOCKS_STAND_APART_AS_TOLD: &str =
    "#set block(above: 0pt, below: 0pt)\n#set strong(delta: 0)\n";

/// Middle dots side by side keep their width, as in the reference.
///
/// The engine takes `·` for the punctuation of Chinese and Japanese and narrows each of
/// two neighbours, in every language but the Chinese of Taiwan and Hong Kong,
/// and no setting turns that off. So a run of them is set in that language,
/// which changes nothing else about a dot: line breaking follows the
/// paragraph's language and not the run's, nothing hyphenates a dot, and the
/// dot is not Chinese script, so no space is put beside it. It applies to code
/// too, which a wrapper around the content could not reach.
pub const MIDDLE_DOTS_KEEP_THEIR_WIDTH: &str =
    "#show regex(\"\\u{b7}{2,}\"): set text(lang: \"zh\", region: \"TW\")\n";

/// How the text around a block is set.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Surroundings {
    pub(crate) style: TextStyle,
    pub(crate) alignment: Alignment,
    /// Whether the first line of a paragraph can be set in.
    pub(crate) indented: bool,
}

impl Surroundings {
    fn of(theme: &Theme) -> Self {
        Self {
            style: theme.typography().text.clone(),
            alignment: theme.typography().alignment,
            indented: true,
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
    pub(crate) styles: &'a Styles<'a>,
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
    /// Roughly how many elements the engine has opened around what comes next.
    pub(crate) nested: usize,
    /// What is drawn where a page divides each box with something to draw
    /// there, so far, in the order of their numbers.
    pub(crate) cuts: Vec<Cut>,
    /// The space below the box whose last paragraph comes next, which is kept
    /// on the page of that paragraph's last line.
    pub(crate) gutter: Option<f64>,
    /// Whether the last paragraph has that space already.
    pub(crate) padded: bool,
    /// The title of the block that comes next, where it stands inside it.
    pub(crate) title_inside: Option<InlineText>,
    /// Where a list that comes next is directly in an item of another: whether
    /// something comes after that item.
    pub(crate) followed: Option<bool>,
    /// How much narrower than a line of the body the place being written
    /// into is, in points: lists, boxes and columns each take some of it.
    pub(crate) inset: f64,
}

impl Emitter<'_> {
    pub(crate) fn items(&mut self, items: &[PlanItem]) {
        let gutter = self.gutter.take();
        for (index, item) in items.iter().enumerate() {
            let next = items.get(index + 1);
            if next.is_none() {
                self.gutter = gutter;
            }
            self.item(item, next);
        }
    }

    pub(crate) fn item(&mut self, item: &PlanItem, next: Option<&PlanItem>) {
        match item {
            PlanItem::Title(text) => self.title(text),
            PlanItem::TitlePage(header) => self.title_page(header),
            // Reached only through `title_page`, which knows how each is set.
            PlanItem::Subtitle(text) | PlanItem::Authors(text) | PlanItem::Revision(text) => {
                let part = TitlePagePart::default();
                let written = matches!(item, PlanItem::Revision(_));
                self.title_page_part(text, &part, &TextChange::default(), written);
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
            PlanItem::Fill => {
                self.owed = Owed::default();
                let _ = writeln!(self.out, "#v(1fr)");
            }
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

    /// The text as it is, with its formatting and nothing from a theme's block
    /// styles, and its spaces as the source has them, as the reference keeps
    /// an entry of the contents.
    fn plain(&self, text: &InlineText) -> String {
        self.inline_as_written(text, self.style())
    }

    /// `text` in `style`, keeping every space, tab and line feed where the
    /// reference does not normalize the text.
    pub(crate) fn inline_as_written(&self, text: &InlineText, style: &TextStyle) -> String {
        Inline::new(self.styles, self.theme.look(), self.widest())
            .keeping_whitespace()
            .write(text, style, Formatting::Replaces)
    }

    pub(crate) fn inline(
        &self,
        text: &InlineText,
        style: &TextStyle,
        formatting: Formatting,
    ) -> String {
        Inline::new(self.styles, self.theme.look(), self.widest()).write(text, style, formatting)
    }

    /// The same, for text that begins inside a word, as a piece of a divided
    /// one does where it does.
    fn piece(&self, text: &InlineText, style: &TextStyle, continues: bool) -> String {
        let inline = Inline::new(self.styles, self.theme.look(), self.widest());
        let inline = if continues {
            inline.continuing_a_word()
        } else {
            inline
        };
        inline.write(text, style, Formatting::Replaces)
    }

    /// How wide a line of the place being written into is, which no line in
    /// it is wider than.
    pub(crate) fn widest(&self) -> f64 {
        let geometry = self.theme.geometry();
        let margins = geometry.margins();
        geometry.width().points() - margins.left.points() - margins.right.points() - self.inset
    }

    /// How wide `text` is set in `style`, in its letters' case, as the
    /// advances of its letters add up: what the engine measures, less
    /// kerning and the formatting inside it.
    pub(crate) fn width_of(&self, text: &InlineText, style: &TextStyle) -> f64 {
        let plain = text.plain_text();
        let cased = style
            .letter_case
            .map_or_else(|| plain.clone(), |case| case.apply(&plain));
        self.styles.widths(&cased, style).iter().sum()
    }

    /// Writes what `write` does in a place `narrower` points narrower than
    /// the one around it.
    pub(crate) fn narrowed(&mut self, narrower: f64, write: impl FnOnce(&mut Self)) {
        let inset = self.inset;
        self.inset += narrower;
        write(self);
        self.inset = inset;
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
    pub(crate) fn text_expression(&self, block: &TextBlock<'_>) -> String {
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
            indented: true,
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
            let inline = Inline::new(self.styles, self.theme.look(), self.widest());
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
                let written = matches!(item, PlanItem::Revision(_));
                self.title_page_part(text, part, &look.text, written);
            }
        }
        if look.background.is_some() {
            page::fill(&mut self.out, self.theme.background());
        }
    }

    /// Emits one line of a title page: `keeping_whitespace` keeps its spaces as the
    /// source has them, as the reference keeps the revision line's.
    fn title_page_part(
        &mut self,
        text: &InlineText,
        part: &TitlePagePart,
        shared: &TextChange,
        as_written: bool,
    ) {
        let style = self.style().changed(shared).changed(&part.text);
        let alignment = self
            .theme
            .look()
            .title_page
            .alignment
            .unwrap_or_else(|| self.alignment());
        self.space(part.margin.top.points());
        let content = if as_written {
            self.inline_as_written(text, &style)
        } else {
            self.inline(text, &style, Formatting::Replaces)
        };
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
        let indented = self
            .surroundings
            .last()
            .is_none_or(|around| around.indented);
        self.space(0.0);
        let mut content = self.inline(text, &style, Formatting::Replaces);
        // Below a line the source ends there would be an empty one.
        if let Some(bottom) = self.gutter.take()
            && !ends_in_a_break(text)
        {
            let room = self
                .styles
                .room_below(&style, half_leading(&style) + bottom);
            content = format!("{content} + {room}");
            self.padded = true;
        }
        self.text_block(&TextBlock {
            content: &content,
            style: &style,
            alignment,
            // Only lines that begin at the margin can be set in from it.
            indent: match alignment {
                Alignment::Left | Alignment::Justify if indented => indent,
                _ => Distance::ZERO,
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
    ///
    /// That of a sidebar or of an admonition is inside it, so it waits.
    fn block_title(&mut self, text: &InlineText, next: Option<&PlanItem>) {
        if let Some(PlanItem::Group {
            kind: GroupKind::Container(ContainerKind::Sidebar) | GroupKind::Admonition(..),
            ..
        }) = next
        {
            self.title_inside = Some(text.clone());
        } else {
            self.caption(text, next);
        }
    }

    /// Emits the title of a block as a line above it.
    pub(crate) fn caption(&mut self, text: &InlineText, next: Option<&PlanItem>) {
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
        let alignment = alignment.unwrap_or_else(|| self.alignment());
        self.owed.margin += above;
        self.line_kept_with_the_next(text, &style, alignment, Formatting::Replaces);
        self.owed.margin = below;
    }

    pub(crate) fn owe_below_block(&mut self) {
        self.owed = Owed {
            leading: 0.0,
            margin: self.theme.look().block_margin.points(),
        };
    }

    fn block_break(&mut self, kind: BreakKind) {
        if kind == BreakKind::Thematic {
            self.thematic_break();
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
        let followed = self.followed.take();
        // An open block groups without a presentation of its own.
        if matches!(kind, GroupKind::Container(ContainerKind::Open)) {
            return self.items(children);
        }
        self.depth += 1;
        match kind {
            GroupKind::Admonition(admonition, caption) => {
                self.admonition(*admonition, caption, children);
            }
            GroupKind::Quotation {
                kind,
                attribution,
                citation,
            } => self.quotation(*kind, [attribution.as_ref(), citation.as_ref()], children),
            GroupKind::Container(ContainerKind::Sidebar) => self.sidebar(children),
            GroupKind::Container(ContainerKind::Abstract) => self.abstract_block(children),
            GroupKind::Container(ContainerKind::Example | ContainerKind::Open) => {
                self.example(children);
            }
            GroupKind::List { kind, presentation } => {
                self.list(*kind, *presentation, children, followed);
            }
            // Reached only through `list`, which knows which list the item is
            // in and so which element it becomes.
            GroupKind::ListItem { .. } => self.children(children),
        }
        self.depth -= 1;
    }

    /// Emits what `write` does with text set in `around`, saying so first.
    pub(crate) fn surrounded(&mut self, around: Surroundings, write: impl FnOnce(&mut Self)) {
        let set = listed(&self.changes(&around));
        if !set.is_empty() {
            let _ = writeln!(self.out, "#set text({set})");
        }
        let leading = half_leading(&around.style);
        let justified = around.alignment == Alignment::Justify;
        if (leading - half_leading(self.style())).abs() > f64::EPSILON
            || justified != (self.alignment() == Alignment::Justify)
        {
            let _ = writeln!(
                self.out,
                "#set par(leading: {}, justify: {justified})",
                points(leading),
            );
        }
        if side(around.alignment) != side(self.alignment()) {
            let _ = writeln!(self.out, "#set align({})", side(around.alignment));
        }
        self.surroundings.push(around);
        write(self);
        self.surroundings.pop();
    }

    /// Emits an abstract, whose first line can have a style of its own.
    fn abstract_block(&mut self, children: &[PlanItem]) {
        let look = self.theme.look().abstract_block.clone();
        let around = Surroundings {
            style: self.style().changed(&look.text),
            alignment: look.alignment.unwrap_or_else(|| self.alignment()),
            indented: true,
        };
        let frame = BoxLook {
            padding: look.padding,
            ..BoxLook::default()
        };
        self.space(0.0);
        self.out.push('#');
        let begun = self.begin_box(&frame);
        self.surrounded(around, |this| match children {
            [PlanItem::Paragraph { text, presentation }, rest @ ..]
                if presentation.is_body() && !look.first_line.is_plain() =>
            {
                this.first_line(text, &look.first_line);
                this.owe_below_paragraph(rest.first());
                this.items(rest);
            }
            _ => this.children(children),
        });
        self.pad_below(begun.bottom);
        self.end_box(begun);
        self.owe_below_block();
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
        let words = self.divided_where_wide(words(text), &style);
        // A line the source ends is never longer than that, and one the
        // reference ends before a word wider than any line stops there too.
        let ended = words
            .iter()
            .position(|word| word.text.nodes().contains(&InlineNode::LineBreak))
            .map_or(words.len(), |last| last + 1);
        let before_wide = words
            .iter()
            .skip(1)
            .position(|word| self.is_wide(&word.text, &style))
            .map_or(words.len(), |wide| wide + 1);
        let most = ended.min(before_wide);
        // The line ends before a word wider than any line even where every
        // word before it fits, as the source's own break ends it already.
        let ends = before_wide < ended;
        let in_first = |text: &InlineText, continues: bool| {
            let content = self.piece(text, &style, continues);
            self.styles.text(&content, &around, &style, false)
        };
        let in_rest = |text: &InlineText, continues: bool| self.piece(text, &around, continues);
        // A pair for each word, since the space after the last one on the line
        // is not set. A piece of a divided word is written as inside it, so
        // the word is capitalized once.
        let pairs = |words: &[Word], write: &dyn Fn(&InlineText, bool) -> String| {
            let pairs: Vec<_> = words
                .iter()
                .map(|word| {
                    let text = write(&word.text, word.continues);
                    format!("({text}, {}),", write(&word.space, true))
                })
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
             par(begin(few) + if {ends} or few < first.len() {{ linebreak(justify: {}) }} \
             + rest.slice(few).flatten().join())\n}})",
            self.alignment() == Alignment::Justify,
        );
        self.owed = Owed {
            leading: half_leading(&around),
            margin: 0.0,
        };
    }

    /// Whether `text` is wider than any line, set in `style` and in the
    /// letters' case it asks for: a word that fits in small letters may not
    /// in capitals.
    fn is_wide(&self, text: &InlineText, style: &TextStyle) -> bool {
        self.width_of(text, style) > self.widest()
    }

    /// `words`, with a first word wider than any line divided into its
    /// characters, any two of which a line may end between: the reference
    /// fills the first line with as many of them as fit.
    ///
    /// A character is a grapheme cluster, as the engine finds them, so an
    /// accent, a joined emoji, a flag or a Devanagari syllable is never cut
    /// in two. The reference divides between code points.
    ///
    /// The word is measured in the letters' case of the first line, and its
    /// pieces are capitalized as one word. Where the first line changes the
    /// letters' case, the reference writes a page no reader can open.
    fn divided_where_wide(&self, mut words: Vec<Word>, style: &TextStyle) -> Vec<Word> {
        let Some(first) = words.first() else {
            return words;
        };
        let plain = first
            .text
            .nodes()
            .iter()
            .all(|node| matches!(node, InlineNode::Text(_)));
        if !plain || !self.is_wide(&first.text, style) {
            return words;
        }
        let first = words.remove(0);
        let gap = || InlineText::from_nodes(vec![InlineNode::text("\u{200b}")]);
        let letters = first.text.plain_text();
        let mut letters: Vec<Word> = Str::from(letters)
            .clusters()
            .into_iter()
            .filter_map(|letter| match letter {
                Value::Str(letter) => Some(letter),
                _ => None,
            })
            .enumerate()
            .map(|(at, letter)| Word {
                text: InlineText::from_nodes(vec![InlineNode::text(letter.as_str())]),
                space: gap(),
                continues: at > 0,
            })
            .collect();
        if let Some(last) = letters.last_mut() {
            last.space = first.space;
        }
        letters.extend(words);
        letters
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
    /// look different where other fonts are at hand. The engine takes a
    /// language and its region apart, so `en-us` is `en` in `US`.
    ///
    /// `linebreaks: "simple"` fills each line in turn, as the reference does,
    /// justified or not. It is asked for explicitly: left to itself, the
    /// engine would choose its optimal breaker for justified text, which sets
    /// different words on each line than the reference does.
    ///
    /// A space is stretched to justify a line and never shrunk, as the
    /// reference does: shrinking would fit words on a line that the reference
    /// cannot, and set every justified paragraph tighter than there.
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
            language.map_or_else(String::new, |tag| match tag.as_str().split_once('-') {
                Some((lang, region)) => format!(
                    ", lang: {}, region: {}",
                    string_literal(lang),
                    string_literal(&region.to_ascii_uppercase())
                ),
                None => format!(", lang: {}", string_literal(tag.as_str())),
            }),
        );
        let _ = writeln!(
            self.out,
            "#set par(spacing: 0pt, leading: {}, linebreaks: \"simple\", justify: {}, \
             justification-limits: (spacing: (min: 100%, max: 150%)))",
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

/// Whether the last line of `text` ends where its source breaks it.
fn ends_in_a_break(text: &InlineText) -> bool {
    let mut nodes = text.nodes();
    loop {
        match nodes.last() {
            Some(InlineNode::LineBreak) => return true,
            Some(InlineNode::Styled { children, .. }) => nodes = children,
            _ => return false,
        }
    }
}

/// The side lines begin or end at, as the engine names it.
pub(crate) const fn side(alignment: Alignment) -> &'static str {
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
        emit(plan, &Fonts::load(plan.fonts())).markup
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
