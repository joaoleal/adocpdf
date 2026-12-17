//! A title, and the two parts some titles are made of.

use crate::document::{InlineNode, InlineText};

/// What a document or a section is called.
///
/// The whole of it is always kept, because some places show it whole: a list
/// of titles, or a title set on one line. A title may also name what divides it
/// into a main title and a subtitle, for the places that set the two apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title {
    whole: InlineText,
    separator: Option<String>,
    parts: Option<(InlineText, InlineText)>,
}

impl Title {
    /// Creates a title with no subtitle.
    #[must_use]
    pub const fn new(whole: InlineText) -> Self {
        Self {
            whole,
            separator: None,
            parts: None,
        }
    }

    /// Divides the title at the last `separator` with a space after it, if it
    /// has one. Neither part holds the two, and an empty separator divides
    /// nothing.
    ///
    /// A title divided inside a span has the span in both its parts.
    #[must_use]
    pub fn divided_at(mut self, separator: &str) -> Self {
        self.parts = if separator.is_empty() {
            None
        } else {
            divide(self.whole.nodes(), &format!("{separator} ")).map(|(main, subtitle)| {
                (
                    InlineText::from_nodes(main),
                    InlineText::from_nodes(subtitle),
                )
            })
        };
        self.separator = Some(separator.to_owned());
        self
    }

    /// The title as it was written.
    #[must_use]
    pub const fn whole(&self) -> &InlineText {
        &self.whole
    }

    /// The main title: all of it, where there is no subtitle.
    #[must_use]
    pub fn main(&self) -> &InlineText {
        self.parts.as_ref().map_or(&self.whole, |(main, _)| main)
    }

    /// The subtitle, if there is one.
    #[must_use]
    pub fn subtitle(&self) -> Option<&InlineText> {
        self.parts.as_ref().map(|(_, subtitle)| subtitle)
    }

    /// The same title with `apply` applied to it, which is how it gets a
    /// number. It is divided anew: a number can hold a separator too, as in
    /// `Appendix A: Extra`.
    #[must_use]
    pub fn prefixed(&self, apply: impl FnOnce(&InlineText) -> InlineText) -> Self {
        let title = Self::new(apply(&self.whole));
        match &self.separator {
            Some(separator) => title.divided_at(separator),
            None => title,
        }
    }
}

/// Divides a run of nodes at the last `separator` in any of its text.
fn divide(nodes: &[InlineNode], separator: &str) -> Option<(Vec<InlineNode>, Vec<InlineNode>)> {
    let nodes = joined(nodes);
    let (index, (before, after)) = nodes.iter().enumerate().rev().find_map(|(index, node)| {
        let parts = match node {
            InlineNode::Text(text) => {
                let (before, after) = text.rsplit_once(separator)?;
                let side = |text: &str| (!text.is_empty()).then(|| InlineNode::text(text));
                (side(before), side(after))
            }
            InlineNode::Styled { style, children } => {
                let (before, after) = divide(children, separator)?;
                let side = |children: Vec<InlineNode>| {
                    (!children.is_empty()).then(|| InlineNode::styled(*style, children))
                };
                (side(before), side(after))
            }
            InlineNode::LineBreak => return None,
        };
        Some((index, parts))
    })?;

    let mut main = nodes.get(..index)?.to_vec();
    main.extend(before);
    let mut subtitle: Vec<InlineNode> = after.into_iter().collect();
    subtitle.extend_from_slice(nodes.get(index + 1..)?);
    Some((main, subtitle))
}

/// `nodes` with the texts that stand beside each other in one.
fn joined(nodes: &[InlineNode]) -> Vec<InlineNode> {
    let mut joined: Vec<InlineNode> = Vec::with_capacity(nodes.len());
    for node in nodes {
        match (joined.last_mut(), node) {
            (Some(InlineNode::Text(before)), InlineNode::Text(text)) => before.push_str(text),
            _ => joined.push(node.clone()),
        }
    }
    joined
}

impl From<InlineText> for Title {
    fn from(whole: InlineText) -> Self {
        Self::new(whole)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> InlineText {
        InlineText::new(value)
    }

    #[test]
    fn a_title_without_a_subtitle_is_all_main_title() {
        let title = Title::new(text("Storms"));

        assert_eq!(title.main(), title.whole());
        assert_eq!(title.subtitle(), None);
    }

    /// The main title and the subtitle of `title`.
    fn parts(title: &Title) -> (String, Option<String>) {
        (
            title.main().plain_text(),
            title.subtitle().map(InlineText::plain_text),
        )
    }

    #[test]
    fn a_divided_title_keeps_the_whole_of_it() {
        let title = Title::new(text("Storms: A history")).divided_at(":");

        assert_eq!(title.whole(), &text("Storms: A history"));
        assert_eq!(title.main(), &text("Storms"));
        assert_eq!(title.subtitle(), Some(&text("A history")));
    }

    #[test]
    fn the_last_separator_with_a_space_after_it_divides_a_title() {
        for (whole, main, subtitle) in [
            ("a: b: c", "a: b", Some("c")),
            ("a: b:c", "a", Some("b:c")),
            ("a:b", "a:b", None),
            (": b", "", Some("b")),
        ] {
            assert_eq!(
                parts(&Title::new(text(whole)).divided_at(":")),
                (main.to_owned(), subtitle.map(str::to_owned))
            );
        }
        assert_eq!(
            Title::new(text("a b")).divided_at("").subtitle(),
            None,
            "an empty separator is none"
        );
    }

    #[test]
    fn what_begins_a_title_may_divide_it() {
        let label = |label: &'static str| {
            move |title: &InlineText| {
                let mut nodes = vec![InlineNode::text(label), InlineNode::text(" ")];
                nodes.extend_from_slice(title.nodes());
                InlineText::from_nodes(nodes)
            }
        };
        for (title, begins, main, subtitle) in [
            ("a: b", "1.", "1. a", "b"),
            ("a", "Appendix A:", "Appendix A", "a"),
            ("a: b", "Appendix A:", "Appendix A: a", "b"),
        ] {
            let title = Title::new(text(title)).divided_at(":");
            assert_eq!(
                parts(&title.prefixed(label(begins))),
                (main.to_owned(), Some(subtitle.to_owned()))
            );
        }
        assert_eq!(
            Title::new(text("a"))
                .prefixed(label("Appendix A:"))
                .subtitle(),
            None,
            "nothing divides a title that names no separator"
        );
    }
}
