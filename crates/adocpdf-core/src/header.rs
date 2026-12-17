//! Who wrote a document and which version of it this is.
//!
//! All of it is text the author typed, so every field is [`InlineText`]: it is
//! content, and reaches the page the way any other content does.

use crate::document::InlineText;

/// One of the people who wrote the document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Author {
    name: InlineText,
    email: Option<InlineText>,
}

impl Author {
    /// Creates an author known only by name.
    #[must_use]
    pub const fn new(name: InlineText) -> Self {
        Self { name, email: None }
    }

    /// Records where the author can be written to.
    ///
    /// The language allows a URL here as well as an address, and it is text
    /// either way: nothing checks or follows it.
    #[must_use]
    pub fn with_email(mut self, email: InlineText) -> Self {
        self.email = Some(email);
        self
    }

    /// The author's name.
    #[must_use]
    pub const fn name(&self) -> &InlineText {
        &self.name
    }

    /// Where the author can be written to, if the source said.
    #[must_use]
    pub const fn email(&self) -> Option<&InlineText> {
        self.email.as_ref()
    }
}

/// Which version of the document this is.
///
/// Every part is optional, because a source may give any of them alone.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Revision {
    label: Option<InlineText>,
    number: Option<InlineText>,
    date: Option<InlineText>,
    remark: Option<InlineText>,
}

impl Revision {
    /// Creates a revision that says nothing yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the word a reader sees before the number, such as "Version".
    #[must_use]
    pub fn with_label(mut self, label: InlineText) -> Self {
        self.label = Some(label);
        self
    }

    /// Sets the revision's number, which need not be numeric.
    #[must_use]
    pub fn with_number(mut self, number: InlineText) -> Self {
        self.number = Some(number);
        self
    }

    /// Sets the revision's date, as the source wrote it.
    #[must_use]
    pub fn with_date(mut self, date: InlineText) -> Self {
        self.date = Some(date);
        self
    }

    /// Sets what the source says about the revision.
    #[must_use]
    pub fn with_remark(mut self, remark: InlineText) -> Self {
        self.remark = Some(remark);
        self
    }

    /// The word to set before the number.
    ///
    /// `None` without a number: a label with nothing to label is not content.
    #[must_use]
    pub const fn label(&self) -> Option<&InlineText> {
        match self.number {
            Some(_) => self.label.as_ref(),
            None => None,
        }
    }

    /// The revision's number.
    #[must_use]
    pub const fn number(&self) -> Option<&InlineText> {
        self.number.as_ref()
    }

    /// The revision's date.
    #[must_use]
    pub const fn date(&self) -> Option<&InlineText> {
        self.date.as_ref()
    }

    /// What the source says about the revision.
    #[must_use]
    pub const fn remark(&self) -> Option<&InlineText> {
        self.remark.as_ref()
    }

    /// Whether there is nothing here for a reader to see.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.number.is_none() && self.date.is_none() && self.remark.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> InlineText {
        InlineText::new(value)
    }

    #[test]
    fn an_author_has_an_email_only_when_given_one() {
        let author = Author::new(text("Ann"));
        assert_eq!(author.email(), None);

        let author = author.with_email(text("ann@example.org"));
        assert_eq!(author.name(), &text("Ann"));
        assert_eq!(author.email(), Some(&text("ann@example.org")));
    }

    #[test]
    fn any_part_of_a_revision_alone_is_something_to_see() {
        assert!(Revision::new().is_empty());
        assert!(!Revision::new().with_number(text("1")).is_empty());
        assert!(!Revision::new().with_date(text("today")).is_empty());
        assert!(!Revision::new().with_remark(text("draft")).is_empty());
    }

    #[test]
    fn a_label_is_shown_only_with_the_number_it_labels() {
        let labelled = Revision::new().with_label(text("Version"));

        assert!(labelled.is_empty());
        assert_eq!(labelled.label(), None);
        assert_eq!(
            labelled.with_number(text("1")).label(),
            Some(&text("Version"))
        );
    }
}
