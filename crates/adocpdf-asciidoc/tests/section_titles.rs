//! A section title divided in two, and the heading a book's preamble may have.
//!
//! Each was checked by rendering the same source with asciidoctor-pdf 2.3.24.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, InlineNode, InlineText, Section};
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome};

fn parse(source: &str) -> ParseOutcome {
    AsciidocParser::new()
        .parse(source, "book.adoc", Date::new(2026, 8, 16).unwrap())
        .expect("the source parses")
}

fn skipped(source: &str) -> Vec<(String, u32)> {
    parse(source)
        .skipped
        .into_iter()
        .map(|skipped| (skipped.construct, skipped.location.line))
        .collect()
}

/// The sections at the top of the document, or the parts as their titles.
fn sections(source: &str) -> Vec<Section> {
    parse(source)
        .document
        .body()
        .iter()
        .filter_map(|block| match block {
            Block::Section(section) => Some(section.clone()),
            _ => None,
        })
        .collect()
}

/// Each section's title, its subtitle after a `/`.
fn titles(source: &str) -> Vec<String> {
    sections(source)
        .iter()
        .map(|section| {
            let title = section.title();
            title.subtitle().map_or_else(
                || title.whole().plain_text(),
                |subtitle| format!("{}/{subtitle}", title.main()),
            )
        })
        .collect()
}

#[test]
fn a_section_title_is_divided_only_where_a_separator_is_named() {
    let source = "= T\n\n== A: One\n\n\
                  [separator=|]\n== B: x| Two\n\n\
                  :title-separator: ;\n\n== C: y; Three\n\n\
                  [separator=:]\n== D: z; Four\n\n\
                  :title-separator!:\n\n== E; Five\n";

    assert_eq!(
        titles(source),
        ["A: One", "B: x/Two", "C: y/Three", "D/z; Four", "E; Five"]
    );
    assert!(skipped(source).is_empty());
}

#[test]
fn an_abstract_in_an_article_keeps_its_title_whole() {
    let source = "= T\n:title-separator: |\n\n[abstract]\n== One | Two\n\nText.\n\n\
                  == Three | Four\n\nMore.\n";

    assert_eq!(titles(source), ["One | Two", "Three /Four"]);
    let of_a_book = source.replacen("\n\n", "\n:doctype: book\n\n", 1);
    assert_eq!(titles(&of_a_book), ["One /Two", "Three /Four"]);
}

#[test]
fn a_divided_section_title_keeps_its_formatting_and_is_kept_whole() {
    let section = &sections("= T\n:title-separator: :\n\n== A *b*: C: _d_\n")[0];

    assert_eq!(section.heading().plain_text(), "A b: C: d");
    assert_eq!(section.title().main().plain_text(), "A b: C");
    assert!(matches!(
        section.title().subtitle().unwrap().nodes(),
        [InlineNode::Styled { .. }]
    ));
}

#[test]
fn a_separator_inside_a_span_divides_a_section_title() {
    assert_eq!(
        titles("= T\n:title-separator: :\n\n== A *b: c* d\n"),
        ["A b/c d"]
    );
}

#[test]
fn a_part_title_is_divided_too() {
    let outcome = parse("= T\n:doctype: book\n:title-separator: :\n\n= P: Q\n\n== One\n\nx\n");
    let Block::Part(part) = &outcome.document.body()[0] else {
        panic!("expected a part");
    };

    assert_eq!(
        part.title().subtitle().map(InlineText::plain_text),
        Some("Q".to_owned())
    );
}

const BOOK: &str = "= T\n:doctype: book\n:sectnums: all\n:preface-title: Fore &amp; word\n";

#[test]
fn a_book_s_preamble_is_a_chapter_under_its_preface_title() {
    let source = format!("{BOOK}\nBefore.\n\nMore.\n\n== One\n\nText.\n");
    let sections = sections(&source);

    assert_eq!(titles(&source), ["Fore & word", "One"]);
    assert_eq!(sections[0].level().get(), 1);
    assert_eq!(sections[0].body().len(), 2);
    assert!(sections[0].number().is_none(), "even where every one is");
    assert!(sections[0].signifier().is_none());
    assert_eq!(sections[1].number().unwrap().to_string(), "1.");
    assert!(skipped(&source).is_empty());
}

#[test]
fn a_preface_holds_everything_before_the_first_section() {
    let source = format!("{BOOK}\nBefore.\n\n[discrete]\n== Aside\n\nMore.\n\n== One\n");

    assert_eq!(titles(&source), ["Fore & word", "One"]);
    assert_eq!(sections(&source)[0].body().len(), 3);

    let untitled = source.replacen("= T\n", "", 1);
    assert_eq!(titles(&untitled), ["Fore & word", "One"]);
}

#[test]
fn a_preface_before_a_part_is_beside_the_parts() {
    for (next, beside) in [("= P\n\n== One\n", true), ("[appendix]\n= A\n", false)] {
        let outcome = parse(&format!("{BOOK}\nBefore.\n\n{next}"));
        match &outcome.document.body()[0] {
            Block::Part(part) => {
                assert!(beside, "{next:?}");
                assert_eq!(part.heading().plain_text(), "Fore & word");
                assert!(part.number().is_none() && part.signifier().is_none());
                assert_eq!(part.body().len(), 1);
            }
            Block::Section(_) => assert!(!beside, "{next:?}"),
            other => panic!("expected the preface, got {other:?}"),
        }
    }
}

#[test]
fn a_preface_leaves_no_place_for_contents_after_the_preamble() {
    let source = format!("{BOOK}:toc: preamble\n\nBefore.\n\n== One\n\nText.\n");

    assert_eq!(skipped(&source), [("table of contents".to_owned(), 5)]);
}

#[test]
fn a_preface_title_that_heads_nothing_is_reported() {
    let unused = [(r#"attribute "preface-title""#.to_owned(), 4)];

    // An abstract, whose style is reported as well, no preamble, and an article.
    let with_abstract = format!("{BOOK}\n[abstract]\nBefore.\n\n== One\n\nText.\n");
    let style = (r#"block style "abstract""#.to_owned(), 6);
    assert_eq!(skipped(&with_abstract), [style, unused[0].clone()]);
    assert_eq!(skipped(&format!("{BOOK}\n== One\n\nText.\n")), unused);
    let article = BOOK.replace("book", "article");
    let outcome = parse(&format!("{article}\nBefore.\n\n== One\n\nText.\n"));
    assert_eq!(outcome.skipped.len(), 1, "got {:?}", outcome.skipped);
    assert!(matches!(outcome.document.body()[0], Block::Paragraph(_)));
}
