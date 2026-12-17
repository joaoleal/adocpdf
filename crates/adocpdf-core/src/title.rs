//! A title, and the two parts some titles are made of.

use crate::document::InlineText;

/// What a document or a section is called.
///
/// The whole of it is always kept, because some places show it whole: a list
/// of titles, or a title set on one line. A title that divides into a main
/// title and a subtitle also says where, for the places that set the two
/// apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Title {
    whole: InlineText,
    parts: Option<(InlineText, InlineText)>,
}

impl Title {
    /// Creates a title with no subtitle.
    #[must_use]
    pub const fn new(whole: InlineText) -> Self {
        Self { whole, parts: None }
    }

    /// Says which part of the title is the main one and which the subtitle.
    ///
    /// Neither holds whatever the source wrote between them.
    #[must_use]
    pub fn divided(mut self, main: InlineText, subtitle: InlineText) -> Self {
        self.parts = Some((main, subtitle));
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

    /// The same title with `apply` applied to each text that begins it, which
    /// is where a number goes.
    #[must_use]
    pub fn prefixed(&self, apply: impl Fn(&InlineText) -> InlineText) -> Self {
        Self {
            whole: apply(&self.whole),
            parts: self
                .parts
                .as_ref()
                .map(|(main, subtitle)| (apply(main), subtitle.clone())),
        }
    }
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

    #[test]
    fn a_divided_title_keeps_the_whole_of_it() {
        let title =
            Title::new(text("Storms: A history")).divided(text("Storms"), text("A history"));

        assert_eq!(title.whole(), &text("Storms: A history"));
        assert_eq!(title.main(), &text("Storms"));
        assert_eq!(title.subtitle(), Some(&text("A history")));
    }

    #[test]
    fn what_begins_a_title_begins_its_main_title_and_not_its_subtitle() {
        let title = Title::new(text("a: b"))
            .divided(text("a"), text("b"))
            .prefixed(|part| text(&format!("1. {part}")));

        assert_eq!(title.whole(), &text("1. a: b"));
        assert_eq!(title.main(), &text("1. a"));
        assert_eq!(title.subtitle(), Some(&text("b")));
    }
}
