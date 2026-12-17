//! What a theme decides for a document as a whole, and a document may decide
//! for itself.
//!
//! The defaults are Asciidoctor PDF's. Each setting is validated where it is
//! made, so one that is held is one that can be acted on.

use std::error::Error;
use std::fmt;
use std::num::NonZeroU32;

use crate::document::{InlineNode, InlineText};
use crate::header::Author;

/// Which documents have their header on a page of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TitlePage {
    /// A book does, and an article does not.
    #[default]
    ForBooks,
    /// Every document does.
    Always,
    /// No document does, and a book then shows no header at all.
    Never,
}

/// A place in a document that a count of its pages, or a footer, starts at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StartAt {
    /// The cover. There are no covers yet, so this is the title page.
    Cover,
    /// The title page, or the first page where there is none.
    Title,
    /// The table of contents, or the body where it has no page of its own.
    Contents,
    /// The page after the table of contents.
    AfterContents,
    /// The first page after the title page and a table of contents at the top.
    #[default]
    Body,
    /// This page of the body, counted from one.
    BodyPage(NonZeroU32),
}

impl StartAt {
    /// Reads a place by name, or a page of the body by its number.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidSetting::UnknownPlace`] for anything else, zero
    /// included.
    pub fn parse(value: &str) -> Result<Self, InvalidSetting> {
        match value {
            "cover" => Ok(Self::Cover),
            "title" => Ok(Self::Title),
            "toc" => Ok(Self::Contents),
            "after-toc" => Ok(Self::AfterContents),
            "body" => Ok(Self::Body),
            page => page
                .parse()
                .map(Self::BodyPage)
                .map_err(|_| InvalidSetting::UnknownPlace),
        }
    }
}

/// Something an author template can stand for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reference {
    Author,
    Email,
    Url,
}

/// A piece of an author template.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Piece {
    Text(String),
    Reference(Reference),
}

/// What a title page shows for one author: text with `{author}`, `{email}` and
/// `{url}` in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorTemplate(Vec<Piece>);

impl AuthorTemplate {
    /// Reads a template.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidSetting`] when it names something an author does not
    /// have, when it names nothing an author has, and when it makes a link,
    /// which nothing here can set yet.
    pub fn parse(template: &str) -> Result<Self, InvalidSetting> {
        let mut pieces = Vec::new();
        let mut text = String::new();
        let mut rest = template;

        while let Some((before, after)) = rest.split_once('{') {
            text.push_str(before);
            let Some((name, after)) = after.split_once('}') else {
                // Nothing is closed from here on.
                text.push('{');
                rest = after;
                break;
            };
            let reference = match name {
                "author" => Reference::Author,
                "email" => Reference::Email,
                "url" => Reference::Url,
                other => return Err(InvalidSetting::UnknownReference(other.to_owned())),
            };
            if after.starts_with('[') {
                return Err(InvalidSetting::Link);
            }
            if !text.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut text)));
            }
            pieces.push(Piece::Reference(reference));
            rest = after;
        }
        if pieces.is_empty() {
            return Err(InvalidSetting::NoReference);
        }

        text.push_str(rest);
        if !text.is_empty() {
            pieces.push(Piece::Text(text));
        }
        Ok(Self(pieces))
    }

    /// What the template says of `author`, or their name alone where it asks
    /// for something they do not have.
    fn apply(&self, author: &Author) -> InlineText {
        let mut nodes = Vec::new();
        for piece in &self.0 {
            match piece {
                Piece::Text(text) => nodes.push(InlineNode::text(text)),
                Piece::Reference(Reference::Author) => {
                    nodes.extend_from_slice(author.name().nodes());
                }
                Piece::Reference(reference) => match contact(author, *reference) {
                    Some(text) => nodes.push(InlineNode::text(text)),
                    None => return author.name().clone(),
                },
            }
        }
        InlineText::from_nodes(nodes)
    }
}

impl Default for AuthorTemplate {
    /// The author's name.
    fn default() -> Self {
        Self(vec![Piece::Reference(Reference::Author)])
    }
}

/// How an author can be reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contact {
    /// The document does not say.
    Unknown,
    /// By email.
    Email,
    /// At a web address.
    Url,
}

impl Contact {
    /// How `author` can be reached, which the source writes in one place
    /// whichever it is.
    #[must_use]
    pub fn of(author: &Author) -> Self {
        match author.email() {
            None => Self::Unknown,
            Some(email) if email.plain_text().contains('@') => Self::Email,
            Some(_) => Self::Url,
        }
    }
}

/// The author's email or URL, if there is one. An email has a URL too.
fn contact(author: &Author, reference: Reference) -> Option<String> {
    let written = author.email()?.plain_text();
    match (Contact::of(author), reference) {
        (Contact::Email, Reference::Url) => Some(format!("mailto:{written}")),
        // A URL is written where an email would be, so it answers to both.
        _ => Some(written),
    }
}

/// One setting, with the value it is to have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Setting {
    /// Which documents have a title page.
    TitlePage(TitlePage),
    /// Whether the title page names the authors.
    AuthorsShown(bool),
    /// What it shows for an author who can be reached this way.
    AuthorTemplate(Contact, AuthorTemplate),
    /// What stands between two authors.
    AuthorsDelimiter(InlineText),
    /// Whether the title page gives the revision.
    RevisionShown(bool),
    /// What stands between the revision's number and its date.
    RevisionDelimiter(InlineText),
    /// The page numbered one.
    PagesCountedFrom(StartAt),
    /// Whether pages carry a footer.
    FooterShown(bool),
    /// The first page to carry one.
    FooterFrom(StartAt),
}

/// Every setting a document is laid out by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSettings {
    title_page: TitlePage,
    authors_shown: bool,
    name_only: AuthorTemplate,
    with_email: AuthorTemplate,
    with_url: AuthorTemplate,
    authors_delimiter: InlineText,
    revision_shown: bool,
    revision_delimiter: InlineText,
    pages_counted_from: StartAt,
    footer_shown: bool,
    footer_from: StartAt,
}

impl Default for DocumentSettings {
    fn default() -> Self {
        Self {
            title_page: TitlePage::default(),
            authors_shown: true,
            name_only: AuthorTemplate::default(),
            with_email: AuthorTemplate::default(),
            with_url: AuthorTemplate::default(),
            authors_delimiter: InlineText::new(", "),
            revision_shown: true,
            revision_delimiter: InlineText::new(", "),
            pages_counted_from: StartAt::default(),
            footer_shown: true,
            footer_from: StartAt::default(),
        }
    }
}

impl DocumentSettings {
    /// The same settings with one of them changed.
    #[must_use]
    pub fn with(mut self, setting: Setting) -> Self {
        match setting {
            Setting::TitlePage(title_page) => self.title_page = title_page,
            Setting::AuthorsShown(shown) => self.authors_shown = shown,
            Setting::AuthorTemplate(Contact::Unknown, template) => self.name_only = template,
            Setting::AuthorTemplate(Contact::Email, template) => self.with_email = template,
            Setting::AuthorTemplate(Contact::Url, template) => self.with_url = template,
            Setting::AuthorsDelimiter(delimiter) => self.authors_delimiter = delimiter,
            Setting::RevisionShown(shown) => self.revision_shown = shown,
            Setting::RevisionDelimiter(delimiter) => self.revision_delimiter = delimiter,
            Setting::PagesCountedFrom(start) => self.pages_counted_from = start,
            Setting::FooterShown(shown) => self.footer_shown = shown,
            Setting::FooterFrom(start) => self.footer_from = start,
        }
        self
    }

    /// Which documents have a title page.
    #[must_use]
    pub const fn title_page(&self) -> TitlePage {
        self.title_page
    }

    /// What a title page shows for `authors`, if it names them and there are
    /// any.
    #[must_use]
    pub fn authors_line(&self, authors: &[Author]) -> Option<InlineText> {
        if !self.authors_shown || authors.is_empty() {
            return None;
        }

        let mut nodes = Vec::new();
        for author in authors {
            if !nodes.is_empty() {
                nodes.extend_from_slice(self.authors_delimiter.nodes());
            }
            let template = match Contact::of(author) {
                Contact::Unknown => &self.name_only,
                Contact::Email => &self.with_email,
                Contact::Url => &self.with_url,
            };
            nodes.extend_from_slice(template.apply(author).nodes());
        }
        Some(InlineText::from_nodes(nodes))
    }

    /// What stands between the revision's number and its date, if a title page
    /// gives the revision at all.
    #[must_use]
    pub const fn revision_delimiter(&self) -> Option<&InlineText> {
        if self.revision_shown {
            Some(&self.revision_delimiter)
        } else {
            None
        }
    }

    /// The page numbered one.
    #[must_use]
    pub const fn pages_counted_from(&self) -> StartAt {
        self.pages_counted_from
    }

    /// The first page to carry a footer, if any does.
    #[must_use]
    pub const fn footer_from(&self) -> Option<StartAt> {
        if self.footer_shown {
            Some(self.footer_from)
        } else {
            None
        }
    }
}

/// Why a setting's value was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvalidSetting {
    /// It names no place in a document.
    UnknownPlace,
    /// A template names something that is not known of an author.
    UnknownReference(String),
    /// A template says the same of every author.
    NoReference,
    /// A template makes a link.
    Link,
}

impl fmt::Display for InvalidSetting {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPlace => f.write_str(
                "expected cover, title, toc, after-toc, body, or a page of the body counted \
                 from 1",
            ),
            Self::UnknownReference(name) => write!(
                f,
                "{name:?} is not known of an author, only author, email and url"
            ),
            Self::NoReference => {
                f.write_str("names nothing of the author; write {author}, {email} or {url}")
            }
            Self::Link => f.write_str("links are not supported yet"),
        }
    }
}

impl Error for InvalidSetting {}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> InlineText {
        InlineText::new(value)
    }

    fn authors() -> [Author; 3] {
        [
            Author::new(text("Ann")),
            Author::new(text("Bob")).with_email(text("bob@example.org")),
            Author::new(text("Cy")).with_email(text("https://cy.example")),
        ]
    }

    /// The line a title page has for the three authors under `template`.
    fn line(template: &str) -> String {
        let template = AuthorTemplate::parse(template).unwrap();
        [Contact::Unknown, Contact::Email, Contact::Url]
            .into_iter()
            .fold(DocumentSettings::default(), |settings, contact| {
                settings.with(Setting::AuthorTemplate(contact, template.clone()))
            })
            .authors_line(&authors())
            .unwrap()
            .plain_text()
    }

    #[test]
    fn a_title_page_names_the_authors_and_nothing_more() {
        let settings = DocumentSettings::default();

        assert_eq!(
            settings.authors_line(&authors()).unwrap().plain_text(),
            "Ann, Bob, Cy"
        );
        assert_eq!(settings.authors_line(&[]), None);
        assert_eq!(
            settings
                .with(Setting::AuthorsShown(false))
                .authors_line(&authors()),
            None
        );
    }

    #[test]
    fn the_defaults_are_asciidoctor_pdf_s() {
        let settings = DocumentSettings::default();

        assert_eq!(settings.title_page(), TitlePage::ForBooks);
        assert_eq!(settings.revision_delimiter(), Some(&text(", ")));
        assert_eq!(settings.pages_counted_from(), StartAt::Body);
        assert_eq!(settings.footer_from(), Some(StartAt::Body));
    }

    #[test]
    fn each_author_is_shown_by_the_template_for_how_they_can_be_reached() {
        let template = |value| AuthorTemplate::parse(value).unwrap();
        let settings = DocumentSettings::default()
            .with(Setting::AuthorTemplate(
                Contact::Unknown,
                template("{author} (of no address)"),
            ))
            .with(Setting::AuthorTemplate(
                Contact::Email,
                template("{author} <{email}>"),
            ))
            .with(Setting::AuthorTemplate(
                Contact::Url,
                template("{author}: {url}"),
            ))
            .with(Setting::AuthorsDelimiter(text(" / ")));

        assert_eq!(
            settings.authors_line(&authors()).unwrap().plain_text(),
            "Ann (of no address) / Bob <bob@example.org> / Cy: https://cy.example"
        );
    }

    #[test]
    fn an_author_without_what_a_template_asks_for_is_shown_by_name() {
        assert_eq!(
            line("{author} <{email}>"),
            "Ann, Bob <bob@example.org>, Cy <https://cy.example>"
        );
        assert_eq!(
            line("{url}"),
            "Ann, mailto:bob@example.org, https://cy.example"
        );
    }

    #[test]
    fn a_brace_that_closes_nothing_is_text() {
        assert_eq!(line("{author} } {"), "Ann } {, Bob } {, Cy } {");
        assert_eq!(line("{author} {a{b"), "Ann {a{b, Bob {a{b, Cy {a{b");
    }

    #[test]
    fn braces_that_never_close_are_read_once() {
        // Looked for again from each of them, the end is a long way off.
        let braces = "{".repeat(1_000_000);

        assert_eq!(
            line(&format!("{{author}}{braces}")).len(),
            "Ann, Bob, Cy".len() + 3 * braces.len()
        );
    }

    #[test]
    fn a_template_that_cannot_be_followed_is_refused() {
        for (template, refusal) in [
            ("{name}", InvalidSetting::UnknownReference("name".into())),
            (
                "{author} {}",
                InvalidSetting::UnknownReference(String::new()),
            ),
            ("Ann Author", InvalidSetting::NoReference),
            ("", InvalidSetting::NoReference),
            ("{url}[{author}]", InvalidSetting::Link),
            ("mailto:{email}[{author}]", InvalidSetting::Link),
        ] {
            assert_eq!(
                AuthorTemplate::parse(template),
                Err(refusal),
                "{template:?}"
            );
        }
    }

    #[test]
    fn a_place_is_a_name_or_a_page_of_the_body() {
        for (value, place) in [
            ("cover", StartAt::Cover),
            ("title", StartAt::Title),
            ("toc", StartAt::Contents),
            ("after-toc", StartAt::AfterContents),
            ("body", StartAt::Body),
            ("3", StartAt::BodyPage(NonZeroU32::new(3).unwrap())),
        ] {
            assert_eq!(StartAt::parse(value), Ok(place));
        }
        for value in ["", "0", "-1", "Body", "end", "1.5", "99999999999"] {
            assert_eq!(
                StartAt::parse(value),
                Err(InvalidSetting::UnknownPlace),
                "{value:?}"
            );
        }
    }

    #[test]
    fn what_is_not_shown_has_no_setting_to_ask_for() {
        let settings = DocumentSettings::default()
            .with(Setting::RevisionShown(false))
            .with(Setting::FooterShown(false));

        assert_eq!(settings.revision_delimiter(), None);
        assert_eq!(settings.footer_from(), None);
    }

    #[test]
    fn a_setting_changed_again_has_the_later_value() {
        let settings = DocumentSettings::default()
            .with(Setting::TitlePage(TitlePage::Never))
            .with(Setting::TitlePage(TitlePage::Always))
            .with(Setting::PagesCountedFrom(StartAt::Title))
            .with(Setting::FooterFrom(StartAt::Contents))
            .with(Setting::RevisionDelimiter(text("; ")));

        assert_eq!(settings.title_page(), TitlePage::Always);
        assert_eq!(settings.pages_counted_from(), StartAt::Title);
        assert_eq!(settings.footer_from(), Some(StartAt::Contents));
        assert_eq!(settings.revision_delimiter(), Some(&text("; ")));
    }

    #[test]
    fn each_refusal_says_what_was_wrong() {
        for (refusal, word) in [
            (InvalidSetting::UnknownPlace, "after-toc"),
            (InvalidSetting::UnknownReference("x".into()), "\"x\""),
            (InvalidSetting::NoReference, "{author}"),
            (InvalidSetting::Link, "link"),
        ] {
            assert!(refusal.to_string().contains(word), "got: {refusal}");
        }
    }
}
