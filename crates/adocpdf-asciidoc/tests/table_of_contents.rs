//! Where a table of contents goes and what it is asked to list, checked
//! against where asciidoctor-pdf 2.3.28 puts one.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, ContentsDepth, TableOfContents};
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

/// Every block in document order by what it is, the headings by their text.
fn shape(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    collect(parse(source).document.body(), &mut found);
    found
}

fn collect(blocks: &[Block], found: &mut Vec<String>) {
    for block in blocks {
        match block {
            Block::Contents(_) => found.push("CONTENTS".to_owned()),
            Block::Part(part) => {
                found.push(part.heading().plain_text());
                collect(part.body(), found);
            }
            Block::Section(section) => {
                found.push(section.heading().plain_text());
                collect(section.body(), found);
            }
            Block::Container(container) => {
                found.push("container".to_owned());
                collect(container.body(), found);
            }
            Block::Paragraph(paragraph) => found.push(paragraph.text().plain_text()),
            other => found.push(format!("{other:?}")),
        }
    }
}

/// The table of contents set at the top of a document with `attributes`.
fn contents(attributes: &str, body: &str) -> TableOfContents {
    let source = format!("= T\n:toc:\n{attributes}\n{body}");
    match &parse(&source).document.body()[0] {
        Block::Contents(contents) => contents.clone(),
        other => panic!("expected a table of contents, got {other:?}"),
    }
}

fn skipped(source: &str) -> Vec<(String, u32)> {
    parse(source)
        .skipped
        .into_iter()
        .map(|skipped| (skipped.construct, skipped.location.line))
        .collect()
}

fn missing_at(line: u32) -> (String, u32) {
    ("table of contents".to_owned(), line)
}

#[test]
fn one_is_set_at_the_top_by_default_and_for_every_side_column() {
    for mode in ["", " auto", " left", " right", " top", " bottom"] {
        let source = format!("= T\n:toc:{mode}\n\nOpening.\n\n== a\n");

        assert_eq!(
            shape(&source),
            ["CONTENTS", "Opening.", "a"],
            "for {mode:?}"
        );
        assert_eq!(skipped(&source), [], "for {mode:?}");
    }
}

#[test]
fn one_asked_for_at_the_preamble_follows_it() {
    let source = "= T\n:toc: preamble\n\nOpening.\n\nMore.\n\n== a\n";

    assert_eq!(shape(source), ["Opening.", "More.", "CONTENTS", "a"]);
    assert_eq!(skipped(source), []);
}

#[test]
fn a_discrete_heading_does_not_end_the_preamble() {
    for title in ["= T\n", "= T\n:doctype: book\n"] {
        let source =
            format!("{title}:toc: preamble\n\nOne.\n\n[discrete]\n== Two\n\nThree.\n\n== a\n");
        let found = shape(&source);

        assert_eq!(found.len(), 5);
        assert_eq!(found[0], "One.");
        assert_eq!(found[2..], ["Three.", "CONTENTS", "a"]);
        assert_eq!(skipped(&source), []);
    }
}

#[test]
fn a_book_without_a_title_has_a_preamble_unless_it_opens_with_an_abstract() {
    let source =
        |entry: &str, style: &str| format!("{entry}:toc: preamble\n\n{style}Opening.\n\n== a\n");
    let book = source(":doctype: book\n", "");
    assert_eq!(shape(&book), ["Opening.", "CONTENTS", "a"]);
    assert_eq!(skipped(&book), []);

    assert_eq!(shape(&source("", "")), ["Opening.", "a"]);
    assert_eq!(skipped(&source("", "")), [missing_at(1)]);
    let opened_by_abstract = source(":doctype: book\n", "[abstract]\n");
    assert!(skipped(&opened_by_abstract).contains(&missing_at(2)));
}

#[test]
fn only_one_the_document_sets_at_the_top_is_before_the_body() {
    let before_body = |source: &str| match &parse(source).document.body()[0] {
        Block::Contents(contents) => contents.is_before_body(),
        other => panic!("expected a table of contents, got {other:?}"),
    };

    assert!(before_body("= T\n:toc:\n\n== a\n"));
    assert!(!before_body("= T\n:toc: macro\n\ntoc::[]\n\n== a\n"));
}

#[test]
fn one_asked_for_at_a_preamble_that_is_not_there_is_reported() {
    let source = "= T\n:toc: preamble\n\n== a\n";

    assert_eq!(shape(source), ["a"]);
    assert_eq!(skipped(source), [missing_at(2)]);
}

#[test]
fn one_placed_by_macro_is_set_where_the_macro_is() {
    let source = "= T\n:toc: macro\n\nOpening.\n\n== a\n\nText.\n\ntoc::[]\n\n== b\n";
    assert_eq!(shape(source), ["Opening.", "a", "Text.", "CONTENTS", "b"]);
    assert_eq!(skipped(source), []);

    let nested = "= T\n:toc: macro\n\n****\ntoc::[]\n****\n\n== a\n";
    assert_eq!(shape(nested), ["container", "CONTENTS", "a"]);
}

#[test]
fn only_the_first_macro_is_honoured() {
    let source = "= T\n:toc: macro\n\ntoc::[]\n\n== a\n\ntoc::[]\n";

    assert_eq!(shape(source), ["CONTENTS", "a"]);
    assert_eq!(skipped(source), [missing_at(8)]);
}

#[test]
fn a_macro_the_document_did_not_ask_for_is_reported() {
    for (attribute, line) in [("", 5), (":toc!:\n", 6)] {
        let source = format!("= T\n{attribute}\n== a\n\ntoc::[]\n");
        assert_eq!(shape(&source), ["a"]);
        assert_eq!(skipped(&source), [missing_at(line)]);
    }

    let automatic = "= T\n:toc:\n\n== a\n\ntoc::[]\n";
    assert_eq!(shape(automatic), ["CONTENTS", "a"]);
    assert_eq!(skipped(automatic), [missing_at(6)]);
}

#[test]
fn a_macro_that_never_comes_is_reported() {
    assert_eq!(skipped("= T\n:toc: macro\n\n== a\n"), [missing_at(2)]);
}

#[test]
fn what_a_macro_says_about_its_table_is_reported() {
    let source = "= T\n:toc: macro\n\n.Here\ntoc::[levels=1]\n\n== a\n";

    assert_eq!(shape(source), ["CONTENTS", "a"]);
    let constructs: Vec<String> = parse(source)
        .skipped
        .into_iter()
        .map(|skipped| skipped.construct)
        .collect();
    assert_eq!(constructs, [r#"title "Here""#, r#"attribute "levels=1""#]);
}

#[test]
fn a_document_with_no_sections_has_nothing_to_list() {
    for (source, line) in [
        ("= T\n:toc:\n\nText.\n", 2),
        ("= T\n:toc:\n\n[discrete]\n== a\n\nText.\n", 2),
        ("= T\n:toc: macro\n\nText.\n\ntoc::[]\n", 6),
    ] {
        assert!(!shape(source).contains(&"CONTENTS".to_owned()));
        assert_eq!(skipped(source), [missing_at(line)], "once, for {source:?}");
    }
}

#[test]
fn none_is_set_unless_the_document_asks() {
    assert_eq!(shape("= T\n\n== a\n"), ["a"]);
    assert_eq!(shape("= T\n:toc!:\n\n== a\n"), ["a"]);
    assert_eq!(skipped("= T\n:toc!:\n\n== a\n"), []);
}

#[test]
fn the_document_chooses_the_title() {
    for (attributes, title) in [
        ("", Some("Table of Contents")),
        (":toc-title: Contents & more\n", Some("Contents & more")),
        (":toc-title:\n", None),
        (":toc-title!:\n", None),
    ] {
        assert_eq!(
            contents(attributes, "== a\n")
                .title()
                .map(adocpdf_core::document::InlineText::plain_text)
                .as_deref(),
            title,
            "for {attributes:?}"
        );
    }
}

#[test]
fn the_document_chooses_the_depth() {
    let depth = |levels: &str, doctype: &str, body: &str| {
        contents(
            &format!(":toclevels: {levels}\n:doctype: {doctype}\n"),
            body,
        )
        .depth()
    };
    let expected = |depth| ContentsDepth::new(depth).unwrap();

    assert_eq!(contents("", "== a\n").depth(), expected(2));
    for (levels, listed) in [("1", 1), ("3", 3), ("9", 5), ("0", 1), ("-1", 1)] {
        assert_eq!(
            depth(levels, "article", "== a\n"),
            expected(listed),
            "for {levels:?}"
        );
    }

    let parts = "= p\n\n== a\n";
    assert_eq!(depth("0", "book", parts), expected(0), "the parts alone");
    assert_eq!(depth("0", "book", "== a\n"), expected(1), "with no parts");
    assert_eq!(depth("0", "article", parts), expected(1));
}
