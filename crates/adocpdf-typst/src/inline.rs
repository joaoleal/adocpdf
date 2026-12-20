//! Writing text within a line as engine markup.

use std::cell::{Cell, RefCell};

use adocpdf_core::document::{InlineNode, InlineStyle, InlineText};
use adocpdf_core::look::Look;
use adocpdf_core::style::{FontStyle, InlineLook, LetterCase, TextStyle};

use crate::breaks::{self, BEFORE_WIDE, HOLD, OPEN, Piece, SOFT, State, Tokens};
use crate::markup::string_literal;
use crate::style::{Joins, Paragraph, Styles, half_leading, listed};

/// Text within a line, and how the text around it is set.
#[derive(Debug, Clone)]
struct Surroundings {
    /// The style in effect.
    style: TextStyle,
    /// The face that formatting in the source, or a role, asked for. Nothing
    /// where none did: the text is then in the face of its category.
    face: Option<FontStyle>,
    /// Whether the engine slants upright text here and the other way round.
    flipped: bool,
}

/// Writes one run of text.
#[derive(Debug)]
pub(crate) struct Inline<'a> {
    styles: &'a Styles<'a>,
    look: &'a Look,
    /// Whether the text so far ended inside a word.
    within_a_word: Cell<bool>,
    /// The text so far, as far as where a line may end depends on it.
    breaks: Cell<State>,
    /// The tokens so far, and how wide they are: a token wider than a line
    /// is divided between any two characters, as the reference divides it.
    tokens: RefCell<Tokens>,
    /// Whether each run of spaces, tabs and line feeds is set as one space,
    /// as the reference sets prose.
    collapses: bool,
    /// Whether the text begins inside a word, as a piece of a divided one
    /// does.
    continues: bool,
}

/// Whether bold and italic in the source are added to the face of the text they
/// are in, or take its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Formatting {
    /// Added: italic in a bold heading is both.
    Adds,
    /// In its place: bold in an italic caption is upright.
    Replaces,
}

impl<'a> Inline<'a> {
    /// Writes text in `styles` and `look`, on lines at most `widest` points
    /// wide.
    pub(crate) fn new(styles: &'a Styles<'a>, look: &'a Look, widest: f64) -> Self {
        Self {
            styles,
            look,
            within_a_word: Cell::new(false),
            breaks: Cell::new(State::default()),
            tokens: RefCell::new(Tokens::new(widest)),
            collapses: true,
            continues: false,
        }
    }

    /// The same, for text that begins inside a word: so a word divided into
    /// pieces is capitalized once, and not every piece.
    pub(crate) fn continuing_a_word(self) -> Self {
        Self {
            continues: true,
            ..self
        }
    }

    /// The same, keeping every space, tab and line feed as it is written,
    /// where the reference does not normalize the text: a quotation's
    /// attribution, the revision line, an entry of the contents.
    pub(crate) fn keeping_whitespace(self) -> Self {
        Self {
            collapses: false,
            ..self
        }
    }

    /// `text` as one content expression, in code mode, where the text around it
    /// is set in `style`.
    ///
    /// Every run of text goes through [`string_literal`] and nothing else;
    /// every structural instruction is a function name from a closed
    /// vocabulary. Content values concatenate with `+`, so a sequence needs no
    /// markup mode and no whitespace-sensitive syntax.
    ///
    /// Empty content still has to produce a valid expression, so it produces an
    /// empty string literal rather than nothing at all.
    pub(crate) fn write(
        &self,
        text: &InlineText,
        style: &TextStyle,
        formatting: Formatting,
    ) -> String {
        let surroundings = Surroundings {
            style: style.clone(),
            face: (formatting == Formatting::Adds).then_some(style.style),
            flipped: false,
        };
        let write = || {
            self.within_a_word.set(self.continues);
            self.breaks.set(State::default());
            self.tokens.borrow_mut().restart();
            self.nodes(text.nodes(), &surroundings)
        };
        // Written once to find the paragraph's faces. Where they all have the
        // edges of the text around them, that is the paragraph; otherwise it is
        // written again, every run with the edges the paragraph gives it.
        let outer = self.styles.enter(None);
        let before = self.styles.watch();
        self.tokens.borrow_mut().forget();
        let first = write();
        // A word across runs of formatting that is wider than a line whole
        // is divided as one: written again, knowing each word's width.
        let misjudged = self.tokens.borrow().misjudged();
        let mut content = if misjudged {
            self.tokens.borrow_mut().learn();
            write()
        } else {
            first
        };
        let seen = self.styles.seen(before);
        if seen.mixed {
            let paragraph = Paragraph {
                deepest: seen.deepest,
                half_leading: half_leading(style),
            };
            self.styles.enter(Some(paragraph));
            content = write();
            // The engine gives every line the edges of the text around it as
            // well, whether or not any of it is on the line: so the lower edge
            // is the paragraph's, and the upper the lower of the two.
            let edges = self.styles.edges_around(style, paragraph);
            if !edges.is_empty() {
                content = format!("text({}, {content})", listed(&edges));
            }
        }
        self.styles.enter(outer);
        content
    }

    /// `text` in the look of the role `name`, on a line of its own below text
    /// set in `style`.
    ///
    /// What the role asks of the face is added to that of the text around it,
    /// even where the role says it takes its place: so the reference sets the
    /// subtitle of a section, whose theme asks for italic alone, bold italic.
    ///
    /// The line is as tall as the role's letters, and not as those above it.
    pub(crate) fn line_below(&self, text: &InlineText, name: &str, style: &TextStyle) -> String {
        self.within_a_word.set(false);
        self.breaks.set(State::default());
        self.tokens.borrow_mut().forget();
        let around = Surroundings {
            style: style.clone(),
            face: Some(style.style),
            flipped: false,
        };
        let look = InlineLook {
            replaces_face: false,
            ..self.look.role(name).cloned().unwrap_or_default()
        };
        let content = self.looking(text.nodes(), &look, &around, Joins::default());
        let edges = self.styles.edges_below(style, &style.changed(&look.text));
        format!("text({}, {content})", listed(&edges))
    }

    /// Renders a sequence of nodes as one concatenated content expression.
    fn nodes(&self, nodes: &[InlineNode], around: &Surroundings) -> String {
        let parts: Vec<_> = nodes
            .iter()
            .enumerate()
            .map(|(index, node)| {
                let before = index.checked_sub(1).and_then(|index| nodes.get(index));
                let joins = Joins {
                    before: before.is_some_and(|node| !edge_is_space(node, Edge::End)),
                    after: nodes
                        .get(index + 1)
                        .is_some_and(|node| !edge_is_space(node, Edge::Start)),
                };
                self.node(node, around, joins)
            })
            .collect();
        if parts.is_empty() {
            string_literal("")
        } else {
            joined(parts)
        }
    }

    fn node(&self, node: &InlineNode, around: &Surroundings, joins: Joins) -> String {
        let (style, children) = match node {
            InlineNode::Text(text) => {
                self.styles.note(&around.style);
                let text = self.collapsed(text);
                let text = self.cased(&text, &around.style);
                return self.broken(&text, &around.style);
            }
            InlineNode::LineBreak => {
                self.within_a_word.set(false);
                self.breaks.set(State::default());
                self.tokens.borrow_mut().line_break();
                return "linebreak()".to_owned();
            }
            InlineNode::Styled { style, children } => (*style, children.as_slice()),
        };
        self.styled(style, children, around, joins)
    }

    /// `text` with each run of spaces, tabs and line feeds set as one space,
    /// as Asciidoctor PDF's formatter does before it reads the formatting:
    /// `string.tr_s(" \t\n", " ")`. A no-break space is not in it.
    ///
    /// A run ends with its text node. The adapter gathers text that is
    /// contiguous in the source into one node, and two nodes side by side
    /// had something between them that left no text, an anchor or an index
    /// term, which the reference writes as a tag: and a tag ends a run there.
    fn collapsed(&self, text: &str) -> String {
        if !self.collapses {
            return text.to_owned();
        }
        let mut after_space = false;
        let mut out = String::with_capacity(text.len());
        for letter in text.chars() {
            if matches!(letter, ' ' | '\t' | '\n') {
                if !after_space {
                    out.push(' ');
                }
                after_space = true;
            } else {
                out.push(letter);
                after_space = false;
            }
        }
        out
    }

    fn styled(
        &self,
        style: InlineStyle,
        children: &[InlineNode],
        around: &Surroundings,
        joins: Joins,
    ) -> String {
        let look = |name| self.look.role(name);
        match style {
            InlineStyle::Strong => self.faced(children, FontStyle::Bold, around),
            InlineStyle::Emphasis => self.faced(children, FontStyle::Italic, around),
            InlineStyle::Monospace => self.looking(children, &self.look.codespan, around, joins),
            InlineStyle::Highlight => self.looking(children, &self.look.mark, around, joins),
            InlineStyle::Underline => self.with_role(children, look("underline"), around, joins),
            InlineStyle::Strikethrough => {
                self.with_role(children, look("line-through"), around, joins)
            }
            InlineStyle::Larger => self.with_role(children, look("big"), around, joins),
            InlineStyle::Smaller => self.with_role(children, look("small"), around, joins),
            InlineStyle::Superscript | InlineStyle::Subscript => {
                let inner = Surroundings {
                    style: Styles::script(&around.style),
                    ..around.clone()
                };
                let content = self.nodes(children, &inner);
                let raised = style == InlineStyle::Superscript;
                self.styles.shifted(&content, &inner.style, raised)
            }
        }
    }

    /// Children in a face of their own, marked as what it means: a reader of
    /// the PDF is told that the text is important or stressed.
    fn faced(&self, children: &[InlineNode], face: FontStyle, around: &Surroundings) -> String {
        let (function, flips) = match face {
            FontStyle::Italic => ("emph(", true),
            _ => ("strong(delta: 0, ", false),
        };
        let face = around.face.map_or(face, |before| before.and(face));
        let flipped = around.flipped != flips;
        let inner = Surroundings {
            style: TextStyle {
                style: face,
                ..around.style.clone()
            },
            face: Some(face),
            flipped,
        };
        // What the engine already does here, before it is told anything: what
        // it did outside, turned over where this element turns it over.
        let implied = TextStyle {
            style: FontStyle::of(
                around.style.style.is_bold(),
                around.style.style.is_italic() != flips,
            ),
            ..around.style.clone()
        };
        let content = self.nodes(children, &inner);
        let content = self.styles.text(&content, &implied, &inner.style, flipped);
        format!("{function}{content})")
    }

    fn with_role(
        &self,
        children: &[InlineNode],
        look: Option<&InlineLook>,
        around: &Surroundings,
        joins: Joins,
    ) -> String {
        look.map_or_else(
            || self.nodes(children, around),
            |look| self.looking(children, look, around, joins),
        )
    }

    /// Children in the look a theme gives a kind of text.
    fn looking(
        &self,
        children: &[InlineNode],
        look: &InlineLook,
        around: &Surroundings,
        joins: Joins,
    ) -> String {
        let mut style = around.style.changed(&look.text);
        let face = match (look.text.style, around.face) {
            (Some(face), Some(before)) if !look.replaces_face => Some(before.and(face)),
            (Some(face), _) => Some(face),
            (None, before) => before,
        };
        // A typeface of its own does not take the face of a category either.
        let of_category = if look.text.family.is_some() {
            FontStyle::Normal
        } else {
            around.style.style
        };
        style.style = face.unwrap_or(of_category);
        let inner = Surroundings {
            style,
            face,
            flipped: around.flipped,
        };
        let content = self.nodes(children, &inner);
        let mut content = self
            .styles
            .text(&content, &around.style, &inner.style, inner.flipped);
        if let Some(decoration) = look.text.decoration {
            content = self.styles.decorated(&content, decoration, &inner.style);
        }
        self.styles.boxed(&content, look, &inner.style, joins)
    }

    /// The text, with a line allowed to end where the reference ends one and
    /// nowhere else.
    fn broken(&self, text: &str, style: &TextStyle) -> String {
        let mut state = self.breaks.get();
        let widths = self.styles.widths(text, style);
        let pieces = breaks::pieces(text, &mut state, &mut self.tokens.borrow_mut(), &widths);
        self.breaks.set(state);
        let mut parts: Vec<String> = pieces
            .into_iter()
            .map(|piece| match piece {
                Piece::Text(text) => string_literal(&text),
                Piece::Hold => HOLD.to_owned(),
                Piece::Open => OPEN.to_owned(),
                Piece::EndLine => BEFORE_WIDE.to_owned(),
                Piece::SoftHyphen => SOFT.to_owned(),
            })
            .collect();
        match parts.len() {
            0 => string_literal(""),
            1 => parts.pop().unwrap_or_default(),
            _ => format!("({})", joined(parts)),
        }
    }

    /// The text in the letters its style asks for.
    fn cased(&self, text: &str, style: &TextStyle) -> String {
        let within = self.within_a_word.get();
        if let Some(last) = text.chars().next_back() {
            self.within_a_word.set(!last.is_whitespace());
        }
        style.letter_case.map_or_else(
            || text.to_owned(),
            |case: LetterCase| case.apply_within(text, within),
        )
    }
}

/// One end of a piece of text.
#[derive(Debug, Clone, Copy)]
enum Edge {
    Start,
    End,
}

/// Whether a node has a space, or the end of a line, at one of its ends.
fn edge_is_space(node: &InlineNode, edge: Edge) -> bool {
    match node {
        InlineNode::Text(text) => {
            let letter = match edge {
                Edge::Start => text.chars().next(),
                Edge::End => text.chars().next_back(),
            };
            letter.is_none_or(char::is_whitespace)
        }
        InlineNode::LineBreak => true,
        InlineNode::Styled { children, .. } => {
            let child = match edge {
                Edge::Start => children.first(),
                Edge::End => children.last(),
            };
            child.is_none_or(|child| edge_is_space(child, edge))
        }
    }
}

/// How many expressions are joined by one run of `+`.
const JOINED_AT_ONCE: usize = 64;

/// Joins content expressions into one.
///
/// The engine reads `a + b + c` as a tree as deep as the run is long, and
/// walks it by recursion, so a paragraph of ten thousand spans overflowed the
/// stack. A long run is joined in groups, and those in groups again.
pub(crate) fn joined(mut parts: Vec<String>) -> String {
    while parts.len() > JOINED_AT_ONCE {
        parts = parts
            .chunks(JOINED_AT_ONCE)
            .map(|group| format!("({})", group.join(" + ")))
            .collect();
    }
    parts.join(" + ")
}

/// A word of a text, and the space after it, both in the formatting they are in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Word {
    pub(crate) text: InlineText,
    /// Empty where the text ends, or the source breaks the line.
    pub(crate) space: InlineText,
    /// Whether the text continues the word before it: a piece of a word
    /// divided between its characters.
    pub(crate) continues: bool,
}

/// Divides text into its words. One that ends with a line break is where the
/// source breaks the line.
pub(crate) fn words(text: &InlineText) -> Vec<Word> {
    let mut words = vec![(Vec::new(), None)];
    divide(text.nodes(), &mut Vec::new(), &mut words);
    words
        .into_iter()
        .filter(|(word, space)| !word.is_empty() || space.is_some())
        .map(|(word, space)| Word {
            text: InlineText::from_nodes(word),
            space: InlineText::from_nodes(space.into_iter().collect()),
            continues: false,
        })
        .collect()
}

/// Adds the words of `nodes` to `words`, the last of which is not complete.
fn divide(
    nodes: &[InlineNode],
    within: &mut Vec<InlineStyle>,
    words: &mut Vec<(Vec<InlineNode>, Option<InlineNode>)>,
) {
    let dressed = |node: InlineNode, within: &[InlineStyle]| {
        within
            .iter()
            .rev()
            .fold(node, |inner, style| InlineNode::Styled {
                style: *style,
                children: vec![inner],
            })
    };
    for node in nodes {
        match node {
            InlineNode::Text(text) => {
                for piece in text.split_inclusive(' ') {
                    let word = piece.strip_suffix(' ');
                    if let Some((nodes, space)) = words.last_mut() {
                        let letters = word.unwrap_or(piece);
                        if !letters.is_empty() {
                            nodes.push(dressed(InlineNode::text(letters), within));
                        }
                        *space = word.map(|_| dressed(InlineNode::text(" "), within));
                    }
                    if word.is_some() {
                        words.push((Vec::new(), None));
                    }
                }
            }
            InlineNode::LineBreak => {
                if let Some((nodes, _)) = words.last_mut() {
                    nodes.push(InlineNode::LineBreak);
                }
                words.push((Vec::new(), None));
            }
            InlineNode::Styled { style, children } => {
                within.push(*style);
                divide(children, within, words);
                within.pop();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use adocpdf_core::look::Look;
    use adocpdf_core::style::TextChange;

    use super::*;
    use crate::fonts::Fonts;
    use crate::testing;

    fn styled(style: InlineStyle, text: &str) -> InlineNode {
        InlineNode::styled(style, vec![InlineNode::text(text)])
    }

    /// `text` as it is written into text of the face `face`.
    fn written(text: &InlineText, face: FontStyle, formatting: Formatting, look: &Look) -> String {
        let catalog = testing::fonts();
        let fonts = Fonts::load(&catalog);
        let styles = Styles::new(&fonts, &catalog);
        let style = TextStyle {
            style: face,
            ..testing::theme().typography().text.clone()
        };
        Inline::new(&styles, look, f64::INFINITY).write(text, &style, formatting)
    }

    /// `text` as written where the reference keeps it as the source has it.
    fn written_as_is(text: &InlineText) -> String {
        let catalog = testing::fonts();
        let fonts = Fonts::load(&catalog);
        let styles = Styles::new(&fonts, &catalog);
        let style = testing::theme().typography().text.clone();
        let look = Look::default();
        Inline::new(&styles, &look, f64::INFINITY)
            .keeping_whitespace()
            .write(text, &style, Formatting::Replaces)
    }

    #[test]
    fn a_run_of_spaces_tabs_and_line_feeds_in_prose_is_one_space() {
        let text = InlineText::from_nodes(vec![
            InlineNode::text("a \t b\n\nc "),
            InlineNode::text(" d\u{a0}\u{a0}e"),
        ]);

        let written = written(&text, FontStyle::Normal, Formatting::Adds, &Look::default());

        assert!(written.contains(r#""a b c ""#), "got: {written}");
        // A node of its own is a run of its own: an anchor may have stood
        // between, which the reference writes as a tag.
        assert!(written.contains("\" d\u{a0}\u{a0}e\""), "got: {written}");
    }

    #[test]
    fn a_space_on_either_side_of_formatting_is_kept() {
        let text = InlineText::from_nodes(vec![
            InlineNode::text("a "),
            styled(InlineStyle::Strong, " b "),
            InlineNode::text(" c"),
        ]);

        let written = written(&text, FontStyle::Normal, Formatting::Adds, &Look::default());

        assert!(written.contains(r#""a ""#), "got: {written}");
        assert!(written.contains(r#"" b ""#), "got: {written}");
        assert!(written.contains(r#"" c""#), "got: {written}");
    }

    #[test]
    fn text_kept_as_written_keeps_every_space() {
        let text = InlineText::from_nodes(vec![InlineNode::text("Somebody  Famous,\tA  Book")]);

        let written = written_as_is(&text);

        assert!(
            written.contains(r#""Somebody  Famous,\tA  Book""#),
            "got: {written}"
        );
    }

    #[test]
    fn a_paragraph_whose_faces_reach_alike_is_written_without_edges() {
        let text = InlineText::from_nodes(vec![
            InlineNode::text("one "),
            styled(InlineStyle::Strong, "two"),
            InlineNode::text(" three"),
        ]);

        let written = written(&text, FontStyle::Normal, Formatting::Adds, &Look::default());

        assert!(!written.contains("-edge"), "got: {written}");
    }

    #[test]
    fn italic_in_bold_text_is_both_where_formatting_is_added() {
        let text = InlineText::from_nodes(vec![styled(InlineStyle::Emphasis, "word")]);
        let look = Look::default();

        assert_eq!(
            written(&text, FontStyle::Bold, Formatting::Adds, &look),
            r#"emph("word")"#,
            "the engine's own slant, and the weight that is there"
        );
        assert_eq!(
            written(&text, FontStyle::Bold, Formatting::Replaces, &look),
            r#"emph(text(weight: "regular", "word"))"#
        );
    }

    #[test]
    fn bold_in_italic_text_is_upright_where_formatting_replaces() {
        let text = InlineText::from_nodes(vec![styled(InlineStyle::Strong, "word")]);

        assert_eq!(
            written(
                &text,
                FontStyle::Italic,
                Formatting::Replaces,
                &Look::default()
            ),
            r#"strong(delta: 0, text(weight: "bold", style: "normal", "word"))"#
        );
    }

    #[test]
    fn italic_in_italic_text_stays_italic() {
        // The engine's emphasis turns italic text upright, so it is told twice.
        let text = InlineText::from_nodes(vec![styled(InlineStyle::Emphasis, "word")]);

        for formatting in [Formatting::Adds, Formatting::Replaces] {
            assert_eq!(
                written(&text, FontStyle::Italic, formatting, &Look::default()),
                r#"emph(text(style: "normal", "word"))"#
            );
        }
    }

    #[test]
    fn letters_are_changed_run_by_run_and_a_word_across_two_is_one_word() {
        let look = Look {
            roles: [(
                "loud".to_owned(),
                InlineLook {
                    text: TextChange {
                        letter_case: Some(Some(LetterCase::Capitalize)),
                        ..TextChange::default()
                    },
                    ..InlineLook::default()
                },
            )]
            .into(),
            ..Look::default()
        };
        let catalog = testing::fonts();
        let fonts = Fonts::load(&catalog);
        let styles = Styles::new(&fonts, &catalog);
        let text = InlineText::from_nodes(vec![
            InlineNode::text("one un"),
            styled(InlineStyle::Strong, "even two"),
        ]);
        let theme = testing::theme();

        let line = Inline::new(&styles, &look, f64::INFINITY).line_below(
            &text,
            "loud",
            &theme.typography().text,
        );

        assert!(
            line.contains(r#""One Un""#) && line.contains(r#""even Two""#),
            "got: {line}"
        );
    }

    #[test]
    fn a_text_is_divided_after_each_space_with_its_formatting() {
        let text = InlineText::from_nodes(vec![
            InlineNode::text("one tw"),
            styled(InlineStyle::Strong, "o three"),
            InlineNode::LineBreak,
            InlineNode::text("four"),
        ]);

        let word = |text: Vec<InlineNode>, space: Vec<InlineNode>| Word {
            text: InlineText::from_nodes(text),
            space: InlineText::from_nodes(space),
            continues: false,
        };
        assert_eq!(
            words(&text),
            [
                word(vec![InlineNode::text("one")], vec![InlineNode::text(" ")]),
                word(
                    vec![InlineNode::text("tw"), styled(InlineStyle::Strong, "o")],
                    vec![styled(InlineStyle::Strong, " ")],
                ),
                word(
                    vec![styled(InlineStyle::Strong, "three"), InlineNode::LineBreak],
                    vec![],
                ),
                word(vec![InlineNode::text("four")], vec![]),
            ]
        );
    }

    #[test]
    fn a_long_run_of_pieces_is_joined_in_groups() {
        let pieces: Vec<_> = (0..200).map(|piece| format!("p{piece}")).collect();
        let joined = joined(pieces.clone());

        assert!(joined.starts_with("(p0 + p1 + "), "got: {joined}");
        assert_eq!(joined.matches('(').count(), 4);
        assert_eq!(joined.replace(['(', ')'], ""), pieces.join(" + "));
    }
}
