//! What a document's header decides for itself instead of its theme, and what
//! it asks for in a way that decides nothing.
//!
//! The attributes are Asciidoctor PDF's where it has one, and its theme keys
//! where it has only those.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::num::NonZeroU32;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::InlineText;
use adocpdf_core::settings::{AuthorTemplate, Contact, Setting, StartAt, TitlePage};
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome};

fn parse(source: &str) -> ParseOutcome {
    AsciidocParser::new()
        .parse(
            source,
            "book.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses")
}

/// The settings a header of `entries` makes, none of it reported.
fn settings(entries: &str) -> Vec<Setting> {
    let outcome = parse(&format!("= T\n{entries}\n\nBody.\n"));
    assert!(
        outcome.skipped.is_empty(),
        "{entries:?} reported {:?}",
        outcome.skipped
    );
    outcome.document.settings().to_vec()
}

/// What a header of `entries` is reported for, having made no setting.
fn refused(entries: &str) -> Vec<(String, u32)> {
    let outcome = parse(&format!("= T\n{entries}\n\nBody.\n"));
    assert!(
        outcome.document.settings().is_empty(),
        "{entries:?} set {:?}",
        outcome.document.settings()
    );
    outcome
        .skipped
        .into_iter()
        .map(|skipped| (skipped.construct, skipped.location.line))
        .collect()
}

fn text(value: &str) -> InlineText {
    InlineText::new(value)
}

fn template(value: &str) -> AuthorTemplate {
    AuthorTemplate::parse(value).unwrap()
}

#[test]
fn a_header_that_says_nothing_leaves_every_setting_to_the_theme() {
    assert!(settings(":sectnums:").is_empty());
    assert!(settings(":page-numbering-start-at!:\n:title-page-authors-content!:").is_empty());
}

#[test]
fn each_attribute_makes_its_setting() {
    let page = |number| StartAt::BodyPage(NonZeroU32::new(number).unwrap());
    for (entry, expected) in [
        (":title-page:", Setting::TitlePage(TitlePage::Always)),
        (":title-page: @", Setting::TitlePage(TitlePage::Always)),
        (":title-page: false", Setting::TitlePage(TitlePage::Never)),
        (":title-page!:", Setting::TitlePage(TitlePage::ForBooks)),
        (
            ":title-page-authors-content-name-only: by \\{author}",
            Setting::AuthorTemplate(Contact::Unknown, template("by {author}")),
        ),
        (
            ":title-page-authors-content-with-email: \\{email}",
            Setting::AuthorTemplate(Contact::Email, template("{email}")),
        ),
        (
            ":title-page-authors-content-with-url: \\{url}",
            Setting::AuthorTemplate(Contact::Url, template("{url}")),
        ),
        (
            ":title-page-authors-delimiter: &#32;&#183;&#32;",
            Setting::AuthorsDelimiter(text(" \u{b7} ")),
        ),
        (
            ":title-page-authors-display: none",
            Setting::AuthorsShown(false),
        ),
        (
            ":title-page-authors-display: block",
            Setting::AuthorsShown(true),
        ),
        (
            ":title-page-revision-delimiter: /",
            Setting::RevisionDelimiter(text("/")),
        ),
        (
            ":title-page-revision-display: none",
            Setting::RevisionShown(false),
        ),
        (
            ":page-numbering-start-at: after-toc",
            Setting::PagesCountedFrom(StartAt::AfterContents),
        ),
        (
            ":page-numbering-start-at: 3",
            Setting::PagesCountedFrom(page(3)),
        ),
        (
            ":Running-Content-Start-At: toc",
            Setting::FooterFrom(StartAt::Contents),
        ),
        (":nofooter:", Setting::FooterShown(false)),
        (":nofooter!:", Setting::FooterShown(true)),
        (":pagenums!:", Setting::FooterShown(false)),
    ] {
        assert_eq!(settings(entry), [expected], "{entry}");
    }
}

#[test]
fn a_template_for_one_kind_of_author_wins_over_the_one_for_all() {
    assert_eq!(
        settings(
            ":title-page-authors-content-with-email: \\{email}\n\
             :title-page-authors-content: \\{author}!"
        ),
        [
            Setting::AuthorTemplate(Contact::Unknown, template("{author}!")),
            Setting::AuthorTemplate(Contact::Email, template("{author}!")),
            Setting::AuthorTemplate(Contact::Url, template("{author}!")),
            Setting::AuthorTemplate(Contact::Email, template("{email}")),
        ]
    );
}

#[test]
fn a_value_that_means_nothing_is_reported_where_it_is_written() {
    for (name, value, reason) in [
        (
            "page-numbering-start-at",
            "nowhere",
            "expected cover, title, toc, after-toc, body, or a page of the body counted from 1",
        ),
        (
            "running-content-start-at",
            "0",
            "expected cover, title, toc, after-toc, body, or a page of the body counted from 1",
        ),
        (
            "title-page-authors-display",
            "maybe",
            "expected block or none",
        ),
        (
            "title-page-authors-content",
            "{author} {phone}",
            "\"phone\" is not known of an author, only author, email and url",
        ),
        (
            "title-page-authors-content-with-url",
            "{url}[{author}]",
            "links are not supported yet",
        ),
    ] {
        let written = value.replace('{', "\\{");
        assert_eq!(
            refused(&format!(":sectnums:\n:{name}: {written}")),
            [(
                format!("attribute {name:?} with value {value:?} ({reason})"),
                3
            )]
        );
    }
}

#[test]
fn a_template_the_language_has_already_filled_in_is_reported() {
    // Unescaped, `{author}` is the first author by the time it is read here.
    let outcome = parse("= T\nAnn Author\n:title-page-authors-content: {author}\n\nBody.\n");

    assert_eq!(
        outcome.skipped[0].construct,
        "attribute \"title-page-authors-content\" with value \"Ann Author\" \
         (names nothing of the author; write {author}, {email} or {url})"
    );
}

#[test]
fn a_book_that_unsets_its_title_page_is_told_it_still_has_one() {
    assert_eq!(
        refused(":doctype: book\n:title-page!:"),
        [(r#"attribute "title-page" unset in a book"#.to_owned(), 3)]
    );
}

#[test]
fn the_last_word_on_showing_the_title_counts() {
    let shown = |entries: &str| {
        let outcome = parse(&format!("= T\nAnn Author\n{entries}\n\nBody.\n"));
        assert!(outcome.skipped.is_empty(), "got {:?}", outcome.skipped);
        assert_eq!(outcome.document.body().len(), 1);
        outcome.document.title().is_some()
    };

    assert!(!shown(":notitle:"));
    assert!(!shown(":showtitle!:"));
    assert!(!shown(":showtitle:\n:notitle:"));
    assert!(shown(":notitle:\n:showtitle:"));
    assert!(shown(":notitle!:"));
    assert!(shown(":sectnums:"));
}

#[test]
fn a_setting_made_after_the_header_is_reported() {
    for name in [
        "notitle",
        "page-numbering-start-at",
        "title-page",
        "title-page-authors-display",
    ] {
        let outcome = parse(&format!("= T\n\nBody.\n\n:{name}: none\n"));
        assert!(outcome.document.settings().is_empty());
        assert!(outcome.document.title().is_some());
        assert_eq!(
            outcome.skipped[0].construct,
            format!("attribute {name:?} after the header")
        );
    }
}

#[test]
fn the_footer_is_settled_where_the_document_ends() {
    let shown = |source: &str| {
        let outcome = parse(source);
        assert!(outcome.skipped.is_empty(), "got {:?}", outcome.skipped);
        outcome
            .document
            .settings()
            .iter()
            .find_map(|setting| match setting {
                Setting::FooterShown(shown) => Some(*shown),
                _ => None,
            })
    };

    assert_eq!(shown("= T\n\na\n\n:nofooter:\n\nb\n"), Some(false));
    assert_eq!(shown("= T\n\na\n\n:pagenums!:\n\nb\n"), Some(false));
    assert_eq!(
        shown("= T\n:nofooter:\n\na\n\n:nofooter!:\n\nb\n"),
        Some(true)
    );
    assert_eq!(shown("= T\n:pagenums!:\n\na\n\n:pagenums:\n\nb\n"), None);
    assert_eq!(
        shown("= T\n\n:nofooter:\n\n== A\n\na\n\n:nofooter!:\n\n== B\n\nb\n"),
        Some(true)
    );
}
