//! Getting inline structure out of the parser, and into the model.
//!
//! # Why a tree walk
//!
//! `asciidoc-parser` hands over inline content as a tree,
//! [`asciidoc_parser::inlines::InlineNode`], built before any renderer runs.
//! This module walks that tree and builds the model's own [`InlineNode`]s
//! from it, one parser node at a time. Nothing is encoded into a string and
//! decoded back. Inline structure never travels as characters, so no
//! character a document can type means structure here, and none needs
//! refusing.
//!
//! A quote's attribution and citation title have a tree too, read by
//! [`map_attribution`].
//!
//! # Where a renderer is still involved
//!
//! An author's name and address, and a title set with `:doctitle:`, are the
//! reads with no tree upstream: the parser returns them only as rendered
//! strings. [`PlainTextRenderer`] is registered so that those strings are
//! plain text rather than HTML. It writes no markup and no markers, so there
//! is nothing in its output for anything to read back as structure.
//!
//! One thing in those strings is not yet text: a character reference, which
//! the parser writes as the author typed it without asking the renderer.
//! [`map_plain_text`] resolves them. It cannot tell one the author escaped
//! from one they meant, since both arrive as the same characters, so an
//! escaped reference there is resolved too. When upstream exposes a tree for
//! those reads, that limit and the renderer go together.

use adocpdf_core::document::{InlineNode, InlineStyle, InlineText};
use asciidoc_parser::attributes::{Attrlist, ElementAttribute};
use asciidoc_parser::document::InterpretedValue;
use asciidoc_parser::inlines::Callout;
use asciidoc_parser::inlines::{
    Anchor, CharRef, Footnote, Image, IndexTerm, InlineNode as ParsedNode, RawOrigin, Ref,
    RefVariant, Stem, StyleVariant, Styled, Ui, UiKind,
};
use asciidoc_parser::parser::{
    CharacterReplacementType, InlineRenderer, RenderContext, SpecialCharacter, XrefRenderParams,
};
use asciidoc_parser::strings::CowStr;
use asciidoc_parser::{HasSpan, Parser};

/// What a run of inline content carried.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DecodedInline {
    /// The content, ready for the model.
    pub text: InlineText,
    /// The constructs that were not honoured, in the order they close.
    ///
    /// Names only. Where in the source each sat is the caller's to supply:
    /// skips are reported at the enclosing block's location.
    pub unsupported: Vec<String>,
}

/// What a newline inside inline text means for the block being mapped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoftBreaks {
    /// The newline is where the author's editor wrapped the source, and the
    /// layout engine decides where the line really ends. This is what AsciiDoc
    /// means by a paragraph, and it is what almost every block wants.
    Fill,
    /// The newline is a line ending the author chose, and the reader must see
    /// it. A verse is the case: its shape is the content.
    Keep,
    /// The text is not laid out at all and must be handed back exactly as it
    /// arrived. Verbatim content is the case: it is read for its characters,
    /// and a newline in it is one of them.
    Preserve,
}

/// How a block's `subs` leaves the replacements substitution.
///
/// It decides what becomes of a character reference in the value of an
/// attribute the document defined. AsciiDoc escapes such a value when it is
/// set, and the replacements substitution is what turns the escaped reference
/// back into one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replacements {
    /// Applied after attribute references, as in any block that does not say
    /// otherwise.
    Applied,
    /// Not applied, or applied too early to see an attribute's value.
    Omitted,
}

/// Maps a run of the parser's inline nodes into the model.
///
/// For text under the normal substitutions; see [`map_inlines_under`] for a
/// block that may have chosen its own.
#[must_use]
pub fn map_inlines(nodes: &[ParsedNode<'_>], soft_breaks: SoftBreaks) -> DecodedInline {
    map_inlines_under(nodes, soft_breaks, Replacements::Applied)
}

/// Maps the inline nodes of a block that may have chosen its substitutions.
///
/// Every parser node kind 0.33 has is matched by name. Upstream marks the
/// enum `#[non_exhaustive]`, so a kind added later cannot fail to compile
/// here; it reaches a catch-all arm that keeps its source as text and reports
/// it, so that it is never silently dropped or wrongly mapped.
#[must_use]
pub fn map_inlines_under(
    nodes: &[ParsedNode<'_>],
    soft_breaks: SoftBreaks,
    replacements: Replacements,
) -> DecodedInline {
    let mut builder = Builder::new(soft_breaks, replacements);
    builder.nodes(nodes);
    builder.finish()
}

/// A line of a verbatim block's text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VerbatimLine {
    /// The characters of the line, without its line ending.
    pub text: String,
    /// Whether an index term or an anchor stood on the line.
    ///
    /// Neither draws anything here, but Asciidoctor still holds each as a tag
    /// when it decides which lines at a block's ends are blank, so the line
    /// stays even when nothing on it is drawn.
    pub holds_target: bool,
}

/// Maps the inline nodes of a verbatim block, line by line.
///
/// Every character is kept: a verbatim block is read for its characters, so
/// every space and newline in it is one the author typed. Which lines to drop
/// from its ends is the caller's decision; each line says whether something
/// stood on it that keeps it, which the text alone cannot say.
#[must_use]
pub fn map_verbatim(nodes: &[ParsedNode<'_>], replacements: Replacements) -> Vec<VerbatimLine> {
    let mut builder = Builder::new(SoftBreaks::Preserve, replacements);
    builder.held_lines = Some(Vec::new());
    builder.nodes(nodes);
    let held = builder.held_lines.take().unwrap_or_default();
    let text = builder.finish().text.plain_text();

    text.split('\n')
        .enumerate()
        .map(|(index, line)| VerbatimLine {
            text: line.to_owned(),
            holds_target: held.binary_search(&index).is_ok(),
        })
        .collect()
}

/// Maps a quote's attribution or citation title.
///
/// Read as a paragraph is, with one addition. An unquoted or double-quoted
/// attribute value has no substitutions applied, and the parser hands it over
/// as one text node holding what the author typed, references and all.
/// Asciidoctor PDF resolves those references when it sets the value, so they
/// are resolved here. Anywhere substitutions did apply, the special-characters
/// substitution has made every ampersand a node of its own, so no text node
/// holds a reference and the addition changes nothing: an escaped reference
/// stays escaped.
#[must_use]
pub fn map_attribution(nodes: &[ParsedNode<'_>]) -> DecodedInline {
    let mut builder = Builder::new(SoftBreaks::Fill, Replacements::Applied);
    builder.literal_text = true;
    builder.nodes(nodes);
    builder.finish()
}

/// Maps text the parser hands over as a string, such as an author's name.
///
/// The text is content and nothing else: its character references are
/// resolved, as body text's are, it is filled like a paragraph, and no
/// character in it is read as structure.
#[must_use]
pub fn map_plain_text(text: &str) -> DecodedInline {
    let mut builder = Builder::new(SoftBreaks::Fill, Replacements::Applied);
    builder.text(&resolve_references(text));
    builder.finish()
}

/// Replaces each character reference in `text` with the character it names.
///
/// Every piece after the first began with an ampersand. Nothing already
/// written is looked at again, so a reference is resolved once: `&amp;#167;`
/// is the text `&#167;`.
fn resolve_references(text: &str) -> String {
    let mut pieces = text.split('&');
    let mut out = pieces.next().unwrap_or_default().to_owned();

    for piece in pieces {
        if let Some((character, rest)) = leading_reference(piece) {
            out.push(character);
            out.push_str(rest);
        } else {
            out.push('&');
            out.push_str(piece);
        }
    }

    out
}

/// The character of the reference whose ampersand comes just before `text`,
/// and the text after it.
fn leading_reference(text: &str) -> Option<(char, &str)> {
    let (name, rest) = text.split_once(';')?;
    Some((referenced_character(name)?, rest))
}

/// Whether text that replaced `source` is, or may be, the value of an attribute
/// the document defined.
///
/// `source` is `{name}` for an attribute's value. AsciiDoc predefines values
/// such as `{nbsp}`, and unlike a document's own they are never escaped. A
/// parser that has read no document knows which they are.
///
/// Where the parser took an indent off the text, `source` is the whole block
/// instead, and nothing says which attribute the text came from. If there is
/// one at all, it is taken to be the document's.
fn may_be_document_defined(source: &str) -> bool {
    let name = source
        .strip_prefix('{')
        .and_then(|rest| rest.strip_suffix('}'));

    name.map_or_else(
        || source.contains('{'),
        |name| {
            !matches!(
                &*Parser::default().attribute_value(name),
                InterpretedValue::Value(value) if value.contains('&')
            )
        },
    )
}

/// What an open frame started.
#[derive(Debug)]
enum Frame {
    /// A presentation, which becomes a styled node when it closes.
    Styled(InlineStyle),
    /// An unsupported construct, whose content is kept but whose presentation
    /// is discarded when it closes.
    Unsupported(String),
}

/// Text gathered but not yet committed, and how many line endings it holds.
///
/// The count is kept as the text changes, so that the line being written is
/// known without reading back over everything written before it. Every change
/// to the text goes through a method here, which is what keeps the two in
/// step.
#[derive(Debug, Default)]
struct Pending {
    text: String,
    line_endings: usize,
}

impl Pending {
    fn push(&mut self, character: char) {
        self.line_endings += usize::from(character == '\n');
        self.text.push(character);
    }

    fn push_str(&mut self, text: &str) {
        self.line_endings += line_endings(text);
        self.text.push_str(text);
    }

    fn pop(&mut self) {
        if self.text.pop() == Some('\n') {
            self.line_endings -= 1;
        }
    }

    /// Removes the characters `drop` matches from the end.
    fn trim_end(&mut self, drop: fn(char) -> bool) {
        let kept = self.text.trim_end_matches(drop).len();
        self.line_endings -= self.text.get(kept..).map_or(0, line_endings);
        self.text.truncate(kept);
    }

    fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    fn take(&mut self) -> String {
        self.line_endings = 0;
        std::mem::take(&mut self.text)
    }
}

fn line_endings(text: &str) -> usize {
    text.matches('\n').count()
}

/// The line endings in what a node shows as plain text.
fn node_line_endings(node: &InlineNode) -> usize {
    let mut written = String::new();
    node.write_plain_text(&mut written);
    line_endings(&written)
}

/// Builds the model's nodes while the parser's tree is walked.
///
/// Text is gathered across adjacent text-bearing nodes and committed only at a
/// structural boundary. A paragraph's text arrives in pieces — around every
/// character reference, replacement and passthrough — and filling must see a
/// newline and the whitespace beside it as one run, whichever piece each came
/// from.
struct Builder {
    soft_breaks: SoftBreaks,
    replacements: Replacements,
    /// A stack of (what opened it, the nodes gathered inside it). The bottom
    /// frame is the content itself and is never popped.
    stack: Vec<(Option<Frame>, Vec<InlineNode>)>,
    pending: Pending,
    /// The line endings in the text the stack's frames hold, kept as nodes are
    /// added. Closing a frame moves nodes without changing that text.
    committed_line_endings: usize,
    unsupported: Vec<String>,
    /// Whether a text node may hold a character reference as typed, which
    /// only an attribute value that had no substitutions applied can.
    literal_text: bool,
    /// The lines, counted from zero, on which an index term or an anchor
    /// stood, in ascending order; noted only for verbatim text, which is the
    /// only text whose lines are kept.
    held_lines: Option<Vec<usize>>,
    /// The same lines, found by reading back over the whole text written so
    /// far, which is what the kept count must agree with.
    #[cfg(test)]
    recounted_lines: Option<Vec<usize>>,
}

impl Builder {
    fn new(soft_breaks: SoftBreaks, replacements: Replacements) -> Self {
        Self {
            soft_breaks,
            replacements,
            stack: vec![(None, Vec::new())],
            pending: Pending::default(),
            committed_line_endings: 0,
            unsupported: Vec::new(),
            literal_text: false,
            held_lines: None,
            #[cfg(test)]
            recounted_lines: None,
        }
    }

    fn nodes(&mut self, nodes: &[ParsedNode<'_>]) {
        let mut remaining = nodes;
        // The text the last node wrote as it stood. A character a reference
        // named is not in it, so a backslash found here is one to obey.
        let mut written = "";

        while let [node, after @ ..] = remaining {
            remaining = after;

            // A reference inside an attribute's value reaches the tree in two
            // pieces: its ampersand raw, then the rest as text.
            if let ParsedNode::Raw {
                value: ampersand,
                origin: RawOrigin::Substitution,
                location,
                ..
            } = node
                && ampersand.as_ref() == "&"
                && let [ParsedNode::Text { value, .. }, after_text @ ..] = after
                && let Some((character, rest)) = leading_reference(value)
            {
                if self.keeps_reference_literal(location.data(), written) {
                    self.text("&");
                    self.text(value);
                } else {
                    self.pending.push(character);
                    self.text(rest);
                }
                written = rest;
                remaining = after_text;
            } else {
                self.node(node);
                written = match node {
                    ParsedNode::Text { value, .. } => value,
                    _ => "",
                };
            }
        }
    }

    /// Whether the reference about to be written is to stay as it is, taking
    /// away the backslash that asked for it if one did.
    ///
    /// `source` is what the reference replaced and `before` the text written
    /// just before it. Only a value the document defined can be kept: it was
    /// escaped when it was set, so it is a reference only once the
    /// replacements substitution makes it one, and that substitution is also
    /// what reads a backslash before it.
    fn keeps_reference_literal(&mut self, source: &str, before: &str) -> bool {
        match self.replacements {
            Replacements::Omitted => may_be_document_defined(source),
            Replacements::Applied => {
                let escaped = before.ends_with('\\') && may_be_document_defined(source);
                if escaped {
                    self.pending.pop();
                }
                escaped
            }
        }
    }

    fn node(&mut self, node: &ParsedNode<'_>) {
        match node {
            ParsedNode::Text { value, .. } if self.literal_text => {
                self.text(&resolve_references(value));
            }
            ParsedNode::Text { value, .. } => self.text(value),
            ParsedNode::CharRef {
                value, location, ..
            } => self.char_ref(value, location.data()),
            ParsedNode::Raw { value, origin, .. } => match origin {
                RawOrigin::Passthrough(passthrough) => match &passthrough.source_text {
                    // A passthrough naming its own substitutions. Its value was
                    // produced by the parse's renderer and has no tree, so the
                    // author's own text is kept and the construct reported.
                    Some(source_text) => {
                        self.unsupported_text("passthrough with substitutions", source_text);
                    }
                    None => self.text(value),
                },
                // Raw output a substitution produced, and, as upstream advises,
                // raw output of an origin added after 0.33: either way it is
                // text, and reaches the model as text.
                _ => self.text(value),
            },
            ParsedNode::Styled(styled) => self.styled(styled),
            ParsedNode::Ref(reference) => self.reference(reference),
            ParsedNode::Image(image) => self.image(image),
            ParsedNode::Footnote(footnote) => self.footnote(footnote),
            // An anchor marks a place and shows nothing. Its id is named in the
            // report because it is nowhere on the page; its reference text is
            // what a cross-reference to it would show. A bibliography entry's
            // label is in the text already, beside the anchor.
            ParsedNode::Anchor(anchor) => {
                self.hold_line();
                self.unsupported_text(&format!("anchor {:?}", anchor.id.as_ref()), "");
            }
            ParsedNode::Ui(ui) => match &ui.kind {
                UiKind::Keyboard(keys) => {
                    self.unsupported_output("keyboard shortcut", &join(keys, "+"));
                }
                UiKind::Button(label) => self.unsupported_output("button", label),
                UiKind::Menu {
                    menu,
                    submenus,
                    item,
                    ..
                } => self.unsupported_output(
                    "menu selection",
                    &menu_path(menu, submenus, item.as_deref()),
                ),
                // A kind added upstream after 0.33: its source is kept as text,
                // and it is named, so that nothing is lost without a trace.
                _ => self.unsupported_text("user interface macro", node.span().data()),
            },
            // An invisible index term carries no text; it is still reported, so
            // its absence from the page is not a silent one. It leaves the text
            // on either side one text, as the reference leaves no tag there:
            // a run of spaces across it is one run, which an anchor's, which
            // the reference writes as a tag, is not.
            ParsedNode::IndexTerm(term) if term.children.is_empty() => {
                self.hold_line();
                self.unsupported.push("index term".to_owned());
            }
            ParsedNode::IndexTerm(term) => self.unsupported_nodes("index term", &term.children),
            ParsedNode::Callout(callout) => self.unsupported_text("callout", &callout.number),
            // Mathematical notation is not typeset as mathematics. Its text is
            // kept, unreported, which is what stops the notation being lost.
            ParsedNode::Stem(stem) => {
                if stem.children.is_empty() {
                    self.text(&stem.value);
                } else {
                    self.nodes(&stem.children);
                }
            }
            ParsedNode::LineBreak { .. } => {
                self.flush();
                self.push_node(InlineNode::LineBreak);
            }
            // A node kind added upstream after 0.33. The compiler cannot point
            // it out, because the enum is `#[non_exhaustive]`, so it is kept
            // as the text the author wrote and named in the report. The
            // release notes of each upgrade are where a new kind is found.
            _ => self.unsupported_text("inline construct", node.span().data()),
        }
    }

    /// `source` is what the author wrote, for a kind this version cannot name.
    fn char_ref(&mut self, value: &CharRef<'_>, source: &str) {
        match value {
            CharRef::Special(character) => self.pending.push(*character),
            // The zero-width space upstream appends to an em dash between
            // words and to an ellipsis is kept: the reference ends a line at
            // it, and a dash or an ellipsis typed as itself it does not. It is
            // a character like any other; the emitter keeps it out of the
            // text a reader copies, as the reference does.
            CharRef::Replacement(replacement) => self.pending.push_str(replacement),
            CharRef::Entity(entity) => {
                let mut resolved = String::new();
                resolve_entity(entity, &mut resolved);
                self.pending.push_str(&resolved);
            }
            _ => self.unsupported_text("character reference", source),
        }
    }

    /// The quote's own presentation inside, then each role around it, so that
    /// `[.underline]*bold*` reaches the page as both. The first role is the
    /// innermost, as each one wraps everything decided before it.
    fn styled(&mut self, styled: &Styled<'_>) {
        let SpanRoles {
            roles,
            first_entry_read,
        } = span_roles(styled);
        for role in roles.iter().rev() {
            // A role is a stylesheet class by origin, and there is no
            // stylesheet to consult. One with no typographic meaning here is
            // named, and its text kept.
            self.open(InlineStyle::from_role(role).map_or_else(
                || Frame::Unsupported(format!("role {role:?}")),
                Frame::Styled,
            ));
        }

        let style = match styled.variant {
            StyleVariant::Strong => Some(InlineStyle::Strong),
            StyleVariant::Emphasis => Some(InlineStyle::Emphasis),
            StyleVariant::Code => Some(InlineStyle::Monospace),
            StyleVariant::Mark => Some(InlineStyle::Highlight),
            StyleVariant::Superscript => Some(InlineStyle::Superscript),
            StyleVariant::Subscript => Some(InlineStyle::Subscript),
            // Curved quotation marks are typography, not a presentation, so
            // they are characters rather than a span.
            StyleVariant::DoubleQuote => {
                self.quoted('\u{201c}', '\u{201d}', &styled.children);
                None
            }
            StyleVariant::SingleQuote => {
                self.quoted('\u{2018}', '\u{2019}', &styled.children);
                None
            }
            // A span with no presentation of its own: its text is its meaning.
            StyleVariant::Unquoted => {
                self.nodes(&styled.children);
                None
            }
            // A presentation added upstream after 0.33: its text is kept, and
            // the span is named.
            _ => {
                self.unsupported_nodes("span style", &styled.children);
                None
            }
        };
        if let Some(style) = style {
            self.open(Frame::Styled(style));
            self.nodes(&styled.children);
            self.close();
        }

        for _ in &roles {
            self.close();
        }

        // Nothing can link to an id yet, and the language defines no option
        // for a span. Neither encloses anything or presents anything, so each
        // is reported directly rather than opened as a frame: dropping one
        // would lose whatever the author wrote in it without a trace.
        self.unsupported
            .extend(span_other_attributes(styled, first_entry_read));
    }

    fn quoted(&mut self, open: char, close: char, children: &[ParsedNode<'_>]) {
        self.pending.push(open);
        self.nodes(children);
        self.pending.push(close);
    }

    fn reference(&mut self, reference: &Ref<'_>) {
        let construct = match reference.variant {
            RefVariant::Link => "link",
            RefVariant::Xref => "cross-reference",
            _ => "reference",
        };
        // The text a reader sees; where it pointed is tier 3. A reference with
        // no text of its own shows its target, as written. A link that shows
        // its own address may end a line inside it where the reference lets
        // one end.
        let bare = reference.variant == RefVariant::Link
            && (reference.children.is_empty()
                || reference.roles.iter().any(|role| role.as_ref() == "bare"));
        if bare {
            let address = match self.replacements {
                Replacements::Applied => resolve_references(&reference.target),
                Replacements::Omitted => reference.target.to_string(),
            };
            self.unsupported_text(construct, &breakable_uri(&address));
        } else if reference.children.is_empty() {
            self.unsupported_output(construct, &reference.target);
        } else {
            self.unsupported_nodes(construct, &reference.children);
        }
    }

    fn image(&mut self, image: &Image<'_>) {
        let construct = if image.is_icon {
            "icon"
        } else {
            "inline image"
        };
        // The target is never resolved, let alone read: reading a file the
        // document names is the `project-sandbox` requirement's business.
        let text = image.alt.as_deref().unwrap_or(&image.target);
        self.unsupported_output(construct, text);
    }

    fn footnote(&mut self, footnote: &Footnote<'_>) {
        // The footnote keeps its marker, as it did when its body was out of
        // reach. Setting the body at the foot of the page is a separate change.
        let text = match (&footnote.number, &footnote.id) {
            (Some(number), _) => format!("[{number}]"),
            (None, Some(id)) => id.to_string(),
            (None, None) => String::new(),
        };
        self.unsupported_text("footnote", &text);
    }

    /// An unsupported construct whose text the parser gives as it would write
    /// it out: a typed ampersand escaped, and a reference as it was typed.
    fn unsupported_output(&mut self, construct: &str, text: &str) {
        match self.replacements {
            Replacements::Applied => self.unsupported_text(construct, &resolve_references(text)),
            // As for an attribute's value, a reference may be the document's
            // own and literal here, and nothing in a string says whether it is.
            Replacements::Omitted => self.unsupported_text(construct, text),
        }
    }

    fn unsupported_text(&mut self, construct: &str, text: &str) {
        self.open(Frame::Unsupported(construct.to_owned()));
        self.text(text);
        self.close();
    }

    fn unsupported_nodes(&mut self, construct: &str, nodes: &[ParsedNode<'_>]) {
        self.open(Frame::Unsupported(construct.to_owned()));
        self.nodes(nodes);
        self.close();
    }

    fn text(&mut self, text: &str) {
        self.pending.push_str(text);
    }

    /// Notes that something which draws nothing, but keeps its line in
    /// verbatim text, stands on the line being written.
    fn hold_line(&mut self) {
        #[cfg(test)]
        if self.recounted_lines.is_some() {
            let line = self.recounted_line();
            self.recounted_lines.get_or_insert_default().push(line);
        }
        if let Some(held) = &mut self.held_lines {
            held.push(self.committed_line_endings + self.pending.line_endings);
        }
    }

    /// The line being written, counted the slow way: by writing out every
    /// node gathered so far and the text still pending.
    #[cfg(test)]
    fn recounted_line(&self) -> usize {
        let mut written = String::new();
        for (_, nodes) in &self.stack {
            for node in nodes {
                node.write_plain_text(&mut written);
            }
        }
        written.push_str(&self.pending.text);
        line_endings(&written)
    }

    fn open(&mut self, frame: Frame) {
        self.flush();
        self.stack.push((Some(frame), Vec::new()));
    }

    fn close(&mut self) {
        self.flush();
        close(&mut self.stack, &mut self.unsupported);
    }

    fn push_node(&mut self, node: InlineNode) {
        if let Some((_, nodes)) = self.stack.last_mut() {
            self.committed_line_endings += node_line_endings(&node);
            nodes.push(node);
        }
    }

    /// Moves gathered text into the frame it belongs to, honouring the soft
    /// break rule.
    fn flush(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        let gathered = self.pending.take();
        let Some((_, nodes)) = self.stack.last_mut() else {
            return;
        };

        // Filling turns line endings into spaces, and keeping them turns them
        // into breaks, so what is counted is what was committed.
        let before = nodes.len();
        match self.soft_breaks {
            SoftBreaks::Fill => nodes.push(InlineNode::Text(fill(&gathered))),
            SoftBreaks::Keep => push_lines(&gathered, nodes),
            SoftBreaks::Preserve => nodes.push(InlineNode::Text(gathered)),
        }
        self.committed_line_endings += nodes
            .get(before..)
            .map_or(0, |added| added.iter().map(node_line_endings).sum());
    }

    fn finish(mut self) -> DecodedInline {
        // Whitespace the content ends with is not content: the newline before
        // a closing delimiter, a trailing space. Trimmed before it is filled or
        // split into lines, so a verse cannot end on an empty one. Only text
        // still pending is trimmed — a span or a break ends the content as much
        // as a character does. Preserved text is left whole: which of its
        // lines end it is decided line by line, by `map_verbatim`'s caller.
        if self.soft_breaks != SoftBreaks::Preserve {
            self.pending.trim_end(is_fillable);
        }
        self.flush();
        // Every `open` is paired with a `close`, so nothing is left to close
        // here; if a pairing were ever missed, its content would still be
        // kept. The frames are counted first because `close` may decline to
        // remove one: waiting for the stack to shrink could wait forever.
        for _ in 1..self.stack.len() {
            close(&mut self.stack, &mut self.unsupported);
        }

        let mut nodes = self.stack.pop().map(|(_, nodes)| nodes).unwrap_or_default();
        if self.soft_breaks != SoftBreaks::Preserve {
            tidy_around_breaks(&mut nodes);
        }

        DecodedInline {
            text: InlineText::from_nodes(nodes),
            unsupported: self.unsupported,
        }
    }
}

/// Every role a styled span carries, in the order upstream's own HTML renderer
/// writes them into the `class` attribute.
///
/// `Styled::roles` is that list: a bare first entry (`[underline]#x#`, which
/// Asciidoctor reads as a role), shorthand `.role`s, `role=`, and — when none
/// of those is there and the span has no id — a quote-delimited first entry
/// kept verbatim, quotes included (`["x"]#y#`). An entry may still hold
/// spaces, as a class attribute does, and may repeat a role (`[x x]#y#`), so
/// each is split on whitespace and a role named twice is one role.
///
/// Also says whether the first entry of the attribute list was read as a
/// quoted role, which is the one case nothing else reads it.
fn span_roles(styled: &Styled<'_>) -> SpanRoles {
    let mut roles: Vec<String> = Vec::new();
    for role in styled
        .roles
        .iter()
        .flat_map(|entry| entry.split_whitespace())
    {
        push_once(&mut roles, role);
    }

    // Upstream's own rule for its fallback: the first positional entry has no
    // shorthand, the span has no id and no `role=`, and a role came of it.
    let first_entry_read = !styled.roles.is_empty()
        && styled.id.is_none()
        && styled.attrs.named_attribute("role").is_none()
        && styled
            .attrs
            .nth_attribute(1)
            .is_some_and(|first| first.shorthand_items().is_empty());

    SpanRoles {
        roles,
        first_entry_read,
    }
}

/// A styled span's roles, and whether its quoted first entry became one.
struct SpanRoles {
    roles: Vec<String>,
    first_entry_read: bool,
}

/// Every part of a styled span's attribute list that is not a role, as the
/// names the skipped report gives them: each id, then each option, then each
/// other entry as written.
///
/// Upstream reads the first entry's shorthand, the first `role=`, the first
/// `opts=` and the first `options=`, and a span's id; everything else in the
/// list is in no field of `Styled`. Walking the entries themselves is what
/// guarantees none is passed over: an entry nothing here reads is an
/// `attribute`, so a spelling added upstream is reported rather than lost.
/// `quoted_first_read` is whether [`span_roles`] took a quoted first entry as
/// a role.
fn span_other_attributes(styled: &Styled<'_>, quoted_first_read: bool) -> Vec<String> {
    let attrs = &styled.attrs;
    let first = attrs.nth_attribute(1);
    let read_by_upstream = |attribute: &ElementAttribute<'_>, name: &str| {
        attrs
            .named_attribute(name)
            .is_some_and(|read| std::ptr::eq(read, attribute))
    };

    let mut ids: Vec<String> = Vec::new();
    if let Some(id) = styled.id.as_deref() {
        push_once(&mut ids, id);
    }
    let mut others: Vec<String> = Vec::new();

    for attribute in attrs.attributes() {
        match attribute.name() {
            Some("id") => push_once(&mut ids, attribute.value()),
            Some(name @ ("role" | "opts" | "options")) if read_by_upstream(attribute, name) => {}
            Some(name) => others.push(format!("{name}={}", attribute.value())),
            None if first.is_some_and(|first| std::ptr::eq(first, attribute)) => {
                let shorthand = attribute.shorthand_items();
                // Only the first `#` item is the span's id upstream; the rest
                // are ids all the same, and as unreachable as the first.
                for id in shorthand.iter().filter_map(|item| item.strip_prefix('#')) {
                    push_once(&mut ids, id);
                }
                if shorthand.is_empty() && !quoted_first_read {
                    others.push(attribute.value().to_owned());
                }
            }
            None => others.push(attribute.value().to_owned()),
        }
    }

    let mut options: Vec<String> = Vec::new();
    for option in attrs.options() {
        push_once(&mut options, option);
    }

    ids.iter()
        .map(|id| format!("id {id:?}"))
        .chain(options.iter().map(|option| format!("option {option:?}")))
        .chain(others.iter().map(|other| format!("attribute {other:?}")))
        .collect()
}

/// Adds `value` unless it is already there, keeping first occurrences in
/// order.
fn push_once(values: &mut Vec<String>, value: &str) {
    if !values.iter().any(|seen| seen == value) {
        values.push(value.to_owned());
    }
}

/// Closes the innermost frame, folding it into its parent.
fn close(stack: &mut Vec<(Option<Frame>, Vec<InlineNode>)>, unsupported: &mut Vec<String>) {
    // Never pop the bottom frame: there would be nowhere left to put the rest
    // of the content.
    if stack.len() <= 1 {
        return;
    }

    let Some((frame, children)) = stack.pop() else {
        return;
    };

    match frame {
        Some(Frame::Styled(style)) => {
            if let Some((_, nodes)) = stack.last_mut() {
                nodes.push(InlineNode::styled(style, children));
            }
        }
        Some(Frame::Unsupported(name)) => {
            // The text is kept and the presentation is not: an unsupported
            // construct contributes its content to the page as ordinary text.
            unsupported.push(name);
            if let Some((_, nodes)) = stack.last_mut() {
                nodes.extend(children);
            }
        }
        None => {}
    }
}

fn join(parts: &[CowStr<'_>], separator: &str) -> String {
    parts
        .iter()
        .map(|part| -> &str { part })
        .collect::<Vec<_>>()
        .join(separator)
}

/// A menu selection as a reader sees it: "File ▸ Save".
fn menu_path(menu: &str, submenus: &[CowStr<'_>], item: Option<&str>) -> String {
    let mut path: Vec<&str> = vec![menu];
    path.extend(submenus.iter().map(|submenu| -> &str { submenu }));
    if let Some(item) = item {
        path.push(item);
    }
    path.join(" \u{25b8} ")
}

/// Writes the character an entity names, or the entity as written.
///
/// `entity` is as the author typed it, `&` and `;` included.
fn resolve_entity(entity: &str, dest: &mut String) {
    match entity
        .strip_prefix('&')
        .and_then(|rest| rest.strip_suffix(';'))
    {
        Some(name) => resolve_character_reference(name, dest),
        None => dest.push_str(entity),
    }
}

/// Writes the character a reference names, or the reference as written.
fn resolve_character_reference(name: &str, dest: &mut String) {
    if let Some(character) = referenced_character(name) {
        dest.push(character);
    } else {
        dest.push('&');
        dest.push_str(name);
        dest.push(';');
    }
}

/// The character a reference names, given what stands between its `&` and `;`.
///
/// Numeric references are resolved arithmetically, and the five references XML
/// itself defines are resolved from a table. A named reference outside that set
/// is left exactly as the author wrote it: resolving the rest would mean
/// embedding the whole HTML entity table for a construct the specification does
/// not require, and silently dropping it would lose text.
fn referenced_character(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        _ => numeric_character_reference(name),
    }
}

/// A link's address as the reference shows a link that has no text of its
/// own: with a zero-width space after each `/`, `?`, `&` and `#` past the
/// scheme, where it may end a line, and none that would leave a single
/// character after it.
fn breakable_uri(uri: &str) -> String {
    let (scheme, address) = uri
        .find("://")
        .map_or(("", uri), |at| uri.split_at(at + "://".len()));
    let letters: Vec<char> = address.chars().collect();
    let mut shown = String::from(scheme);
    for (index, &letter) in letters.iter().enumerate() {
        shown.push(letter);
        if matches!(letter, '/' | '?' | '&' | '#') && index + 2 < letters.len() {
            shown.push('\u{200b}');
        }
    }
    shown
}

/// Resolves `#8212` or `#x2014` to the character it names.
///
/// Accepts what AsciiDoc accepts, two to five digits after `#` or `#x`, and
/// nothing looser. The parser applies that rule to body text before it gets
/// here; text that arrives as a string has been through no such filter.
fn numeric_character_reference(name: &str) -> Option<char> {
    let number = name.strip_prefix('#')?;
    let (digits, radix) = number
        .strip_prefix('x')
        .map_or((number, 10), |digits| (digits, 16));

    // Checked before parsing because `from_str_radix` also accepts a sign.
    if !(2..=5).contains(&digits.len()) || !digits.chars().all(|digit| digit.is_digit(radix)) {
        return None;
    }

    char::from_u32(u32::from_str_radix(digits, radix).ok()?)
}

/// Removes the space a collapsed newline leaves beside an explicit break.
///
/// `line one +\nline two` holds both kinds of ending at once: the marker asks
/// for a break, and the newline after it is only where the source wrapped.
/// Filling turns that newline into a space, which would set the next line one
/// space in from the margin — a break followed by an indent nobody asked for.
///
/// Only spaces and tabs are trimmed, and only where they touch a break: the
/// whitespace elsewhere in a line is the author's.
fn tidy_around_breaks(nodes: &mut Vec<InlineNode>) {
    for node in nodes.iter_mut() {
        if let InlineNode::Styled { children, .. } = node {
            tidy_around_breaks(children);
        }
    }

    let breaks: Vec<usize> = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| matches!(node, InlineNode::LineBreak))
        .map(|(index, _)| index)
        .collect();

    for index in breaks {
        if let Some(InlineNode::Text(before)) = index.checked_sub(1).and_then(|i| nodes.get_mut(i))
        {
            while before.ends_with([' ', '\t']) {
                before.pop();
            }
        }
        if let Some(InlineNode::Text(after)) = nodes.get_mut(index + 1) {
            let trimmed = after.trim_start_matches([' ', '\t']).to_owned();
            *after = trimmed;
        }
    }

    nodes.retain(|node| !matches!(node, InlineNode::Text(text) if text.is_empty()));
}

/// Replaces every run of whitespace holding a newline with a single space.
///
/// A newline inside a paragraph is where the author's editor wrapped the
/// source, not a break the reader should see, and the layout engine is given a
/// string in which a newline would be a mandatory break. Collapsing the
/// surrounding horizontal whitespace with it matters: a source line ending in a
/// space would otherwise become two spaces at the join.
fn fill(text: &str) -> String {
    if !text.contains('\n') {
        return text.to_owned();
    }

    let mut out = String::with_capacity(text.len());
    let mut run = String::new();

    for character in text.chars() {
        if is_fillable(character) {
            run.push(character);
            continue;
        }
        out.push_str(&collapsed(&run));
        run.clear();
        out.push(character);
    }
    out.push_str(&collapsed(&run));

    out
}

/// Whether a character is space the layout may replace by a line ending.
///
/// The no-break spaces are the exception: an author uses one to say that the
/// line must not end there.
fn is_fillable(character: char) -> bool {
    character.is_whitespace() && !matches!(character, '\u{a0}' | '\u{2007}' | '\u{202f}')
}

/// One run of whitespace, as it should be written back.
///
/// A run holding a newline becomes a single space; one that does not is left
/// exactly as the author typed it, because the spaces inside a line are theirs.
fn collapsed(run: &str) -> String {
    if run.contains('\n') {
        " ".to_owned()
    } else {
        run.to_owned()
    }
}

/// Pushes `text` with each of its line endings as an explicit break.
///
/// A trailing newline adds no break: it ends the last line rather than starting
/// an empty one, and a break there would set a blank line the author did not
/// write.
fn push_lines(text: &str, nodes: &mut Vec<InlineNode>) {
    let mut lines = text.split('\n').peekable();

    while let Some(line) = lines.next() {
        if !line.is_empty() {
            nodes.push(InlineNode::Text(line.to_owned()));
        }
        if lines.peek().is_some() {
            nodes.push(InlineNode::LineBreak);
        }
    }

    // `split` on a trailing newline yields a final empty piece, which pushed a
    // break above. Take it back off: nothing follows it.
    if text.ends_with('\n') {
        nodes.pop();
    }
}

/// Renders inline content as the plain text a reader would see.
///
/// Registered with the parser for the reads that have no tree: author names
/// and addresses, and a title set with `:doctitle:`. Every method is
/// overridden, and none may fall through to the inherited default: those
/// defaults emit HTML, and `image_uri` may read the file a document names.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlainTextRenderer;

impl InlineRenderer for PlainTextRenderer {
    fn render_special_character(
        &self,
        type_: SpecialCharacter,
        _context: &RenderContext,
        dest: &mut String,
    ) {
        dest.push(match type_ {
            SpecialCharacter::Lt => '<',
            SpecialCharacter::Gt => '>',
            SpecialCharacter::Ampersand => '&',
        });
    }

    fn render_styled(
        &self,
        styled: &Styled<'_>,
        body: &str,
        _context: &RenderContext,
        dest: &mut String,
    ) {
        match styled.variant {
            StyleVariant::DoubleQuote => {
                dest.push('\u{201c}');
                dest.push_str(body);
                dest.push('\u{201d}');
            }
            StyleVariant::SingleQuote => {
                dest.push('\u{2018}');
                dest.push_str(body);
                dest.push('\u{2019}');
            }
            // Every other presentation, including any added upstream, is its
            // text.
            _ => dest.push_str(body),
        }
    }

    /// Mathematical notation is its expression, as the mapper keeps it.
    fn render_stem(&self, stem: &Stem<'_>, _context: &RenderContext, dest: &mut String) {
        dest.push_str(&stem.value);
    }

    fn render_character_replacement(
        &self,
        type_: CharacterReplacementType,
        _context: &RenderContext,
        dest: &mut String,
    ) {
        match type_ {
            CharacterReplacementType::Copyright => dest.push('\u{a9}'),
            CharacterReplacementType::Registered => dest.push('\u{ae}'),
            CharacterReplacementType::Trademark => dest.push('\u{2122}'),
            CharacterReplacementType::EmDashSurroundedBySpaces => {
                dest.push_str("\u{2009}\u{2014}\u{2009}");
            }
            CharacterReplacementType::EmDashWithoutSpace => dest.push_str("\u{2014}\u{200b}"),
            CharacterReplacementType::Ellipsis => dest.push_str("\u{2026}\u{200b}"),
            CharacterReplacementType::SingleRightArrow => dest.push('\u{2192}'),
            CharacterReplacementType::DoubleRightArrow => dest.push('\u{21d2}'),
            CharacterReplacementType::SingleLeftArrow => dest.push('\u{2190}'),
            CharacterReplacementType::DoubleLeftArrow => dest.push('\u{21d0}'),
            CharacterReplacementType::TypographicApostrophe => dest.push('\u{2019}'),
            CharacterReplacementType::CharacterReference(name) => {
                resolve_character_reference(&name, dest);
            }
            // A replacement added upstream after 0.33 writes nothing rather
            // than the HTML the inherited default would.
            _ => {}
        }
    }

    fn render_line_break(&self, _context: &RenderContext, dest: &mut String) {
        dest.push('\n');
    }

    fn render_image(&self, image: &Image<'_>, _context: &RenderContext, dest: &mut String) {
        dest.push_str(image.alt.as_deref().unwrap_or(&image.target));
    }

    fn image_uri(
        &self,
        target_image_path: &str,
        _asset_dir_key: Option<&str>,
        _context: &RenderContext,
    ) -> String {
        // Overridden to keep the inherited implementation away from the disk:
        // it may embed the file's bytes as a data URI.
        target_image_path.to_owned()
    }

    fn render_icon(&self, icon: &Image<'_>, _context: &RenderContext, dest: &mut String) {
        dest.push_str(icon.alt.as_deref().unwrap_or(&icon.target));
    }

    fn icon_uri(&self, name: &str, _attrlist: &Attrlist<'_>, _context: &RenderContext) -> String {
        name.to_owned()
    }

    fn render_link(
        &self,
        link: &Ref<'_>,
        link_text: &str,
        _context: &RenderContext,
        dest: &mut String,
    ) {
        if link_text.is_empty() {
            dest.push_str(&breakable_uri(&link.target));
        } else {
            dest.push_str(link_text);
        }
    }

    /// An anchor marks a place: it has nothing for a reader to see.
    fn render_anchor(
        &self,
        _anchor: &Anchor<'_>,
        _reftext: Option<&str>,
        _context: &RenderContext,
        _dest: &mut String,
    ) {
    }

    fn render_xref(
        &self,
        params: &XrefRenderParams<'_>,
        _context: &RenderContext,
        dest: &mut String,
    ) {
        dest.push_str(params.provided_text.unwrap_or(params.target));
    }

    fn render_callout(&self, callout: &Callout<'_>, _context: &RenderContext, dest: &mut String) {
        dest.push_str(&callout.number);
    }

    fn render_index_term(
        &self,
        _index_term: &IndexTerm<'_>,
        visible_term: Option<&str>,
        _context: &RenderContext,
        dest: &mut String,
    ) {
        dest.push_str(visible_term.unwrap_or_default());
    }

    fn render_ui(&self, ui: &Ui<'_>, _context: &RenderContext, dest: &mut String) {
        match &ui.kind {
            UiKind::Button(text) => dest.push_str(text),
            UiKind::Keyboard(keys) => dest.push_str(&join(keys, "+")),
            UiKind::Menu {
                menu,
                submenus,
                item,
                ..
            } => dest.push_str(&menu_path(menu, submenus, item.as_deref())),
            // A kind added upstream is the text the author typed.
            _ => dest.push_str(ui.span().data()),
        }
    }

    fn render_footnote(
        &self,
        footnote: &Footnote<'_>,
        _context: &RenderContext,
        dest: &mut String,
    ) {
        if let Some(number) = &footnote.number {
            dest.push('[');
            dest.push_str(number);
            dest.push(']');
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use asciidoc_parser::blocks::{Block, FindBlocks, IsBlock, ListItemMarker};
    use asciidoc_parser::parser::{ImageContext, ImageFileHandler, ModificationContext};
    use asciidoc_parser::{Parser, SafeMode};

    /// A parser configured as production configures its inline handling.
    pub(super) fn parser() -> Parser {
        Parser::default().with_inline_renderer(PlainTextRenderer)
    }

    /// The model of a document's first paragraph, under `soft_breaks`.
    ///
    /// This goes through the real parser rather than building parser nodes by
    /// hand, because what is under test is the agreement between the mapper
    /// and the tree the parser actually builds.
    fn mapped_with(source: &str, soft_breaks: SoftBreaks) -> DecodedInline {
        let document = parser().parse(source);

        for block in document.child_blocks() {
            if let Block::Simple(simple) = block {
                return map_inlines(simple.content().inlines(), soft_breaks);
            }
        }
        panic!("the source has no paragraph: {source:?}");
    }

    /// The model of a document's first paragraph, filled as prose.
    fn mapped(source: &str) -> DecodedInline {
        mapped_with(source, SoftBreaks::Fill)
    }

    /// Every run of inline content in a document, mapped, in document order.
    ///
    /// Unlike [`mapped`] this tolerates a source that is not a paragraph at
    /// all — a property test generates headings and description lists whether
    /// or not it means to, and refusing them would test only the inputs that
    /// happened to parse the expected way.
    pub(super) fn mapped_all(source: &str) -> (Vec<InlineNode>, Vec<String>) {
        fn walk(block: &Block<'_>, out: &mut (Vec<InlineNode>, Vec<String>)) {
            let mut take = |nodes: &[ParsedNode<'_>]| {
                let mapped = map_inlines(nodes, SoftBreaks::Fill);
                out.0.extend(mapped.text.nodes().iter().cloned());
                out.1.extend(mapped.unsupported);
            };
            match block {
                Block::Simple(simple) => take(simple.content().inlines()),
                Block::Section(section) => take(section.section_title_inlines()),
                Block::ListItem(item) => {
                    if let ListItemMarker::DefinedTerm { term, .. } = item.list_item_marker() {
                        take(term.inlines());
                    }
                }
                _ => {}
            }
            for child in block.child_blocks() {
                walk(child, out);
            }
        }

        let document = parser().parse(source);
        let mut out = (Vec::new(), Vec::new());
        for block in document.child_blocks() {
            walk(block, &mut out);
        }
        out
    }

    #[test]
    fn a_role_with_typographic_meaning_becomes_the_style_it_names() {
        for (source, expected) in [
            ("[.underline]#x#", InlineStyle::Underline),
            ("[.line-through]#x#", InlineStyle::Strikethrough),
            ("[.big]#x#", InlineStyle::Larger),
            ("[.small]#x#", InlineStyle::Smaller),
        ] {
            let mapped = mapped(source);

            assert_eq!(
                mapped.text.nodes(),
                [InlineNode::styled(expected, vec![InlineNode::text("x")])],
                "for {source}"
            );
            assert!(mapped.unsupported.is_empty(), "for {source}");
        }
    }

    #[test]
    fn a_role_wraps_the_presentation_the_quote_syntax_asked_for() {
        let mapped = mapped("[.underline]*bold*");

        assert_eq!(
            mapped.text.nodes(),
            [InlineNode::styled(
                InlineStyle::Underline,
                vec![InlineNode::styled(
                    InlineStyle::Strong,
                    vec![InlineNode::text("bold")]
                )]
            )],
            "a role and the quote syntax are two independent asks"
        );
    }

    #[test]
    fn a_role_is_read_however_the_author_spells_it() {
        // Each row's roles are the classes asciidoc-parser 0.31.3's own HTML
        // renderer writes for the same source, innermost first.
        // Anything else the list carries is reported after the roles.
        for (source, roles, rest) in [
            ("[x]#y#", &["x"][..], &[][..]),
            ("[x y]#y#", &["x", "y"], &[]),
            ("[x.y]#y#", &["x", "y"], &[]),
            ("[.a.b]#y#", &["a", "b"], &[]),
            ("[x,role=r]#y#", &["x", "r"], &[]),
            ("[role=r]#y#", &["r"], &[]),
            ("[x#i]#y#", &["x"], &[r#"id "i""#]),
            ("[\"q\"]#y#", &["\"q\""], &[]),
            ("['q']#y#", &["'q'"], &[]),
            ("[\"q\",role=r]#y#", &["r"], &[r#"attribute "q""#]),
            ("[x,role=x]#y#", &["x"], &[]),
            ("[#i]#y#", &[], &[r#"id "i""#]),
            ("[%o]#y#", &[], &[r#"option "o""#]),
            ("[ ]#y#", &[], &[]),
        ] {
            let mapped = mapped(source);

            let expected: Vec<String> = roles
                .iter()
                .map(|role| format!("role {role:?}"))
                .chain(rest.iter().map(|&report| report.to_owned()))
                .collect();
            assert_eq!(mapped.unsupported, expected, "for {source}");
            assert_eq!(mapped.text.plain_text(), "y", "for {source}");
        }
    }

    #[test]
    fn a_role_without_its_leading_dot_is_honoured() {
        let mapped = mapped("[underline]#x#");

        assert_eq!(
            mapped.text.nodes(),
            [InlineNode::styled(
                InlineStyle::Underline,
                vec![InlineNode::text("x")]
            )]
        );
        assert!(mapped.unsupported.is_empty());
    }

    #[test]
    fn a_bare_role_list_is_several_roles() {
        let mapped = mapped("[underline big]#x#");

        assert_eq!(
            mapped.text.nodes(),
            [InlineNode::styled(
                InlineStyle::Larger,
                vec![InlineNode::styled(
                    InlineStyle::Underline,
                    vec![InlineNode::text("x")]
                )]
            )]
        );
        assert!(mapped.unsupported.is_empty());
    }

    #[test]
    fn several_roles_on_one_span_all_apply() {
        let mapped = mapped("[.underline.small]#x#");

        assert_eq!(mapped.text.plain_text(), "x");

        let mut styles = Vec::new();
        let mut nodes = mapped.text.nodes().to_vec();
        while let [InlineNode::Styled { style, children }] = nodes.as_slice() {
            styles.push(*style);
            nodes = children.clone();
        }

        assert_eq!(styles, [InlineStyle::Smaller, InlineStyle::Underline]);
    }

    #[test]
    fn a_role_with_no_typographic_meaning_is_named_and_its_text_kept() {
        let mapped = mapped("[.warning]#danger#");

        assert_eq!(
            mapped.text.nodes(),
            [InlineNode::text("danger")],
            "the text is set no differently from the body text around it"
        );
        assert_eq!(mapped.unsupported, [r#"role "warning""#]);
    }

    /// What a span's attribute list reports, and the text it leaves.
    fn reported(source: &str) -> (Vec<String>, String) {
        let mapped = mapped(source);
        (mapped.unsupported, mapped.text.plain_text())
    }

    #[test]
    fn an_id_on_a_span_is_reported_and_kept_out_of_the_text() {
        for source in ["[#here]#x#", "[id=here]#x#", "[#here]*x*", "[#here]`x`"] {
            assert_eq!(
                reported(source),
                (vec![r#"id "here""#.to_owned()], "x".to_owned()),
                "for {source}"
            );
        }
    }

    #[test]
    fn an_id_beside_an_honoured_role_does_not_stop_the_role_applying() {
        let mapped = mapped("[#here.underline]#x#");

        assert_eq!(
            mapped.text.nodes(),
            [InlineNode::styled(
                InlineStyle::Underline,
                vec![InlineNode::text("x")]
            )]
        );
        assert_eq!(mapped.unsupported, [r#"id "here""#]);
    }

    #[test]
    fn every_id_a_span_names_is_reported() {
        for source in ["[#a#b]#x#", "[#a,id=b]#x#"] {
            assert_eq!(
                reported(source),
                (
                    vec![r#"id "a""#.to_owned(), r#"id "b""#.to_owned()],
                    "x".to_owned()
                ),
                "for {source}"
            );
        }
    }

    #[test]
    fn an_option_on_a_span_is_reported_however_it_is_written() {
        for (source, expected) in [
            ("[%o]#x#", &[r#"option "o""#][..]),
            ("[%o%p]#x#", &[r#"option "o""#, r#"option "p""#]),
            ("[x%o]#x#", &[r#"role "x""#, r#"option "o""#]),
            ("[opts=o]#x#", &[r#"option "o""#]),
            ("[options=\"o,p\"]#x#", &[r#"option "o""#, r#"option "p""#]),
        ] {
            assert_eq!(
                reported(source),
                (
                    expected.iter().map(|&report| report.to_owned()).collect(),
                    "x".to_owned()
                ),
                "for {source}"
            );
        }
    }

    #[test]
    fn any_other_attribute_on_a_span_is_reported_as_written() {
        for (source, expected) in [
            ("[x,y]#z#", &[r#"role "x""#, r#"attribute "y""#][..]),
            ("[,y]#z#", &[r#"attribute "y""#]),
            ("[foo=bar]#z#", &[r#"attribute "foo=bar""#]),
            ("[\"q\",role=r]#z#", &[r#"role "r""#, r#"attribute "q""#]),
            // Only the quoted entry is a role; the one after it is not.
            ("[\"q\",y]#z#", &[r#"role "\"q\"""#, r#"attribute "y""#]),
            // Upstream reads the first of each; a second is no less written.
            (
                "[role=r,role=s]#z#",
                &[r#"role "r""#, r#"attribute "role=s""#],
            ),
            (
                "[opts=o,opts=p]#z#",
                &[r#"option "o""#, r#"attribute "opts=p""#],
            ),
        ] {
            assert_eq!(
                reported(source),
                (
                    expected.iter().map(|&report| report.to_owned()).collect(),
                    "z".to_owned()
                ),
                "for {source}"
            );
        }
    }

    #[test]
    fn a_passthrough_with_an_attribute_list_reports_it_and_keeps_its_text() {
        for (source, expected, text) in [
            ("[#here]++*x*++", r#"id "here""#, "*x*"),
            ("[%o]+*x*+", r#"option "o""#, "*x*"),
        ] {
            assert_eq!(
                reported(source),
                (vec![expected.to_owned()], text.to_owned()),
                "for {source}"
            );
        }
    }

    #[test]
    fn a_once_reserved_character_in_an_id_is_reported_with_it() {
        assert_eq!(
            reported("[#\u{fdd0}]`\u{a9}`"),
            (vec![format!("id {:?}", "\u{fdd0}")], "\u{a9}".to_owned())
        );
    }

    #[test]
    fn a_wrapped_paragraph_carries_no_newline_into_the_model() {
        let mapped = mapped("Alpha alpha\nbeta beta\ngamma.\n");

        let text = mapped.text.plain_text();

        assert!(
            !text.contains('\n'),
            "a soft wrap is the editor's, not the author's, got: {text:?}"
        );
        assert_eq!(text, "Alpha alpha beta beta gamma.");
    }

    #[test]
    fn a_wrapped_line_ending_in_a_space_does_not_produce_two() {
        // The join is where a naive collapse goes wrong: the space before the
        // newline and the newline itself are one run of whitespace, not two.
        let mapped = mapped("Alpha alpha \nbeta beta.\n");

        assert!(
            !mapped.text.plain_text().contains("  "),
            "got: {:?}",
            mapped.text.plain_text()
        );
    }

    #[test]
    fn a_wrap_beside_a_character_reference_is_filled_as_one_run() {
        // The parser splits text around every reference, so the newline and
        // the space beside it can arrive in different nodes. Filling has to
        // see them together.
        let mapped = mapped("a &amp; \nb");

        assert_eq!(mapped.text.plain_text(), "a & b");
    }

    #[test]
    fn the_spaces_inside_a_line_are_left_alone() {
        // Only whitespace holding a newline is collapsed. What the author typed
        // within a line is theirs, and a renderer that tidied it would be
        // making an editorial decision it was not asked to make.
        let filled = fill("two  spaces\nand\ttabs");

        assert_eq!(filled, "two  spaces and\ttabs");
    }

    #[test]
    fn a_verse_keeps_its_line_endings_as_breaks() {
        let mapped = mapped_with("first\nsecond\nthird", SoftBreaks::Keep);

        assert_eq!(
            mapped.text.nodes(),
            [
                InlineNode::text("first"),
                InlineNode::LineBreak,
                InlineNode::text("second"),
                InlineNode::LineBreak,
                InlineNode::text("third"),
            ],
            "three lines are separated by two breaks"
        );
    }

    #[test]
    fn a_trailing_newline_does_not_add_an_empty_line() {
        let mut nodes = Vec::new();
        push_lines("first\nsecond\n", &mut nodes);

        assert!(
            !matches!(nodes.last(), Some(InlineNode::LineBreak)),
            "a break at the end would set a blank line, got: {nodes:?}"
        );
    }

    #[test]
    fn trailing_whitespace_is_not_content() {
        let mapped = mapped_with("first\nsecond  \n", SoftBreaks::Keep);

        assert_eq!(
            mapped.text.nodes(),
            [
                InlineNode::text("first"),
                InlineNode::LineBreak,
                InlineNode::text("second"),
            ]
        );
    }

    #[test]
    fn each_style_becomes_its_own_node() {
        for (source, style) in [
            ("a *b* c", InlineStyle::Strong),
            ("a _b_ c", InlineStyle::Emphasis),
            ("a `b` c", InlineStyle::Monospace),
            ("a ^b^ c", InlineStyle::Superscript),
            ("a ~b~ c", InlineStyle::Subscript),
            ("a #b# c", InlineStyle::Highlight),
        ] {
            assert_eq!(
                mapped(source).text.nodes(),
                [
                    InlineNode::text("a "),
                    InlineNode::styled(style, vec![InlineNode::text("b")]),
                    InlineNode::text(" c"),
                ],
                "for {source:?}"
            );
        }
    }

    #[test]
    fn nested_formatting_nests() {
        assert_eq!(
            mapped("_italic *and bold* too_").text.nodes(),
            [InlineNode::styled(
                InlineStyle::Emphasis,
                vec![
                    InlineNode::text("italic "),
                    InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("and bold")]),
                    InlineNode::text(" too"),
                ]
            )]
        );
    }

    #[test]
    fn unconstrained_formatting_within_a_word_is_a_span_too() {
        assert_eq!(
            mapped("char**act**ers").text.nodes(),
            [
                InlineNode::text("char"),
                InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("act")]),
                InlineNode::text("ers"),
            ]
        );
    }

    #[test]
    fn special_characters_reach_the_model_as_characters_not_entities() {
        let text = mapped("a < b > c & d").text.plain_text();

        assert_eq!(text, "a < b > c & d");
        assert!(
            !text.contains("&lt;"),
            "an entity spelling leaked: {text:?}"
        );
    }

    #[test]
    fn arrow_replacements_fire() {
        assert_eq!(
            mapped("a -> b => c <- d <= e").text.plain_text(),
            "a \u{2192} b \u{21d2} c \u{2190} d \u{21d0} e"
        );
    }

    #[test]
    fn typographic_replacements_become_real_characters() {
        assert_eq!(
            mapped("(C) (R) (TM)").text.plain_text(),
            "\u{a9} \u{ae} \u{2122}"
        );
        // The replacement consumes the spaces around the dash and puts thin
        // spaces in their place, which is what the typography calls for.
        assert_eq!(
            mapped("a -- b").text.plain_text(),
            "a\u{2009}\u{2014}\u{2009}b"
        );
        assert_eq!(
            mapped("wait... more").text.plain_text(),
            "wait\u{2026}\u{200b} more"
        );
        assert_eq!(mapped("x--y").text.plain_text(), "x\u{2014}\u{200b}y");
        assert_eq!(mapped("it's").text.plain_text(), "it\u{2019}s");
    }

    #[test]
    fn a_replaced_dash_or_ellipsis_keeps_the_break_the_reference_ends_a_line_at() {
        for (source, text) in [
            ("x--y", "x\u{2014}\u{200b}y"),
            ("wait...more", "wait\u{2026}\u{200b}more"),
        ] {
            assert_eq!(mapped(source).text.plain_text(), text, "{source:?}");
        }
    }

    #[test]
    fn a_dash_or_ellipsis_typed_as_itself_gains_no_break() {
        for source in ["x\u{2014}y", "wait\u{2026}more"] {
            assert_eq!(mapped(source).text.plain_text(), source);
        }
    }

    #[test]
    fn a_link_without_a_text_may_end_a_line_where_the_reference_ends_one() {
        assert_eq!(
            mapped("See https://example.com/a/b?q=1&r=2#top now.")
                .text
                .plain_text(),
            "See https://example.com/\u{200b}a/\u{200b}b?\u{200b}q=1&\u{200b}r=2#\u{200b}top now."
        );
    }

    #[test]
    fn a_link_address_keeps_no_break_before_its_last_character_or_in_its_scheme() {
        assert_eq!(
            breakable_uri("https://a.org/b/c"),
            "https://a.org/\u{200b}b/c"
        );
        assert_eq!(breakable_uri("a/bc"), "a/\u{200b}bc");
        assert_eq!(breakable_uri("https://a.org/"), "https://a.org/");
    }

    #[test]
    fn a_link_with_a_text_of_its_own_gains_no_break() {
        assert_eq!(
            mapped("See https://example.com/a/b[a/b/c] now.")
                .text
                .plain_text(),
            "See a/b/c now."
        );
    }

    #[test]
    fn a_zero_width_space_the_author_typed_is_kept() {
        assert_eq!(mapped("a\u{200b}b").text.plain_text(), "a\u{200b}b");
    }

    #[test]
    fn curved_quotation_marks_are_characters_not_a_style() {
        assert_eq!(
            mapped("\"`quoted`\"").text.nodes(),
            [InlineNode::text("\u{201c}quoted\u{201d}")]
        );
        assert_eq!(
            mapped("'`quoted`'").text.nodes(),
            [InlineNode::text("\u{2018}quoted\u{2019}")]
        );
    }

    #[test]
    fn a_hard_line_break_becomes_a_break_node() {
        assert_eq!(
            mapped("line one +\nline two").text.nodes(),
            [
                InlineNode::text("line one"),
                InlineNode::LineBreak,
                InlineNode::text("line two"),
            ],
            "the newline after the break is only where the source wrapped"
        );
    }

    #[test]
    fn an_escaped_delimiter_produces_no_span() {
        assert_eq!(
            mapped(r"a \*b* c").text.nodes(),
            [InlineNode::text("a *b* c")],
            "escaping is the author declining the formatting, not a construct to represent"
        );
    }

    #[test]
    fn numeric_character_references_resolve() {
        let mut out = String::new();
        resolve_character_reference("#8212", &mut out);
        resolve_character_reference("#x2014", &mut out);
        assert_eq!(out, "\u{2014}\u{2014}");
    }

    #[test]
    fn an_unknown_named_reference_is_left_as_written() {
        let mut out = String::new();
        resolve_character_reference("hellip", &mut out);
        assert_eq!(
            out, "&hellip;",
            "resolving every named entity would mean embedding the whole table; dropping it \
             would lose text"
        );
        assert_eq!(mapped("a &hellip; b").text.plain_text(), "a &hellip; b");
    }

    #[test]
    fn a_numeric_reference_to_a_once_reserved_character_is_that_character() {
        // These were left unresolved while structure travelled as characters,
        // because resolving one would have put a marker back. The tree has no
        // markers, so the reference means what it says.
        let mut out = String::new();
        resolve_character_reference("#xFDD0", &mut out);
        resolve_character_reference("#xE000", &mut out);
        assert_eq!(out, "\u{fdd0}\u{e000}");

        assert_eq!(
            mapped("a &#xFDD0; b").text.nodes(),
            [InlineNode::text("a \u{fdd0} b")],
            "the character is text, and opens nothing"
        );
    }

    /// Every construct that is reported rather than honoured, with a source
    /// that produces it and the text a reader should still see.
    fn unsupported_constructs() -> Vec<(&'static str, &'static str, &'static str)> {
        vec![
            ("link", "See https://example.com[the site].", "the site"),
            ("link", "See link:page.html[the page].", "the page"),
            ("inline image", "An image:x.png[picture] here.", "picture"),
            ("icon", ":icons: font\n\nAn icon:heart[] here.", "heart"),
            ("footnote", "Text.footnote:[a note]", "[1]"),
            (
                "cross-reference",
                "See <<some-id,the section>>.",
                "the section",
            ),
            ("button", ":experimental:\n\nPress btn:[OK].", "OK"),
            (
                "keyboard shortcut",
                ":experimental:\n\nPress kbd:[Ctrl+C].",
                "Ctrl+C",
            ),
            (
                "menu selection",
                ":experimental:\n\nPick menu:File[Save].",
                "File \u{25b8} Save",
            ),
            ("index term", "Text ((a term)) here.", "a term"),
            (
                "passthrough with substitutions",
                "Text pass:q[*bold* <b>tag</b>] here.",
                "*bold* <b>tag</b>",
            ),
        ]
    }

    #[test]
    fn no_html_reaches_the_model() {
        for (_, source, text) in unsupported_constructs() {
            let plain = mapped(source).text.plain_text();
            // The passthrough's own text has angle brackets, typed by the
            // author; everything else must have none.
            let leaked = plain.replace(text, "");

            assert!(
                !leaked.contains('<'),
                "markup reached the model for {source:?}: {plain:?}"
            );
        }
    }

    #[test]
    fn the_plain_text_renderer_writes_no_markup() {
        // Its output is what an author's name and address, and a title set
        // with `:doctitle:`, are read from. An attribution line is the easiest
        // way to pass every construct through it, because the parser still
        // renders one. An un-overridden method would inherit the HTML
        // default; it shows up here as a tag.
        // Angle brackets the author typed are content and may stay; any more
        // than that is a tag the renderer wrote.
        for (_, source, _) in unsupported_constructs() {
            // The attribution line splits at its first comma, into attribution
            // and citation title, so a source with one would test the split.
            if source.contains(',') {
                continue;
            }
            let (attribution, _) = credits(&format!("\"Body.\"\n-- {source}"));
            let attribution = attribution.unwrap_or_default();

            assert!(
                attribution.matches('<').count() <= source.matches('<').count()
                    && !attribution.contains("&lt;"),
                "markup in an attribution from {source:?}: {attribution:?}"
            );
        }
    }

    /// The attribution and citation title of a document's first quote.
    fn credits(source: &str) -> (Option<String>, Option<String>) {
        let document = parser().parse(source);
        for block in document.child_blocks() {
            if let Block::Quote(quote) = block {
                return (
                    quote.attribution().map(str::to_owned),
                    quote.citetitle().map(str::to_owned),
                );
            }
        }
        panic!("the source has no quote: {source:?}");
    }

    /// The attribution and citation title of a document's first quote, read
    /// from their trees.
    fn credit_trees(source: &str) -> (Option<DecodedInline>, Option<DecodedInline>) {
        let document = parser().parse(source);
        for block in document.child_blocks() {
            if let Block::Quote(quote) = block {
                return (
                    quote.attribution_inlines().map(map_attribution),
                    quote.citetitle_inlines().map(map_attribution),
                );
            }
        }
        panic!("the source has no quote: {source:?}");
    }

    #[test]
    fn every_spelling_of_an_attribution_keeps_what_it_means() {
        // The attribution line and a single-quoted attribute value are
        // substituted, so their formatting is structure; an unquoted value is
        // not, so its asterisks are text. None of them may hold markup.
        let formatted = vec![
            InlineNode::styled(
                InlineStyle::Strong,
                vec![InlineNode::Text("Abraham".to_owned())],
            ),
            InlineNode::Text(" Lincoln".to_owned()),
        ];
        let literal = vec![InlineNode::Text("*Abraham* Lincoln".to_owned())];
        for (source, attribution) in [
            (
                "\"Body.\"\n-- *Abraham* Lincoln, Tom & Jerry <c>",
                &formatted,
            ),
            (
                "[quote, '*Abraham* Lincoln', 'Tom & Jerry <c>']\n____\nBody.\n____",
                &formatted,
            ),
            (
                "[quote, *Abraham* Lincoln, Tom & Jerry <c>]\n____\nBody.\n____",
                &literal,
            ),
        ] {
            let (read, citation) = credit_trees(source);
            let read = read.expect("an attribution");
            let citation = citation.expect("a citation title");

            assert_eq!(read.text.nodes(), attribution.as_slice(), "for {source:?}");
            assert!(read.unsupported.is_empty(), "for {source:?}");
            assert_eq!(
                citation.text.nodes(),
                [InlineNode::Text("Tom & Jerry <c>".to_owned())],
                "for {source:?}"
            );
        }
    }

    #[test]
    fn a_citation_title_keeps_its_emphasis() {
        let (_, citation) = credit_trees("\"Body.\"\n-- Abraham Lincoln, _Gettysburg Address_");

        assert_eq!(
            citation.expect("a citation title").text.nodes(),
            [InlineNode::styled(
                InlineStyle::Emphasis,
                vec![InlineNode::Text("Gettysburg Address".to_owned())],
            )]
        );
    }

    #[test]
    fn an_attribution_reads_each_construct_as_body_text_does() {
        // Every construct the plain-text renderer is tested on below, read
        // from the attribution's tree: the text and the report are a
        // paragraph's.
        for (construct, line, _) in plain_text_constructs() {
            let (attribution, citation) = credit_trees(&format!(
                ":experimental:\n:icons: font\n\n\"Body.\"\n-- {line}"
            ));
            let body = mapped(&format!(":experimental:\n:icons: font\n\n{line}"));

            assert_eq!(attribution, Some(body), "for a {construct}");
            assert!(citation.is_none(), "for a {construct}");
        }
    }

    /// Constructs a reader sees something of, each in a line with no comma
    /// (an attribution line splits at its first), and what the plain-text
    /// renderer writes for it.
    fn plain_text_constructs() -> [(&'static str, &'static str, &'static str); 16] {
        [
            ("replacement", "Ann (C) Bob", "Ann \u{a9} Bob"),
            ("line break", "Ann +", "Ann\n"),
            ("image", "image:x.png[Portrait]", "Portrait"),
            ("image without a text", "image:face.png[]", "face"),
            ("icon", "icon:heart[]", "heart"),
            ("link", "https://example.com[Ann]", "Ann"),
            ("bare link", "https://example.com", "https://example.com"),
            ("anchor", "[[ann]]Ann", "Ann"),
            ("anchor with a text", "anchor:ann[Ann Smith]Bob", "Bob"),
            (
                "cross-reference",
                "xref:bio[Ann's life]",
                "Ann\u{2019}s life",
            ),
            ("index term", "((Ann))", "Ann"),
            ("hidden index term", "Ann(((Bob)))", "Ann"),
            ("button", "btn:[OK]", "OK"),
            ("keyboard shortcut", "kbd:[Ctrl+C]", "Ctrl+C"),
            ("menu selection", "menu:File[Save]", "File \u{25b8} Save"),
            ("footnote", "Ann.footnote:[a note]", "Ann.[1]"),
        ]
    }

    #[test]
    fn the_plain_text_renderer_shows_what_a_reader_would_see_of_each_construct() {
        for (construct, line, seen) in plain_text_constructs() {
            // The line splits at its first comma, so no source here has one.
            let (attribution, citation) = credits(&format!(
                ":experimental:\n:icons: font\n\n\"Body.\"\n-- {line}"
            ));

            assert_eq!(attribution.as_deref(), Some(seen), "for a {construct}");
            assert_eq!(citation, None, "for a {construct}");
        }
    }

    #[test]
    fn a_callout_is_rendered_as_its_number() {
        let document = parser().parse("----\nlet x = 1; <1>\n----");
        let rendered: Vec<&str> = document
            .child_blocks()
            .filter_map(IsBlock::rendered_content)
            .collect();

        assert_eq!(rendered, ["let x = 1; 1"]);
    }

    #[test]
    fn every_unsupported_construct_names_itself() {
        for (construct, source, _) in unsupported_constructs() {
            let mapped = mapped(source);

            assert!(
                mapped.unsupported.iter().any(|name| name == construct),
                "expected {source:?} to report {construct:?}, got: {:?}",
                mapped.unsupported
            );
        }
    }

    #[test]
    fn an_unsupported_construct_keeps_the_text_it_carried() {
        for (construct, source, text) in unsupported_constructs() {
            let plain = mapped(source).text.plain_text();

            assert!(
                plain.contains(text),
                "{construct} must keep {text:?} for the reader, got: {plain:?}"
            );
        }
    }

    #[test]
    fn an_anchor_shows_nothing_and_is_reported_by_its_id() {
        // An anchor marks a place. Its id leaves the page, so the report has
        // to carry it; its reference text is for cross-references to show.
        for (source, seen) in [
            ("[[ann]]Ann", "Ann"),
            ("anchor:ann[]Ann", "Ann"),
            ("[[ann,Ann Smith]]Bob", "Bob"),
            ("anchor:ann[Ann *Smith*]Bob", "Bob"),
            ("[[ann]]", ""),
        ] {
            let mapped = mapped(source);

            assert_eq!(mapped.text.plain_text(), seen, "for {source:?}");
            assert_eq!(mapped.unsupported, ["anchor \"ann\""], "for {source:?}");
        }
    }

    #[test]
    fn an_invisible_index_term_is_reported_though_it_shows_nothing() {
        let mapped = mapped("Text (((hidden))) here.");

        assert_eq!(mapped.unsupported, ["index term"]);
        assert_eq!(mapped.text.plain_text(), "Text  here.");
    }

    #[test]
    fn mathematical_notation_keeps_its_text_unreported() {
        let mapped = mapped("Inline stem:[sqrt(4)] here.");

        assert_eq!(mapped.text.plain_text(), "Inline sqrt(4) here.");
        assert!(mapped.unsupported.is_empty());
    }

    /// An image handler that counts what it is asked for and returns nothing.
    #[derive(Debug, Clone, Default)]
    struct CountingImages(Arc<AtomicUsize>);

    impl ImageFileHandler for CountingImages {
        fn resolve_image(&self, _context: &ImageContext<'_>) -> Option<Vec<u8>> {
            self.0.fetch_add(1, Ordering::SeqCst);
            None
        }
    }

    #[test]
    fn an_image_target_is_never_resolved_against_the_disk() {
        // The inherited `image_uri` reads the file to embed it as a data URI.
        // Whether a document may read a file is the sandbox's decision. The
        // parse is set up to read if anything asked — every permission given —
        // so a read that happened would be counted.
        let reads = CountingImages::default();
        let source = "image:../../etc/passwd[Alt] icon:../../etc/passwd[]\n\n\
                      [quote]\n____\nBody.\n____\n\n\"Body.\"\n-- image:../../etc/passwd[Alt]";
        let document = Parser::default()
            .with_inline_renderer(PlainTextRenderer)
            .with_safe_mode(SafeMode::Unsafe)
            .with_intrinsic_attribute_bool("data-uri", true, ModificationContext::Anywhere)
            .with_image_file_handler(reads.clone())
            .parse(source);

        let mapped = mapped_all(source);
        drop(document);

        assert_eq!(reads.0.load(Ordering::SeqCst), 0, "a file was asked for");
        assert!(mapped.1.iter().any(|name| name == "inline image"));
    }

    /// Writes the address the plain-text renderer gives each image and icon.
    ///
    /// Nothing asks the plain-text renderer for an address today, because it
    /// writes an image's text and not its source. The parser's own renderer
    /// does ask, so an upstream change could start to. This asks in its place.
    #[derive(Debug)]
    struct Addresses;

    impl InlineRenderer for Addresses {
        fn render_image(&self, image: &Image<'_>, context: &RenderContext, dest: &mut String) {
            dest.push_str(&PlainTextRenderer.image_uri(&image.target, None, context));
        }

        fn render_icon(&self, icon: &Image<'_>, context: &RenderContext, dest: &mut String) {
            dest.push_str(&PlainTextRenderer.icon_uri(&icon.target, &icon.attrs, context));
        }
    }

    #[test]
    fn an_image_address_is_the_target_as_written_and_reads_nothing() {
        // Everything is set up for the inherited implementations to read the
        // file or rewrite the address: they would embed it as a data URI, or
        // resolve it against the two directories.
        let reads = CountingImages::default();
        let document = Parser::default()
            .with_inline_renderer(Addresses)
            .with_safe_mode(SafeMode::Unsafe)
            .with_intrinsic_attribute_bool("data-uri", true, ModificationContext::Anywhere)
            .with_image_file_handler(reads.clone())
            .parse(
                ":imagesdir: pictures\n:iconsdir: glyphs\n\n\
                 An image:face.png[Alt] and icon:heart[] here.",
            );
        let rendered: Vec<&str> = document
            .child_blocks()
            .filter_map(IsBlock::rendered_content)
            .collect();

        assert_eq!(rendered, ["An face.png and heart here."]);
        assert_eq!(reads.0.load(Ordering::SeqCst), 0, "a file was asked for");
    }

    #[test]
    fn a_style_becomes_a_styled_node() {
        assert_eq!(
            mapped("a *b* c").text.nodes(),
            [
                InlineNode::Text("a ".to_owned()),
                InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("b")]),
                InlineNode::Text(" c".to_owned()),
            ]
        );
    }

    #[test]
    fn nesting_survives_the_mapping() {
        assert_eq!(
            mapped("*bold _and italic_*").text.nodes(),
            [InlineNode::styled(
                InlineStyle::Strong,
                vec![
                    InlineNode::text("bold "),
                    InlineNode::styled(InlineStyle::Emphasis, vec![InlineNode::text("and italic")]),
                ]
            )]
        );
    }

    #[test]
    fn a_character_reference_resolves_as_asciidoc_says_it_should() {
        // `&lt;` in source is a character reference, not literal text, and
        // Asciidoctor renders it as `<`. The reader sees the character.
        assert_eq!(mapped("a &lt; b").text.plain_text(), "a < b");
    }

    #[test]
    fn each_reference_xml_defines_names_its_character() {
        assert_eq!(
            mapped("&amp; &lt; &gt; &quot; &apos;").text.plain_text(),
            "& < > \" '"
        );
    }

    #[test]
    fn an_escaped_ampersand_does_not_resolve_twice() {
        // The author escaped the ampersand, so the reader must see the text
        // `&lt;`. The same goes for a reference that resolves to an ampersand:
        // `&#38;lt;` is the four characters `&lt;`, not `<`.
        assert_eq!(mapped(r"a \&lt; b").text.plain_text(), "a &lt; b");
        assert_eq!(mapped("a &#38;lt; b").text.plain_text(), "a &lt; b");
    }

    #[test]
    fn an_unsupported_construct_is_named_and_its_text_kept() {
        let mapped = mapped("See https://example.com[the site].");

        assert_eq!(mapped.unsupported, ["link"]);
        assert_eq!(mapped.text.plain_text(), "See the site.");
    }

    #[test]
    fn an_unsupported_construct_contributes_no_presentation() {
        let text = mapped("See https://example.com[the site].").text;

        assert!(
            text.nodes()
                .iter()
                .all(|node| matches!(node, InlineNode::Text(_))),
            "a construct that is not honoured must not leave a styled node behind: {:?}",
            text.nodes()
        );
    }

    #[test]
    fn formatting_inside_an_unsupported_construct_is_kept() {
        let text = mapped("See https://example.com[the *best* site].").text;

        assert!(
            text.nodes().contains(&InlineNode::styled(
                InlineStyle::Strong,
                vec![InlineNode::text("best")]
            )),
            "the link is not honoured, but the author's bold inside it is: {:?}",
            text.nodes()
        );
    }

    #[test]
    fn passthrough_content_cannot_make_a_span() {
        let mapped = mapped("pass:[a *b* c] and +++*d*+++");

        assert!(
            mapped
                .text
                .nodes()
                .iter()
                .all(|node| matches!(node, InlineNode::Text(_))),
            "passthrough content must not become structure: {:?}",
            mapped.text.nodes()
        );
        assert!(mapped.text.plain_text().contains("*b*"));
        assert!(mapped.text.plain_text().contains("*d*"));
        assert!(
            mapped.unsupported.is_empty(),
            "a plain passthrough is honoured"
        );
    }

    #[test]
    fn a_passthrough_naming_its_substitutions_keeps_the_authors_text() {
        let mapped = mapped("A pass:q[*bold* <b>tag</b>] here.");

        assert_eq!(mapped.text.plain_text(), "A *bold* <b>tag</b> here.");
        assert!(
            mapped
                .text
                .nodes()
                .iter()
                .all(|node| matches!(node, InlineNode::Text(_))),
            "no span from the quotes substitution: {:?}",
            mapped.text.nodes()
        );
        assert_eq!(mapped.unsupported, ["passthrough with substitutions"]);
    }

    #[test]
    fn a_passthrough_naming_macros_does_not_run_them() {
        let mapped = mapped("A pass:q,m[image:/etc/passwd[]] here.");

        assert_eq!(mapped.text.plain_text(), "A image:/etc/passwd[] here.");
        assert_eq!(mapped.unsupported, ["passthrough with substitutions"]);
    }

    #[test]
    fn a_once_reserved_close_marker_in_source_is_text() {
        // U+FDD8 closed a span when structure travelled as characters. It must
        // now be nothing more than a character the author typed.
        let mapped = mapped("a\u{fdd8}b\u{fdd8}c");

        assert_eq!(
            mapped.text.nodes(),
            [InlineNode::text("a\u{fdd8}b\u{fdd8}c")]
        );
    }

    #[test]
    fn a_once_reserved_open_marker_in_source_opens_nothing() {
        let mapped = mapped("a\u{fdd0}b");

        assert_eq!(
            mapped.text.nodes(),
            [InlineNode::text("a\u{fdd0}b")],
            "U+FDD0 opened a strong span once; the reader must see it as text"
        );
    }

    /// What a reader sees of text that reached the adapter as a string.
    fn read(text: &str) -> String {
        map_plain_text(text).text.plain_text()
    }

    #[test]
    fn a_reference_in_plain_text_is_the_character_it_names() {
        for (text, seen) in [
            ("a &#167; b", "a \u{a7} b"),
            ("a &#xA7; b", "a \u{a7} b"),
            ("a &#xa7; b", "a \u{a7} b"),
            ("&amp; &lt; &gt; &quot; &apos;", "& < > \" '"),
            // Both ends of each length the parser accepts.
            ("&#33;", "!"),
            ("&#99999;", "\u{1869f}"),
            ("&#x21;", "!"),
            ("&#x1F600;", "\u{1f600}"),
            // A line ending is filled, as it is when the source wraps.
            ("a&#10;b", "a b"),
        ] {
            assert_eq!(read(text), seen, "for {text:?}");
        }
    }

    #[test]
    fn what_only_resembles_a_reference_is_left_as_written() {
        for text in [
            "&hellip;",
            "&AMP;",
            "&#9;",
            "&#100000;",
            "&#1114112;",
            "&#x9;",
            "&#x01F600;",
            "&#XA7;",
            "&#A7;",
            "&#+167;",
            "&#x+A7;",
            // Well formed, and names no character: a surrogate.
            "&#xD800;",
            "&#;",
            "&#x;",
            "&;",
            "&#167",
            "&",
            "a & b; c",
            "Tom & Jerry",
            "",
        ] {
            assert_eq!(read(text), text);
        }
    }

    #[test]
    fn a_reference_in_plain_text_is_resolved_once() {
        for (text, seen) in [
            ("&amp;#167;", "&#167;"),
            ("&#38;#167;", "&#167;"),
            ("&#38;lt;", "&lt;"),
            ("&amp;amp;", "&amp;"),
            ("&&#167;;", "&\u{a7};"),
        ] {
            assert_eq!(read(text), seen, "for {text:?}");
        }
    }

    #[test]
    fn a_resolved_character_is_text_and_nothing_else() {
        let decoded = map_plain_text("&#60;b&#62; &#42;x&#42; &#xFDD0;");

        assert_eq!(decoded.text.nodes(), [InlineNode::text("<b> *x* \u{fdd0}")]);
        assert!(decoded.unsupported.is_empty());
    }

    /// The text of a paragraph in a document whose header is `entries`.
    fn with_entries(entries: &str, paragraph: &str) -> DecodedInline {
        mapped(&format!("{entries}\n\n{paragraph}"))
    }

    #[test]
    fn a_predefined_attribute_gives_the_character_it_stands_for() {
        for (name, seen) in [
            ("blank", ""),
            ("empty", ""),
            ("sp", " "),
            ("nbsp", "\u{a0}"),
            ("zwsp", "\u{200b}"),
            ("wj", "\u{2060}"),
            ("apos", "'"),
            ("quot", "\""),
            ("lsquo", "\u{2018}"),
            ("rsquo", "\u{2019}"),
            ("ldquo", "\u{201c}"),
            ("rdquo", "\u{201d}"),
            ("deg", "\u{b0}"),
            ("plus", "+"),
            ("brvbar", "\u{a6}"),
            ("vbar", "|"),
            ("amp", "&"),
            ("lt", "<"),
            ("gt", ">"),
            ("startsb", "["),
            ("endsb", "]"),
            ("caret", "^"),
            ("asterisk", "*"),
            ("tilde", "~"),
            ("backslash", "\\"),
            ("backtick", "`"),
            ("two-colons", "::"),
            ("two-semicolons", ";;"),
            ("cpp", "C++"),
            ("cxx", "C++"),
            ("pp", "++"),
        ] {
            let mapped = mapped(&format!("A{{{name}}}B"));

            assert_eq!(
                mapped.text.plain_text(),
                format!("A{seen}B"),
                "for {{{name}}}"
            );
            assert!(mapped.unsupported.is_empty(), "for {{{name}}}");
        }
    }

    #[test]
    fn a_reference_in_an_attribute_value_is_resolved_as_a_typed_one_is() {
        for (value, seen) in [
            ("&#167;", "\u{a7}"),
            ("&#xA7;", "\u{a7}"),
            ("A &amp; B", "A & B"),
            ("A & B", "A & B"),
            ("&#167;&#167; x &#167;", "\u{a7}\u{a7} x \u{a7}"),
            // Once only.
            ("&amp;#167;", "&#167;"),
            ("&#38;lt;", "&lt;"),
            // A backslash a reference named is a character, not an escape.
            ("&#92;&#167;", "\\\u{a7}"),
            // These name nothing this adapter resolves.
            ("&hellip;", "&hellip;"),
            ("&#xD800;", "&#xD800;"),
        ] {
            let entry = format!(":x: {value}");

            assert_eq!(
                with_entries(&entry, "A {x} B").text.plain_text(),
                format!("A {seen} B"),
                "for {value:?}"
            );
        }
    }

    #[test]
    fn an_ampersand_from_an_attribute_begins_a_reference_the_author_finishes() {
        assert_eq!(mapped("A {amp}#167; B").text.plain_text(), "A \u{a7} B");
        assert_eq!(mapped("A {amp} #167; B").text.plain_text(), "A & #167; B");
        // Across the end of a span the two are not one reference.
        assert_eq!(mapped("A *{amp}*#167; B").text.plain_text(), "A &#167; B");
    }

    #[test]
    fn a_backslash_in_an_attribute_value_keeps_its_reference_literal() {
        let entries = ":esc: \\&#167;\n:co: &#167;";

        assert_eq!(
            with_entries(entries, "A {esc} B").text.plain_text(),
            "A &#167; B"
        );
        assert_eq!(
            with_entries(entries, "A {backslash}{co} B")
                .text
                .plain_text(),
            "A &#167; B"
        );
        // A predefined value cannot be escaped, so the backslash is text.
        assert_eq!(
            with_entries(entries, "A {backslash}{deg} B")
                .text
                .plain_text(),
            "A \\\u{b0} B"
        );
    }

    #[test]
    fn a_reference_from_an_attribute_is_resolved_inside_formatting() {
        let mapped = with_entries(":co: &#167;", "*a{co}b* `{cpp}` \"`{co}`\"");

        assert_eq!(
            mapped.text.nodes(),
            [
                InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("a\u{a7}b")]),
                InlineNode::text(" "),
                InlineNode::styled(InlineStyle::Monospace, vec![InlineNode::text("C++")]),
                InlineNode::text(" \u{201c}\u{a7}\u{201d}"),
            ]
        );
        assert_eq!(
            with_entries(":co: &#167;", "https://e.com[the {co}]")
                .text
                .plain_text(),
            "the \u{a7}"
        );
    }

    #[test]
    fn a_character_from_an_attribute_value_is_text_and_nothing_else() {
        let mapped = with_entries(":x: &#42;b&#42; &#60;i&#62;", "{x}");

        assert_eq!(mapped.text.nodes(), [InlineNode::text("*b* <i>")]);
        assert!(mapped.unsupported.is_empty());
    }

    #[test]
    fn the_text_a_construct_carries_has_its_references_resolved() {
        for (source, seen) in [
            ("image:x.png[A & B]", "A & B"),
            ("image:x.png[A &#167; {nbsp}C]", "A \u{a7} \u{a0}C"),
            (r"image:x.png[A \&#167;]", "A &#167;"),
            ("icon:x[alt=A & B]", "A & B"),
            ("btn:[A & B &#167;]", "A & B \u{a7}"),
            ("kbd:[&#167;+A]", "\u{a7}+A"),
            ("menu:A &#167;[B & C]", "A \u{a7} \u{25b8} B & C"),
            ("<<a&#167;>>", "a\u{a7}"),
            // A bare link may end a line after `?` and `&`, as in the
            // reference.
            (
                "https://e.com?a=1&b={nbsp}2",
                "https://e.com?\u{200b}a=1&\u{200b}b=\u{a0}2",
            ),
        ] {
            let mapped = with_entries(":experimental:\n:icons: font", source);

            assert_eq!(mapped.text.plain_text(), seen, "for {source:?}");
            assert_eq!(mapped.unsupported.len(), 1, "for {source:?}");
        }
    }

    #[test]
    fn the_text_a_construct_carries_is_left_alone_without_replacements() {
        let document = parser().parse("[subs=\"attributes,macros\"]\nimage:x.png[&#167;]");
        let Some(Block::Simple(simple)) = document.child_blocks().next() else {
            panic!("expected a paragraph");
        };
        let nodes = simple.content().inlines();

        for (replacements, seen) in [
            (Replacements::Omitted, "&#167;"),
            (Replacements::Applied, "\u{a7}"),
        ] {
            assert_eq!(
                map_inlines_under(nodes, SoftBreaks::Fill, replacements)
                    .text
                    .plain_text(),
                seen
            );
        }
    }

    #[test]
    fn a_passthrough_with_substitutions_and_notation_keep_their_references() {
        for (source, seen) in [
            ("pass:q[A &#167;]", "A &#167;"),
            ("stem:[a & b &#167;]", "a & b &#167;"),
        ] {
            assert_eq!(mapped(source).text.plain_text(), seen, "for {source:?}");
        }
    }

    #[test]
    fn a_no_break_space_is_not_filled_away() {
        for space in ['\u{a0}', '\u{2007}', '\u{202f}'] {
            let reference = format!("&#{};", u32::from(space));

            // Beside a line the source wrapped, and where the text ends.
            assert_eq!(
                mapped(&format!("a{reference}\nb")).text.plain_text(),
                format!("a{space} b")
            );
            assert_eq!(
                mapped(&format!("a\n{reference}b")).text.plain_text(),
                format!("a {space}b")
            );
            assert_eq!(
                mapped(&format!("a{reference}")).text.plain_text(),
                format!("a{space}")
            );
            assert_eq!(
                mapped_with(&format!("a\nb{reference}"), SoftBreaks::Keep)
                    .text
                    .nodes(),
                [
                    InlineNode::text("a"),
                    InlineNode::LineBreak,
                    InlineNode::text(format!("b{space}"))
                ]
            );
        }
        assert_eq!(mapped("{nbsp}").text.plain_text(), "\u{a0}");
        // Any other space still goes with the line ending.
        assert_eq!(mapped("a &#8195;\nb").text.plain_text(), "a b");
    }

    #[test]
    fn a_reference_the_author_kept_literal_is_not_resolved() {
        for (paragraph, seen) in [
            ("A +{co}+ B", "A {co} B"),
            ("A +++{co}+++ B", "A {co} B"),
            ("A +++&#167;+++ B", "A &#167; B"),
            (r"A \{co} B", "A {co} B"),
            (r"A \&#167; B", "A &#167; B"),
        ] {
            assert_eq!(
                with_entries(":co: &#167;", paragraph).text.plain_text(),
                seen,
                "for {paragraph:?}"
            );
        }
    }

    /// The lines on which an index term or an anchor stood in a document's
    /// first verbatim block, as the kept count gives them and as reading back
    /// over the whole text gives them.
    pub(super) fn held_lines_both_ways(source: &str) -> (Vec<usize>, Vec<usize>) {
        let document = parser().parse(source);
        let Some(Block::RawDelimited(raw)) = document.child_blocks().next() else {
            panic!("the source has no verbatim block first: {source:?}");
        };
        let mut builder = Builder::new(SoftBreaks::Preserve, Replacements::Applied);
        builder.held_lines = Some(Vec::new());
        builder.recounted_lines = Some(Vec::new());
        builder.nodes(raw.content().inlines());
        (
            builder.held_lines.unwrap_or_default(),
            builder.recounted_lines.unwrap_or_default(),
        )
    }

    #[test]
    fn pending_text_keeps_its_count_of_line_endings_through_every_change() {
        let mut pending = Pending::default();
        let agrees = |pending: &Pending| {
            assert_eq!(
                pending.line_endings,
                line_endings(&pending.text),
                "{:?}",
                pending.text
            );
        };
        pending.push('a');
        pending.push('\n');
        pending.push_str("b\n\nc\n");
        agrees(&pending);
        assert_eq!(pending.line_endings, 4);
        pending.pop();
        agrees(&pending);
        pending.pop();
        agrees(&pending);
        assert_eq!(pending.line_endings, 3);
        pending.push_str("d \n\t\n ");
        pending.trim_end(is_fillable);
        agrees(&pending);
        assert_eq!(pending.text, "a\nb\n\nd");
        assert_eq!(pending.take(), "a\nb\n\nd");
        agrees(&pending);
        assert_eq!(pending.line_endings, 0);
    }

    #[test]
    fn the_line_an_index_term_or_anchor_stands_on_is_counted_through_every_construct() {
        let listing = |body: &str| format!("[subs=normal]\n----\n{body}\n----\n");
        for (body, lines) in [
            ("[[a]]\n(((t)))\nx [[b]]", vec![0, 1, 2]),
            ("*x\n[[a]]*\n_y_ (((t)))", vec![1, 2]),
            ("x&#10;[[a]]&#x0a;(((t)))", vec![1, 2]),
            ("\"`x\ny`\" [[a]]\npass:[p\nq] (((t)))", vec![1, 3]),
            ("+++p\nq+++ [[a]]\nkbd:[k] footnote:[n] [[b]]", vec![1, 2]),
            // A hard break writes a line ending of its own, before the one typed.
            ("x +\n[[a]]\n[.r]#y\nz# (((t)))", vec![2, 4]),
            ("link:u[t\nv] [[a]] \n\n(((t)))   ", vec![1, 3]),
        ] {
            let (held, recounted) = held_lines_both_ways(&listing(body));
            assert_eq!(held, lines, "for {body:?}");
            assert_eq!(recounted, lines, "for {body:?}");
        }
    }

    mod properties {
        use proptest::prelude::*;

        use super::{credit_trees, held_lines_both_ways, map_plain_text, mapped_all};
        use adocpdf_core::document::{InlineNode, InlineStyle};

        /// The range this crate once used to mark inline structure.
        const MARKER_RANGE_START: char = '\u{fdd0}';
        const MARKER_RANGE_END: char = '\u{fdef}';

        /// The range `asciidoc-parser` 0.29 used for its own placeholders.
        const SENTINEL_RANGE_START: char = '\u{e000}';
        const SENTINEL_RANGE_END: char = '\u{e003}';

        /// Source text a document could plausibly contain, and the characters
        /// that were once reserved.
        fn source_text() -> impl Strategy<Value = String> {
            let character = prop_oneof![
                // The characters that carry meaning in AsciiDoc's inline
                // grammar. Weighted heavily: they are what could become
                // structure the author did not write.
                8 => prop_oneof![
                    Just('*'), Just('_'), Just('`'), Just('^'), Just('~'), Just('#'),
                    Just('<'), Just('>'), Just('&'), Just('+'), Just('\\'), Just('{'),
                    Just('}'), Just('['), Just(']'), Just(':'), Just(';'), Just('"'),
                ],
                6 => prop::char::range('a', 'z'),
                2 => prop::char::range('0', '9'),
                2 => Just(' '),
                1 => prop_oneof![
                    Just('\u{a9}'), Just('\u{2014}'), Just('\u{4e2d}'), Just('\u{f8ff}'),
                ],
                // The ranges this crate used for markers, and the parser for
                // its placeholders. Both were refused in source once; the
                // mapper must treat them as the text they are.
                2 => prop::char::range(MARKER_RANGE_START, MARKER_RANGE_END),
                1 => prop::char::range(SENTINEL_RANGE_START, SENTINEL_RANGE_END),
            ];

            proptest::collection::vec(character, 1..40)
                .prop_map(|characters| characters.into_iter().collect())
        }

        /// Character references, things that only look like one, and the
        /// characters both are made of.
        ///
        /// Two shapes are left out because each makes the *paragraph* this is
        /// compared with something else, and says nothing about references:
        /// `;;` starts a description list, and two `&lt;` in a row open a
        /// cross-reference.
        fn reference_text() -> impl Strategy<Value = String> {
            let piece = prop_oneof![
                4 => "&(#[0-9]{1,7}|#x[0-9a-fA-F]{1,6}|amp|quot|apos|gt|[a-z]{1,6});",
                2 => "[&;x0-9a-f ]",
                1 => Just("&#".to_owned()),
                1 => Just("&amp;".to_owned()),
            ];
            proptest::collection::vec(piece, 1..8)
                .prop_map(|pieces| pieces.concat())
                .prop_filter("the paragraph would not be one", |text| {
                    !text.contains(";;") && !text.contains("&lt;")
                })
        }

        /// The text as one paragraph's worth of content.
        ///
        /// A leading word keeps the line a paragraph: on its own it could be
        /// an attribute list or an attribute entry, which carry no text.
        fn sentence(text: &str) -> String {
            format!("Lead {text} end.")
        }

        fn is_reserved(character: char) -> bool {
            (MARKER_RANGE_START..=MARKER_RANGE_END).contains(&character)
                || (SENTINEL_RANGE_START..=SENTINEL_RANGE_END).contains(&character)
        }

        /// The text with every once-reserved character replaced by `stand_in`.
        fn substituted(text: &str, stand_in: char) -> String {
            text.chars()
                .map(|character| {
                    if is_reserved(character) {
                        stand_in
                    } else {
                        character
                    }
                })
                .collect()
        }

        /// The ordinary character that stands in for each once-reserved one
        /// in `text`, in the order they first appear.
        ///
        /// Each distinct character gets its own, from the supplementary
        /// private-use plane, which the generator never produces: two roles
        /// named by different characters must stay two roles, and one stand-in
        /// for all of them would make `[a b]` of them, which is one role
        /// written twice.
        fn stand_ins(text: &str) -> Vec<(char, char)> {
            let mut found: Vec<(char, char)> = Vec::new();
            for character in text.chars().filter(|&character| is_reserved(character)) {
                if found.iter().all(|&(reserved, _)| reserved != character) {
                    let index = u32::try_from(found.len()).unwrap();
                    let stand_in = char::from_u32(0xF_0000 + index).unwrap();
                    found.push((character, stand_in));
                }
            }
            found
        }

        /// The text with each once-reserved character replaced by its own
        /// stand-in.
        fn ordinary(text: &str) -> String {
            let stand_ins = stand_ins(text);
            text.chars()
                .map(|character| {
                    stand_ins
                        .iter()
                        .find(|&&(reserved, _)| reserved == character)
                        .map_or(character, |&(_, stand_in)| stand_in)
                })
                .collect()
        }

        /// A skipped-report entry with the same substitution applied, in both
        /// the spellings a report can hold a character in: as itself, and as
        /// the escape a `{:?}`-formatted name writes for one that is not
        /// printable.
        fn ordinary_report(report: &str, text: &str) -> String {
            let mut report = report.to_owned();
            for (character, stand_in) in stand_ins(text) {
                report = report
                    .replace(
                        &character.escape_debug().to_string(),
                        &stand_in.escape_debug().to_string(),
                    )
                    .replace(character, &stand_in.to_string());
            }
            report
        }

        /// A tree's structure, with its text reduced to a length.
        #[derive(Debug, PartialEq, Eq)]
        enum Shape {
            Text(usize),
            Styled(InlineStyle, Vec<Self>),
            LineBreak,
        }

        fn shape(nodes: &[InlineNode]) -> Vec<Shape> {
            nodes
                .iter()
                .map(|node| match node {
                    InlineNode::Text(text) => Shape::Text(text.chars().count()),
                    InlineNode::Styled { style, children } => {
                        Shape::Styled(*style, shape(children))
                    }
                    InlineNode::LineBreak => Shape::LineBreak,
                })
                .collect()
        }

        fn plain(nodes: &[InlineNode]) -> String {
            let mut out = String::new();
            for node in nodes {
                node.write_plain_text(&mut out);
            }
            out
        }

        proptest! {
            // 8,192 cases, not the default 256, and not a guess. A shape that
            // needs four characters in order — `[`, one character, `]`, a
            // quote pair — turned up about once in 5,000 inputs, so 256 cases
            // met it on 2 runs in 40, and a pull request passed that `main`
            // then failed. At 8,192 a shape that rare is met on about four
            // runs in five. Measured at roughly 1.2ms a case, linear: the
            // three properties together took 0.39s at 256 cases and 10.1s at
            // 8,192 under `cargo llvm-cov`, running in parallel.
            // `PROPTEST_CASES` overrides this for a deeper run.
            #![proptest_config(ProptestConfig::with_cases(8192))]

            /// A once-reserved character creates no structure. The source is
            /// mapped twice: as written, and with each such character replaced
            /// by an ordinary private-use character of the same kind, a
            /// different one for each — neither a word character nor a space,
            /// so constrained formatting sees the same boundaries. The two trees must have
            /// the same shape and report the same constructs. A report may
            /// name the character, as a role named by it does, so the reports
            /// are compared with the substitution applied to them too.
            #[test]
            fn reserved_characters_create_no_structure(text in source_text()) {
                let ordinary = ordinary(&text);

                let (typed, typed_skips) = mapped_all(&sentence(&text));
                let (control, control_skips) = mapped_all(&sentence(&ordinary));

                let typed_skips: Vec<String> = typed_skips
                    .iter()
                    .map(|report| ordinary_report(report, &text))
                    .collect();
                prop_assert_eq!(shape(&typed), shape(&control), "for {:?}", text);
                prop_assert_eq!(typed_skips, control_skips, "for {:?}", text);
            }

            /// A once-reserved character survives as text exactly where an
            /// ordinary character would, and never vanishes unreported.
            ///
            /// Not every character typed reaches the text: in `[x]^*^` the
            /// `x` is a role, not text, whatever character it is. So the
            /// source is mapped again with each once-reserved character
            /// replaced by U+2042, a printable symbol the generator never
            /// produces, and the two must keep the same number. Where a
            /// once-reserved character is missing from the text, the construct
            /// that took it must have been reported — dropping one silently
            /// is the defect this property first found, in `[\u{fdd0}]^*^`.
            #[test]
            fn reserved_characters_survive(text in source_text()) {
                const STAND_IN: char = '\u{2042}';
                let (nodes, skips) = mapped_all(&sentence(&text));
                let (control, _) = mapped_all(&sentence(&substituted(&text, STAND_IN)));

                let typed = text.chars().filter(|&character| is_reserved(character)).count();
                let kept = plain(&nodes).chars().filter(|&character| is_reserved(character)).count();
                let kept_by_control = plain(&control).chars().filter(|&character| character == STAND_IN).count();

                prop_assert_eq!(kept, kept_by_control, "for {:?}", text);
                prop_assert!(
                    kept == typed || !skips.is_empty(),
                    "{} of {} lost without a report, for {:?}", typed - kept, typed, text
                );
            }

            /// A reference reads the same in a quote's attribution as in a
            /// paragraph: both are trees, and the attribution's is read with
            /// the one addition `map_attribution` makes, which must change
            /// nothing where substitutions applied. Structure is compared, not
            /// only text, so a reference that made structure in one and not the
            /// other would show.
            #[test]
            fn a_reference_reads_the_same_in_an_attribution(text in reference_text()) {
                let (body, body_skips) = mapped_all(&sentence(&text));
                let (attribution, _) =
                    credit_trees(&format!("\"Body.\"\n-- {}", sentence(&text)));
                let attribution = attribution.unwrap_or_default();

                prop_assert_eq!(attribution.text.nodes(), body.as_slice(), "for {:?}", text);
                prop_assert_eq!(attribution.unsupported, body_skips, "for {:?}", text);
            }

            /// A reference in an attribute's value reads, where the attribute
            /// is used, as it does in text that arrives as a string. The
            /// comparison is not with the same text typed in the paragraph:
            /// two `#` there mark a highlight, and in a value they do not.
            #[test]
            fn a_reference_reads_the_same_through_an_attribute(text in reference_text()) {
                let value = text.trim();
                let (nodes, _) = mapped_all(&format!(":x: {value}\n\nLead {{x}} end."));
                let read = map_plain_text(&format!("Lead {value} end."));

                prop_assert_eq!(nodes.len(), 1, "for {:?}", text);
                prop_assert_eq!(plain(&nodes), read.text.plain_text(), "for {:?}", text);
            }

            /// References are resolved once and nothing else is touched:
            /// escaping every ampersand in a text and reading it gives the
            /// text back. Whitespace at the end is not content.
            #[test]
            fn an_escaped_ampersand_is_only_an_ampersand(text in source_text()) {
                let read = map_plain_text(&text.replace('&', "&amp;"));

                prop_assert_eq!(read.text.plain_text(), text.trim_end());
            }

            /// No construct leaks markup into the model. A `<` in the model's
            /// text is one the source typed, or one a character reference or
            /// the attribute `lt` in it names — every character reference
            /// starts with an ampersand, so their count bounds how many there
            /// can be. The passthrough that names
            /// its own substitutions is checked explicitly: its rendered value
            /// is the one place HTML could come from.
            #[test]
            fn no_markup_leaks_from_a_construct(text in source_text()) {
                for source in [sentence(&text), format!("Lead pass:q[{text}] end.")] {
                    let (nodes, _) = mapped_all(&source);

                    let angles = plain(&nodes).matches('<').count();
                    let allowed = source.matches('<').count()
                        + source.matches('&').count()
                        + source.to_lowercase().matches("{lt}").count();

                    prop_assert!(angles <= allowed, "markup leaked from {:?}", source);
                }
            }
        }

        /// Pieces of a verbatim block's lines: the constructs that hold a
        /// line, the ones that write text or line endings of their own, and
        /// the ones that write nothing.
        const VERBATIM_PIECES: [&str; 32] = [
            "[[a]]",
            "(((t)))",
            "anchor:x[]",
            "indexterm:[t]",
            "*[[b]]*",
            "_(((u)))_",
            "\"`[[q]]`\"",
            "'`(((s)))`'",
            "`c [[d]] e`",
            "pass:[p\nq]",
            "pass:q[*[[e]]*]",
            "+++r\ns+++",
            "+p+",
            "&#10;",
            "&#x0a;",
            "&amp;",
            "&lt;",
            "\\[[f]]",
            "{empty}",
            "{nbsp}",
            " ",
            "  ",
            "\t",
            "x",
            "--",
            "...",
            "footnote:[n]",
            "link:u[t\nv]",
            "kbd:[a]",
            "[.r]#s\nt#",
            " +",
            "(((g\nh)))",
        ];

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(1024))]

            /// The line a held construct stands on, kept as text is written,
            /// is the line reading back over the whole text finds.
            #[test]
            fn the_kept_line_count_agrees_with_a_recount(
                pieces in proptest::collection::vec(
                    (prop::sample::select(VERBATIM_PIECES.to_vec()), any::<bool>()),
                    1..24,
                )
            ) {
                let body: String = pieces
                    .iter()
                    .map(|&(piece, ends_line)| if ends_line { format!("{piece}\n") } else { piece.to_owned() })
                    .collect();
                let (held, recounted) =
                    held_lines_both_ways(&format!("[subs=normal]\n----\n{body}\n----\n"));

                prop_assert_eq!(held, recounted, "for {:?}", body);
            }
        }
    }
}
