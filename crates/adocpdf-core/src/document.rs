//! The document model: the constructs this renderer understands.
//!
//! Deliberately small. It covers the document title, nested sections,
//! paragraphs and inline text — the set the current specification names as
//! supported — and nothing else. Constructs outside it are reported as skipped
//! by the parser adapter rather than represented here as a half-measure.

use std::error::Error;
use std::fmt;

use crate::header::{Author, Revision};
use crate::numbering::{PartNumber, SectionNumber};
use crate::presentation::{ListPresentation, ParagraphPresentation};
use crate::settings::Setting;
use crate::theme::ThemeId;
use crate::title::Title;

/// A presentation applied to a run of inline content.
///
/// The set is closed, and deliberately so: it is exactly the inline formatting
/// the AsciiDoc language defines and this renderer honours. A style that is not
/// here cannot be represented, which is what stops an unsupported construct
/// being smuggled through as a half-measure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InlineStyle {
    /// Bold. AsciiDoc calls this *strong*.
    Strong,
    /// Italic. AsciiDoc calls this *emphasis*.
    Emphasis,
    /// Fixed-width, for code and literal text.
    Monospace,
    /// Raised above the baseline.
    Superscript,
    /// Lowered below the baseline.
    Subscript,
    /// Marked for attention.
    Highlight,
    /// Ruled beneath.
    Underline,
    /// Ruled through.
    Strikethrough,
    /// Set larger than the text around it.
    Larger,
    /// Set smaller than the text around it.
    Smaller,
}

impl InlineStyle {
    /// The style the role `name` asks for, if this renderer honours it.
    ///
    /// A role is a stylesheet class by origin, so most roles mean whatever a
    /// stylesheet says they mean and there is no stylesheet here. These four
    /// are the exception: the language documents them as typographic, so their
    /// meaning is the same wherever they appear. Everything else is reported
    /// by name rather than guessed at.
    #[must_use]
    pub fn from_role(name: &str) -> Option<Self> {
        match name {
            "underline" => Some(Self::Underline),
            "line-through" => Some(Self::Strikethrough),
            "big" => Some(Self::Larger),
            "small" => Some(Self::Smaller),
            _ => None,
        }
    }
}

/// A piece of inline content.
///
/// Styles nest rather than combine: text that is both bold and italic is a
/// [`InlineNode::Styled`] inside another, which is the shape the upstream
/// parser hands over, since it renders the inner content before the outer.
/// Representing a combination as a set on one node would mean flattening that
/// structure on the way in and inventing it again on the way out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineNode {
    /// Text with no internal structure, exactly as it appeared in the source.
    Text(String),
    /// Content set under one presentation.
    Styled {
        /// How the content is presented.
        style: InlineStyle,
        /// What the presentation applies to.
        children: Vec<Self>,
    },
    /// A break the author asked for, as opposed to one the layout engine
    /// chooses when it fills a line.
    LineBreak,
}

impl InlineNode {
    /// Creates a text node.
    #[must_use]
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    /// Creates a styled node around some content.
    #[must_use]
    pub fn styled(style: InlineStyle, children: Vec<Self>) -> Self {
        Self::Styled { style, children }
    }

    /// Appends this node's text to `out`, ignoring presentation.
    ///
    /// A hard line break contributes a newline, because a caller flattening
    /// inline content wants the text the reader would see, and the reader sees
    /// a break there.
    pub fn write_plain_text(&self, out: &mut String) {
        match self {
            Self::Text(text) => out.push_str(text),
            Self::Styled { children, .. } => {
                for child in children {
                    child.write_plain_text(out);
                }
            }
            Self::LineBreak => out.push('\n'),
        }
    }
}

/// A run of inline content: text, and the presentations applied to parts of it.
///
/// Text is stored exactly as it appeared in the source. It is *content*, so it
/// is never restricted to an alphabet the way an identifier or a family name
/// is; instead it passes through the escaper on its way to the output. Storing
/// it verbatim is what lets that escaping be the single chokepoint.
///
/// Structure is stored beside the text rather than encoded into it. A
/// representation that kept markers inside the string would put the escaper
/// back in the business of telling content apart from instructions, which is
/// exactly the distinction it exists to make unnecessary.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InlineText(Vec<InlineNode>);

impl InlineText {
    /// Creates inline text from a run of source text with no structure.
    ///
    /// Empty text yields no nodes at all rather than one empty node, so that
    /// two ways of spelling "nothing" do not compare unequal.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        if text.is_empty() {
            Self(Vec::new())
        } else {
            Self(vec![InlineNode::Text(text)])
        }
    }

    /// Creates inline text from already-structured content.
    #[must_use]
    pub fn from_nodes(nodes: Vec<InlineNode>) -> Self {
        Self(nodes)
    }

    /// The content, in document order.
    #[must_use]
    pub fn nodes(&self) -> &[InlineNode] {
        &self.0
    }

    /// The text a reader would see, with every presentation discarded.
    ///
    /// This is what the reporting paths want — a skipped-construct message
    /// names text, not typography — and what a caller comparing against source
    /// text wants. It is never what the emitter wants: emitting this would
    /// throw away the structure the model exists to carry.
    #[must_use]
    pub fn plain_text(&self) -> String {
        let mut out = String::new();
        for node in &self.0 {
            node.write_plain_text(&mut out);
        }
        out
    }

    /// Whether there is no text at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty() || self.plain_text().is_empty()
    }
}

impl From<Vec<InlineNode>> for InlineText {
    fn from(nodes: Vec<InlineNode>) -> Self {
        Self::from_nodes(nodes)
    }
}

impl fmt::Display for InlineText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.plain_text())
    }
}

/// How deeply a heading is nested.
///
/// Levels run from 1 (the outermost section under the document title) to
/// [`HeadingLevel::MAX`], matching the depth AsciiDoc itself allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeadingLevel(u8);

impl HeadingLevel {
    /// The outermost heading level.
    pub const MIN: u8 = 1;
    /// The innermost heading level.
    pub const MAX: u8 = 6;

    /// Creates a heading level.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidHeadingLevel`] when the level is outside
    /// [`HeadingLevel::MIN`]..=[`HeadingLevel::MAX`].
    pub fn new(level: u8) -> Result<Self, InvalidHeadingLevel> {
        if (Self::MIN..=Self::MAX).contains(&level) {
            Ok(Self(level))
        } else {
            Err(InvalidHeadingLevel { level })
        }
    }

    /// The level as a number.
    #[must_use]
    pub fn get(self) -> u8 {
        self.0
    }
}

/// A heading level outside the permitted range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidHeadingLevel {
    /// The level that was proposed.
    pub level: u8,
}

impl fmt::Display for InvalidHeadingLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "heading level must be between {} and {}, got {}",
            HeadingLevel::MIN,
            HeadingLevel::MAX,
            self.level
        )
    }
}

impl Error for InvalidHeadingLevel {}

/// A paragraph of body text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paragraph {
    text: InlineText,
    presentation: ParagraphPresentation,
}

impl Paragraph {
    /// Creates a paragraph set as the theme sets body text.
    #[must_use]
    pub fn new(text: InlineText) -> Self {
        Self {
            text,
            presentation: ParagraphPresentation::body(),
        }
    }

    /// Declares how the paragraph is set.
    #[must_use]
    pub const fn with_presentation(mut self, presentation: ParagraphPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    /// The paragraph's text.
    #[must_use]
    pub fn text(&self) -> &InlineText {
        &self.text
    }

    /// How the paragraph asked to be set.
    #[must_use]
    pub const fn presentation(&self) -> ParagraphPresentation {
        self.presentation
    }
}

/// A section: a heading and everything beneath it.
///
/// A section owns its nested content rather than sitting flat in a list, so the
/// subtree a theme override applies to is the subtree the type already
/// describes. Theme resolution then needs no separate notion of scope.
#[derive(Debug, Clone, PartialEq)]
pub struct Section {
    title: Title,
    level: HeadingLevel,
    number: Option<SectionNumber>,
    signifier: Option<InlineText>,
    caption: Option<InlineText>,
    theme: Option<ThemeId>,
    listed: bool,
    body: Vec<Block>,
}

impl Section {
    /// Creates a section with no theme override and no content.
    #[must_use]
    pub fn new(title: impl Into<Title>, level: HeadingLevel) -> Self {
        Self {
            title: title.into(),
            level,
            number: None,
            signifier: None,
            caption: None,
            theme: None,
            listed: true,
            body: Vec::new(),
        }
    }

    /// Gives the section its number.
    #[must_use]
    pub fn with_number(mut self, number: SectionNumber) -> Self {
        self.number = Some(number);
        self
    }

    /// Names what the section's number counts, as in "Chapter 1.".
    ///
    /// It is shown with the number and only with it.
    #[must_use]
    pub fn with_signifier(mut self, signifier: InlineText) -> Self {
        self.signifier = Some(signifier);
        self
    }

    /// Gives the section a caption to set before its heading, as an appendix
    /// has: "Appendix A:".
    #[must_use]
    pub fn with_caption(mut self, caption: InlineText) -> Self {
        self.caption = Some(caption);
        self
    }

    /// Keeps the section, and every section in it, out of the table of contents
    /// and the outline, as an article's abstract is.
    #[must_use]
    pub const fn unlisted(mut self) -> Self {
        self.listed = false;
        self
    }

    /// Whether the table of contents and the outline may name the section.
    #[must_use]
    pub const fn is_listed(&self) -> bool {
        self.listed
    }

    /// Declares the theme this section and its subtree render under.
    #[must_use]
    pub fn with_theme(mut self, theme: ThemeId) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Appends a block to the section's content.
    #[must_use]
    pub fn with_block(mut self, block: Block) -> Self {
        self.body.push(block);
        self
    }

    /// The section's heading text.
    #[must_use]
    pub const fn heading(&self) -> &InlineText {
        self.title.whole()
    }

    /// The heading with whatever subtitle it has.
    #[must_use]
    pub const fn title(&self) -> &Title {
        &self.title
    }

    /// How deeply the heading is nested.
    #[must_use]
    pub fn level(&self) -> HeadingLevel {
        self.level
    }

    /// The section's number, if it has one.
    #[must_use]
    pub const fn number(&self) -> Option<&SectionNumber> {
        self.number.as_ref()
    }

    /// The word to set before the number, if there is a number.
    #[must_use]
    pub const fn signifier(&self) -> Option<&InlineText> {
        match self.number {
            Some(_) => self.signifier.as_ref(),
            None => None,
        }
    }

    /// The caption set before the heading, if there is one.
    #[must_use]
    pub const fn caption(&self) -> Option<&InlineText> {
        self.caption.as_ref()
    }

    /// The theme this section declares, if any.
    #[must_use]
    pub fn theme(&self) -> Option<&ThemeId> {
        self.theme.as_ref()
    }

    /// The section's content.
    #[must_use]
    pub fn body(&self) -> &[Block] {
        &self.body
    }
}

/// A part of a book: a heading above a run of chapters.
///
/// Not a [`Section`] at a level above the first: an article has no parts, and
/// a level that meant something only in a book would have to be checked for
/// everywhere a section is handled.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    title: Title,
    number: Option<PartNumber>,
    signifier: Option<InlineText>,
    theme: Option<ThemeId>,
    body: Vec<Block>,
}

impl Part {
    /// Creates an unnumbered part with no theme override and no content.
    #[must_use]
    pub fn new(title: impl Into<Title>) -> Self {
        Self {
            title: title.into(),
            number: None,
            signifier: None,
            theme: None,
            body: Vec::new(),
        }
    }

    /// Gives the part its number.
    #[must_use]
    pub const fn with_number(mut self, number: PartNumber) -> Self {
        self.number = Some(number);
        self
    }

    /// Names what the part's number counts, as in "Part I:".
    ///
    /// It is shown with the number and only with it.
    #[must_use]
    pub fn with_signifier(mut self, signifier: InlineText) -> Self {
        self.signifier = Some(signifier);
        self
    }

    /// Declares the theme this part and everything in it render under.
    #[must_use]
    pub fn with_theme(mut self, theme: ThemeId) -> Self {
        self.theme = Some(theme);
        self
    }

    /// Appends a block to the part's content.
    #[must_use]
    pub fn with_block(mut self, block: Block) -> Self {
        self.body.push(block);
        self
    }

    /// The part's heading text.
    #[must_use]
    pub const fn heading(&self) -> &InlineText {
        self.title.whole()
    }

    /// The heading with whatever subtitle it has.
    #[must_use]
    pub const fn title(&self) -> &Title {
        &self.title
    }

    /// The part's number, if it has one.
    #[must_use]
    pub const fn number(&self) -> Option<PartNumber> {
        self.number
    }

    /// The word to set before the number, if there is a number.
    #[must_use]
    pub const fn signifier(&self) -> Option<&InlineText> {
        match self.number {
            Some(_) => self.signifier.as_ref(),
            None => None,
        }
    }

    /// The theme this part declares, if any.
    #[must_use]
    pub const fn theme(&self) -> Option<&ThemeId> {
        self.theme.as_ref()
    }

    /// The part's content: an introduction, then its chapters.
    #[must_use]
    pub fn body(&self) -> &[Block] {
        &self.body
    }
}

/// How many levels of heading a table of contents lists, from 0 to 5.
///
/// Zero lists the parts of a book and nothing beneath them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentsDepth(u8);

impl ContentsDepth {
    /// The deepest a table of contents can go.
    pub const MAX: u8 = 5;

    /// Every level there is.
    pub const DEEPEST: Self = Self(Self::MAX);

    /// Creates a depth.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidContentsDepth`] for anything deeper than
    /// [`Self::MAX`].
    pub const fn new(depth: u8) -> Result<Self, InvalidContentsDepth> {
        if depth > Self::MAX {
            Err(InvalidContentsDepth(depth))
        } else {
            Ok(Self(depth))
        }
    }

    /// Whether a section at `level` is listed.
    #[must_use]
    pub fn includes(self, level: HeadingLevel) -> bool {
        level.get() <= self.0
    }
}

/// A table of contents was asked to go deeper than there are levels to list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidContentsDepth(u8);

impl fmt::Display for InvalidContentsDepth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "a table of contents can list {} levels at most, not {}",
            ContentsDepth::MAX,
            self.0
        )
    }
}

impl Error for InvalidContentsDepth {}

/// Where the document's sections are listed, and how.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableOfContents {
    title: Option<InlineText>,
    depth: ContentsDepth,
    before_body: bool,
}

impl TableOfContents {
    /// Creates a table of contents with no title.
    #[must_use]
    pub const fn new(depth: ContentsDepth) -> Self {
        Self {
            title: None,
            depth,
            before_body: false,
        }
    }

    /// Gives it a title. An empty one is no title at all.
    #[must_use]
    pub fn with_title(mut self, title: InlineText) -> Self {
        self.title = (!title.is_empty()).then_some(title);
        self
    }

    /// Puts it before the body, with the title, rather than in it.
    ///
    /// The two can stand in the same place: one the body begins with is still
    /// on the first page of the body.
    #[must_use]
    pub const fn placed_before_body(mut self) -> Self {
        self.before_body = true;
        self
    }

    /// Whether it comes before the body rather than in it.
    #[must_use]
    pub const fn is_before_body(&self) -> bool {
        self.before_body
    }

    /// What it is headed, if anything.
    #[must_use]
    pub const fn title(&self) -> Option<&InlineText> {
        self.title.as_ref()
    }

    /// How many levels of heading it lists.
    #[must_use]
    pub const fn depth(&self) -> ContentsDepth {
        self.depth
    }
}

/// What kind of verbatim block this is.
///
/// The three differ in what the author meant, not in how they are set: all
/// three preserve their content exactly and are set in the monospace face. The
/// distinction is kept because it is the author's, and because a later change
/// that highlights source code will need it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VerbatimKind {
    /// A literal block: text to be shown as typed.
    Literal,
    /// A listing block: output, a transcript, or unlabelled code.
    Listing,
    /// A source block: code in a named language.
    Source,
}

/// Content preserved exactly as written.
///
/// The content is a plain string rather than [`InlineText`] because no
/// substitution is applied to it. Formatting characters inside a verbatim block
/// are content, and giving it inline structure would be a way to lose that.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verbatim {
    kind: VerbatimKind,
    content: String,
    fitted: bool,
    /// Whether empty content is one empty line rather than none; never set
    /// for content that is not empty.
    one_empty_line: bool,
}

impl Verbatim {
    /// Creates a verbatim block. Empty content holds no line.
    #[must_use]
    pub fn new(kind: VerbatimKind, content: impl Into<String>) -> Self {
        Self {
            kind,
            content: content.into(),
            fitted: false,
            one_empty_line: false,
        }
    }

    /// Marks it as holding a line, however empty that line is.
    ///
    /// One empty line and no line at all are both written as the empty
    /// string, and they are drawn differently: the first is a line's height,
    /// the second nothing. Content that is not empty holds a line already, so
    /// for it this changes nothing.
    #[must_use]
    pub fn holding_a_line(mut self) -> Self {
        self.one_empty_line = self.content.is_empty();
        self
    }

    /// Whether it holds no line at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.content.is_empty() && !self.one_empty_line
    }

    /// Asks for text small enough for its longest line.
    #[must_use]
    pub const fn fitted(mut self, fitted: bool) -> Self {
        self.fitted = fitted;
        self
    }

    /// Whether its text is made small enough for its longest line.
    #[must_use]
    pub const fn is_fitted(&self) -> bool {
        self.fitted
    }

    /// What kind of block it is.
    #[must_use]
    pub const fn kind(&self) -> VerbatimKind {
        self.kind
    }

    /// The content, exactly as written.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }
}

/// Which admonition this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdmonitionKind {
    /// Something worth knowing.
    Note,
    /// Advice.
    Tip,
    /// Something the reader must not miss.
    Important,
    /// Something that could go wrong.
    Caution,
    /// Something that will go wrong.
    Warning,
}

impl AdmonitionKind {
    /// The caption of one where the document gives none. Its case is the
    /// theme's to change.
    #[must_use]
    pub const fn caption(self) -> &'static str {
        match self {
            Self::Note => "Note",
            Self::Tip => "Tip",
            Self::Important => "Important",
            Self::Caution => "Caution",
            Self::Warning => "Warning",
        }
    }
}

/// A passage set apart from the flow of the text and labelled.
#[derive(Debug, Clone, PartialEq)]
pub struct Admonition {
    kind: AdmonitionKind,
    caption: InlineText,
    body: Vec<Block>,
}

impl Admonition {
    /// Creates an admonition, labelled with the caption of its kind.
    #[must_use]
    pub fn new(kind: AdmonitionKind, body: Vec<Block>) -> Self {
        Self {
            kind,
            caption: InlineText::new(kind.caption()),
            body,
        }
    }

    /// Labels it with `caption`.
    #[must_use]
    pub fn with_caption(mut self, caption: InlineText) -> Self {
        self.caption = caption;
        self
    }

    /// Which admonition it is.
    #[must_use]
    pub const fn kind(&self) -> AdmonitionKind {
        self.kind
    }

    /// What it is labelled with.
    #[must_use]
    pub const fn caption(&self) -> &InlineText {
        &self.caption
    }

    /// Its content.
    #[must_use]
    pub fn body(&self) -> &[Block] {
        &self.body
    }
}

/// Whether a quotation is prose or verse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuotationKind {
    /// Prose, which the layout engine may reflow.
    Quote,
    /// Verse, whose line breaks are the author's and must be kept.
    Verse,
}

/// A quotation, with whatever attribution the source supplied.
#[derive(Debug, Clone, PartialEq)]
pub struct Quotation {
    kind: QuotationKind,
    attribution: Option<InlineText>,
    citation: Option<InlineText>,
    body: Vec<Block>,
}

impl Quotation {
    /// Creates a quotation with no attribution.
    #[must_use]
    pub fn new(kind: QuotationKind, body: Vec<Block>) -> Self {
        Self {
            kind,
            attribution: None,
            citation: None,
            body,
        }
    }

    /// Names who is being quoted.
    #[must_use]
    pub fn with_attribution(mut self, attribution: InlineText) -> Self {
        self.attribution = Some(attribution);
        self
    }

    /// Names the work being quoted from.
    #[must_use]
    pub fn with_citation(mut self, citation: InlineText) -> Self {
        self.citation = Some(citation);
        self
    }

    /// Whether it is prose or verse.
    #[must_use]
    pub const fn kind(&self) -> QuotationKind {
        self.kind
    }

    /// Who is being quoted, if the source said.
    #[must_use]
    pub fn attribution(&self) -> Option<&InlineText> {
        self.attribution.as_ref()
    }

    /// The work being quoted from, if the source said.
    #[must_use]
    pub fn citation(&self) -> Option<&InlineText> {
        self.citation.as_ref()
    }

    /// The quoted content.
    #[must_use]
    pub fn body(&self) -> &[Block] {
        &self.body
    }
}

/// A container that holds other blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ContainerKind {
    /// An example, set apart from the text around it.
    Example,
    /// A sidebar, set apart more strongly still.
    Sidebar,
    /// An open block, which groups without a presentation of its own.
    Open,
    /// A summary of the document or of a chapter.
    Abstract,
}

/// A group of blocks.
#[derive(Debug, Clone, PartialEq)]
pub struct Container {
    kind: ContainerKind,
    body: Vec<Block>,
}

impl Container {
    /// Creates a container.
    #[must_use]
    pub fn new(kind: ContainerKind, body: Vec<Block>) -> Self {
        Self { kind, body }
    }

    /// What kind of container it is.
    #[must_use]
    pub const fn kind(&self) -> ContainerKind {
        self.kind
    }

    /// Its content.
    #[must_use]
    pub fn body(&self) -> &[Block] {
        &self.body
    }
}

/// What kind of list this is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ListKind {
    /// Items marked but not numbered.
    Unordered,
    /// Items numbered by their position.
    Ordered,
    /// Terms, each with a description.
    Description,
}

/// One item of a list.
#[derive(Debug, Clone, PartialEq)]
pub struct ListItem {
    term: Option<InlineText>,
    checkbox: Option<bool>,
    body: Vec<Block>,
}

impl ListItem {
    /// Creates an item with no term and no checkbox.
    #[must_use]
    pub fn new(body: Vec<Block>) -> Self {
        Self {
            term: None,
            checkbox: None,
            body,
        }
    }

    /// Gives the item the term it describes.
    ///
    /// Only a description list has terms; the others carry a marker or a
    /// number, which is the list's business rather than the item's.
    #[must_use]
    pub fn with_term(mut self, term: InlineText) -> Self {
        self.term = Some(term);
        self
    }

    /// Marks the item as one whose state a reader can see.
    ///
    /// `true` is checked and `false` unchecked. An item with no checkbox at
    /// all is a third thing — an ordinary item in a list that happens to hold
    /// checklist items — and is why this is an `Option` rather than a `bool`.
    #[must_use]
    pub const fn with_checkbox(mut self, checked: bool) -> Self {
        self.checkbox = Some(checked);
        self
    }

    /// The term this item describes, if it has one.
    #[must_use]
    pub fn term(&self) -> Option<&InlineText> {
        self.term.as_ref()
    }

    /// Whether the item shows a state, and which.
    #[must_use]
    pub const fn checkbox(&self) -> Option<bool> {
        self.checkbox
    }

    /// The item's content.
    #[must_use]
    pub fn body(&self) -> &[Block] {
        &self.body
    }
}

/// A list of items.
#[derive(Debug, Clone, PartialEq)]
pub struct List {
    kind: ListKind,
    presentation: ListPresentation,
    items: Vec<ListItem>,
}

impl List {
    /// Creates a list set the way its kind is set by default.
    #[must_use]
    pub fn new(kind: ListKind, items: Vec<ListItem>) -> Self {
        Self {
            kind,
            presentation: ListPresentation::stacked(),
            items,
        }
    }

    /// Declares how the list is set.
    #[must_use]
    pub const fn with_presentation(mut self, presentation: ListPresentation) -> Self {
        self.presentation = presentation;
        self
    }

    /// What kind of list it is.
    #[must_use]
    pub const fn kind(&self) -> ListKind {
        self.kind
    }

    /// How the list asked to be set.
    #[must_use]
    pub const fn presentation(&self) -> ListPresentation {
        self.presentation
    }

    /// Its items, in order.
    #[must_use]
    pub fn items(&self) -> &[ListItem] {
        &self.items
    }
}

/// A break in the flow of the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BreakKind {
    /// A visible division between passages.
    Thematic,
    /// The rest of the document starts on a new page.
    Page,
}

/// A unit of document content.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// A part of a book and every chapter in it.
    Part(Part),
    /// A list of the document's sections and the pages they begin on.
    Contents(TableOfContents),
    /// A section and everything nested beneath it.
    Section(Section),
    /// A heading that takes no part in the section hierarchy.
    ///
    /// What AsciiDoc calls a *discrete* heading. It is set as a heading and is
    /// nothing else: it opens no section, so the blocks after it belong to
    /// whatever encloses it, and the level of a section heading following it is
    /// the level that section would have had anyway.
    Heading {
        /// The heading text.
        text: InlineText,
        /// How deeply it appears to be nested.
        level: HeadingLevel,
    },
    /// A paragraph of body text.
    Paragraph(Paragraph),
    /// Content preserved exactly as written.
    Verbatim(Verbatim),
    /// A labelled passage, set apart from the text.
    Admonition(Admonition),
    /// A quotation, in prose or in verse.
    Quotation(Quotation),
    /// A group of blocks.
    Container(Container),
    /// A list of items.
    List(List),
    /// A thematic or page break.
    Break(BreakKind),
    /// A block with a title above it.
    ///
    /// A wrapper rather than a field on every block that can carry one: a
    /// title behaves the same way whatever it titles, and repeating the field
    /// would invite the blocks to disagree about it.
    Titled {
        /// The title.
        title: InlineText,
        /// What it titles.
        block: Box<Self>,
    },
}

/// What sort of document this is, and so how it is laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Doctype {
    /// Runs on from its title, one section after another.
    #[default]
    Article,
    /// Has a title page, and begins every part and chapter on a new page.
    Book,
}

/// A whole document.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    doctype: Doctype,
    title: Option<Title>,
    authors: Vec<Author>,
    revision: Revision,
    settings: Vec<Setting>,
    body: Vec<Block>,
}

impl Document {
    /// Creates an empty, untitled document.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Says what sort of document this is.
    #[must_use]
    pub const fn with_doctype(mut self, doctype: Doctype) -> Self {
        self.doctype = doctype;
        self
    }

    /// Sets the document title.
    #[must_use]
    pub fn with_title(mut self, title: impl Into<Title>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Adds an author after those already named.
    #[must_use]
    pub fn with_author(mut self, author: Author) -> Self {
        self.authors.push(author);
        self
    }

    /// Says which version of the document this is.
    #[must_use]
    pub fn with_revision(mut self, revision: Revision) -> Self {
        self.revision = revision;
        self
    }

    /// Chooses a setting over the one its theme has, and over the same one
    /// chosen before.
    #[must_use]
    pub fn with_setting(mut self, setting: Setting) -> Self {
        self.settings.push(setting);
        self
    }

    /// Appends a block to the document body.
    #[must_use]
    pub fn with_block(mut self, block: Block) -> Self {
        self.body.push(block);
        self
    }

    /// What sort of document this is. An article unless it was told otherwise.
    #[must_use]
    pub const fn doctype(&self) -> Doctype {
        self.doctype
    }

    /// The document title, if it has one.
    #[must_use]
    pub const fn title(&self) -> Option<&Title> {
        self.title.as_ref()
    }

    /// The document's authors, in the order the source names them.
    #[must_use]
    pub fn authors(&self) -> &[Author] {
        &self.authors
    }

    /// Which version of the document this is. Empty when the source is silent.
    #[must_use]
    pub const fn revision(&self) -> &Revision {
        &self.revision
    }

    /// The settings the document chooses for itself, in order.
    #[must_use]
    pub fn settings(&self) -> &[Setting] {
        &self.settings
    }

    /// The document's top-level content.
    #[must_use]
    pub fn body(&self) -> &[Block] {
        &self.body
    }

    /// Whether the document has no header and no content.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.authors.is_empty()
            && self.revision.is_empty()
            && self.body.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use crate::presentation::{Alignment, ListPresentation, ListStart, ParagraphPresentation};

    use super::*;

    fn text(value: &str) -> InlineText {
        InlineText::new(value)
    }

    fn level(value: u8) -> HeadingLevel {
        HeadingLevel::new(value).unwrap()
    }

    #[test]
    fn a_document_carries_a_title_and_content() {
        let document = Document::new()
            .with_title(text("Report"))
            .with_block(Block::Paragraph(Paragraph::new(text("Opening words."))));

        assert_eq!(document.title().unwrap().whole().plain_text(), "Report");
        assert_eq!(document.body().len(), 1);
    }

    #[test]
    fn empty_verbatim_content_holds_a_line_only_when_marked() {
        let none = Verbatim::new(VerbatimKind::Listing, "");
        assert!(none.is_empty());
        assert!(!none.holding_a_line().is_empty());
        assert!(!Verbatim::new(VerbatimKind::Listing, "x").is_empty());
    }

    #[test]
    fn marking_content_that_is_not_empty_changes_nothing() {
        let written = Verbatim::new(VerbatimKind::Literal, "code\n");
        assert_eq!(written.clone().holding_a_line(), written);
    }

    #[test]
    fn a_new_document_is_empty() {
        assert!(Document::new().is_empty());
    }

    #[test]
    fn a_document_carries_the_rest_of_its_header() {
        let document = Document::new()
            .with_title(Title::new(text("Report: A draft")).divided_at(":"))
            .with_author(Author::new(text("Ann")))
            .with_author(Author::new(text("Bob")))
            .with_revision(Revision::new().with_number(text("1.2")));

        assert_eq!(document.title().unwrap().subtitle(), Some(&text("A draft")));
        let names: Vec<String> = document
            .authors()
            .iter()
            .map(|author| author.name().plain_text())
            .collect();
        assert_eq!(names, ["Ann", "Bob"]);
        assert_eq!(document.revision().number(), Some(&text("1.2")));
    }

    #[test]
    fn a_header_is_nothing_more_than_its_title_unless_told() {
        let document = Document::new().with_title(text("Report"));

        assert_eq!(document.title().unwrap().subtitle(), None);
        assert!(document.authors().is_empty());
        assert!(document.revision().is_empty());
    }

    #[test]
    fn a_document_with_any_part_of_a_header_is_not_empty() {
        for document in [
            Document::new().with_title(text("T")),
            Document::new().with_author(Author::new(text("A"))),
            Document::new().with_revision(Revision::new().with_date(text("D"))),
        ] {
            assert!(!document.is_empty(), "{document:?}");
        }
    }

    #[test]
    fn a_section_nests_a_subsection_beneath_it() {
        let subsection = Section::new(text("Details"), level(2))
            .with_block(Block::Paragraph(Paragraph::new(text("Fine print."))));
        let section =
            Section::new(text("Overview"), level(1)).with_block(Block::Section(subsection));

        let Block::Section(nested) = &section.body()[0] else {
            panic!("expected the subsection to be nested inside the section");
        };
        assert_eq!(nested.heading().plain_text(), "Details");
        assert_eq!(nested.level().get(), 2);
    }

    #[test]
    fn a_paragraph_is_body_text_unless_it_declares_otherwise() {
        let paragraph = Paragraph::new(text("Words."));

        assert!(paragraph.presentation().is_body());
    }

    #[test]
    fn a_paragraph_remembers_the_presentation_it_declares() {
        let paragraph = Paragraph::new(text("Words."))
            .with_presentation(ParagraphPresentation::body().with_alignment(Alignment::Center));

        assert_eq!(
            paragraph.presentation().alignment(),
            Some(Alignment::Center)
        );
    }

    #[test]
    fn a_list_item_shows_no_state_unless_it_is_given_one() {
        assert_eq!(ListItem::new(Vec::new()).checkbox(), None);
        assert_eq!(
            ListItem::new(Vec::new()).with_checkbox(true).checkbox(),
            Some(true)
        );
        assert_eq!(
            ListItem::new(Vec::new()).with_checkbox(false).checkbox(),
            Some(false)
        );
    }

    #[test]
    fn a_list_remembers_the_presentation_it_declares() {
        let list = List::new(ListKind::Ordered, Vec::new()).with_presentation(
            ListPresentation::stacked().with_start(ListStart::parse("4").unwrap()),
        );

        assert_eq!(list.presentation().start().get(), 4);
    }

    #[test]
    fn a_discrete_heading_holds_no_content_of_its_own() {
        let block = Block::Heading {
            text: text("Aside"),
            level: level(2),
        };

        let Block::Heading {
            text: heading,
            level: at,
        } = &block
        else {
            panic!("expected a heading block");
        };
        assert_eq!(heading.plain_text(), "Aside");
        assert_eq!(at.get(), 2);
    }

    #[test]
    fn a_section_declares_no_theme_unless_told_to() {
        assert!(Section::new(text("Plain"), level(1)).theme().is_none());
    }

    #[test]
    fn a_section_carries_a_number_or_a_caption_only_when_given_one() {
        let plain = Section::new(text("Plain"), level(1));
        assert_eq!(plain.number(), None);
        assert_eq!(plain.caption(), None);

        let number = SectionNumber::new(vec![1]).unwrap();
        let numbered = plain.clone().with_number(number.clone());
        assert_eq!(numbered.number(), Some(&number));

        let captioned = plain.with_caption(text("Appendix A:"));
        assert_eq!(captioned.caption(), Some(&text("Appendix A:")));
    }

    #[test]
    fn a_document_is_an_article_unless_told_otherwise() {
        assert_eq!(Document::new().doctype(), Doctype::Article);
        assert_eq!(
            Document::new().with_doctype(Doctype::Book).doctype(),
            Doctype::Book
        );
    }

    #[test]
    fn a_part_holds_its_chapters() {
        let part = Part::new(text("Beginnings"))
            .with_number(PartNumber::new(1).unwrap())
            .with_theme(ThemeId::new("wide").unwrap())
            .with_block(Block::Section(Section::new(text("One"), level(1))));

        assert_eq!(part.heading(), &text("Beginnings"));
        assert_eq!(part.number(), PartNumber::new(1).ok());
        assert_eq!(part.theme().unwrap().as_str(), "wide");
        assert_eq!(part.body().len(), 1);
    }

    #[test]
    fn a_signifier_is_shown_only_with_the_number_it_names() {
        let section = Section::new(text("One"), level(1)).with_signifier(text("Chapter"));
        assert_eq!(section.signifier(), None);
        let section = section.with_number(SectionNumber::new(vec![1]).unwrap());
        assert_eq!(section.signifier(), Some(&text("Chapter")));

        let part = Part::new(text("One")).with_signifier(text("Part"));
        assert_eq!(part.signifier(), None);
        let part = part.with_number(PartNumber::new(1).unwrap());
        assert_eq!(part.signifier(), Some(&text("Part")));
    }

    #[test]
    fn a_table_of_contents_cannot_list_more_levels_than_there_are() {
        assert!(ContentsDepth::new(0).is_ok());
        assert!(ContentsDepth::new(5).is_ok());

        let refused = ContentsDepth::new(6).unwrap_err();
        assert!(refused.to_string().contains("5 levels at most, not 6"));
    }

    #[test]
    fn a_depth_includes_the_levels_down_to_it() {
        let two = ContentsDepth::new(2).unwrap();
        assert!(two.includes(level(1)));
        assert!(two.includes(level(2)));
        assert!(!two.includes(level(3)));
        assert!(!ContentsDepth::new(0).unwrap().includes(level(1)));
    }

    #[test]
    fn a_table_of_contents_with_an_empty_title_has_none() {
        let contents = TableOfContents::new(ContentsDepth::new(2).unwrap());
        assert_eq!(contents.title(), None);

        let titled = contents.with_title(text("Contents"));
        assert_eq!(titled.title(), Some(&text("Contents")));
        assert_eq!(titled.with_title(text("")).title(), None);
    }

    #[test]
    fn a_section_remembers_the_theme_it_declares() {
        let section =
            Section::new(text("Appendix"), level(1)).with_theme(ThemeId::new("wide").unwrap());

        assert_eq!(section.theme().unwrap().as_str(), "wide");
    }

    #[test]
    fn heading_levels_span_one_to_six() {
        for value in HeadingLevel::MIN..=HeadingLevel::MAX {
            assert_eq!(HeadingLevel::new(value).unwrap().get(), value);
        }
    }

    #[test]
    fn a_heading_level_of_zero_is_rejected() {
        assert_eq!(
            HeadingLevel::new(0),
            Err(InvalidHeadingLevel { level: 0 }),
            "level 0 is the document title, which is not a section heading"
        );
    }

    #[test]
    fn a_heading_nested_too_deeply_is_rejected() {
        let error = HeadingLevel::new(HeadingLevel::MAX + 1).unwrap_err();

        assert!(
            error.to_string().contains('7'),
            "message must report the offending level, got: {error}"
        );
    }

    #[test]
    fn a_styled_node_nests_another_inside_it() {
        let node = InlineNode::styled(
            InlineStyle::Strong,
            vec![
                InlineNode::text("bold "),
                InlineNode::styled(InlineStyle::Emphasis, vec![InlineNode::text("and italic")]),
            ],
        );

        let InlineNode::Styled { style, children } = &node else {
            panic!("expected a styled node");
        };
        assert_eq!(*style, InlineStyle::Strong);
        assert_eq!(children.len(), 2);

        let InlineNode::Styled { style: inner, .. } = &children[1] else {
            panic!("expected the nested span to survive");
        };
        assert_eq!(
            *inner,
            InlineStyle::Emphasis,
            "nesting carries both presentations"
        );
    }

    #[test]
    fn each_role_driven_style_survives_a_round_trip_through_inline_text() {
        for (role, style) in [
            ("underline", InlineStyle::Underline),
            ("line-through", InlineStyle::Strikethrough),
            ("big", InlineStyle::Larger),
            ("small", InlineStyle::Smaller),
        ] {
            assert_eq!(InlineStyle::from_role(role), Some(style));

            let text = InlineText::from_nodes(vec![InlineNode::styled(
                style,
                vec![InlineNode::text("word")],
            )]);

            let [InlineNode::Styled { style: kept, .. }] = text.nodes() else {
                panic!("expected one styled node for {role}");
            };
            assert_eq!(*kept, style);
            assert_eq!(text.plain_text(), "word");
        }
    }

    #[test]
    fn a_role_this_renderer_has_no_meaning_for_names_no_style() {
        assert_eq!(InlineStyle::from_role("myrole"), None);
        assert_eq!(
            InlineStyle::from_role("lead"),
            None,
            "a lead paragraph is block presentation, not an inline style"
        );
    }

    #[test]
    fn plain_text_flattens_a_nested_span() {
        let node = InlineNode::styled(
            InlineStyle::Strong,
            vec![
                InlineNode::text("a"),
                InlineNode::styled(InlineStyle::Emphasis, vec![InlineNode::text("b")]),
            ],
        );

        let mut out = String::new();
        node.write_plain_text(&mut out);

        assert_eq!(out, "ab", "flattening reports text, not presentation");
    }

    #[test]
    fn a_hard_line_break_flattens_to_a_newline() {
        let mut out = String::new();
        InlineNode::LineBreak.write_plain_text(&mut out);

        assert_eq!(
            out, "\n",
            "a reader sees a break there, so flattened text has one"
        );
    }

    #[test]
    fn inline_text_is_kept_exactly_as_written() {
        let source = "a #set page(width: 1cm) b $x$ \\ c";

        assert_eq!(
            text(source).plain_text(),
            source,
            "content must not be altered on the way in; escaping happens at emission"
        );
    }

    #[test]
    fn inline_text_flattens_its_structure_to_plain_text() {
        let structured = InlineText::from_nodes(vec![
            InlineNode::text("a "),
            InlineNode::styled(
                InlineStyle::Strong,
                vec![
                    InlineNode::text("b"),
                    InlineNode::styled(InlineStyle::Emphasis, vec![InlineNode::text("c")]),
                ],
            ),
            InlineNode::text("."),
        ]);

        assert_eq!(
            structured.plain_text(),
            "a bc.",
            "the reporting paths want the text a reader sees, not its typography"
        );
    }

    #[test]
    fn plain_source_text_becomes_a_single_node() {
        let text = InlineText::new("just words");

        assert_eq!(text.nodes(), [InlineNode::Text("just words".to_owned())]);
    }

    #[test]
    fn empty_inline_text_reports_itself_as_empty() {
        assert!(text("").is_empty());
        assert!(!text(" ").is_empty());
    }
}
