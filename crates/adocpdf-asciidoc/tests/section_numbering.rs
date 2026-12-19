//! Section numbers, checked against what Asciidoctor PDF prints.
//!
//! Every expected heading here was produced by running the same source through
//! `Section#numbered_title` in asciidoctor-pdf 2.3.28, except where a comment
//! says the two differ on purpose.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, InlineText};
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

/// Every section heading in document order, with what comes before its title.
fn headings(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    collect(parse(source).document.body(), &mut found);
    found
}

fn collect(blocks: &[Block], found: &mut Vec<String>) {
    for block in blocks {
        let Block::Section(section) = block else {
            continue;
        };
        let number = section.number().map(ToString::to_string);
        let caption = section.caption().map(InlineText::plain_text);
        assert!(
            number.is_none() || caption.is_none(),
            "a heading has a number or a caption, never both"
        );

        let title = section.heading().plain_text();
        found.push(match number.or(caption) {
            Some(before) => format!("{before} {title}"),
            None => title,
        });
        collect(section.body(), found);
    }
}

fn skipped(source: &str) -> Vec<String> {
    parse(source)
        .skipped
        .into_iter()
        .map(|skipped| skipped.construct)
        .collect()
}

#[test]
fn nested_sections_carry_hierarchical_numbers() {
    assert_eq!(
        headings("= T\n:sectnums:\n\n== a\n\n=== b\n\n==== c\n\n=== d\n\n== e\n\n=== f\n"),
        ["1. a", "1.1. b", "1.1.1. c", "1.2. d", "2. e", "2.1. f"]
    );
}

#[test]
fn no_heading_is_numbered_unless_the_document_asks() {
    assert_eq!(headings("= T\n\n== a\n\n=== b\n"), ["a", "b"]);
}

#[test]
fn numbering_stops_at_the_depth_the_document_sets() {
    assert_eq!(
        headings("= T\n:sectnums:\n:sectnumlevels: 1\n\n== a\n\n=== b\n\n== c\n"),
        ["1. a", "b", "2. c"]
    );
    assert_eq!(
        headings("= T\n:sectnums:\n\n== a\n\n=== b\n\n==== c\n\n===== d\n"),
        ["1. a", "1.1. b", "1.1.1. c", "d"],
        "three levels deep unless the document says otherwise"
    );
}

#[test]
fn the_depth_of_the_numbers_may_change_part_way() {
    let body = "== a\n\n=== b\n\n:sectnumlevels: 3\n\n=== c\n\n== d\n\n=== e\n\n\
                :sectnumlevels!:\n\n==== f\n\n:sectnumlevels: 1\n\n=== g\n";
    let source = |entries: &str| format!("= T\n:sectnums:\n:sectnumlevels: 1\n{entries}\n{body}");

    // A number that is not shown is counted all the same.
    assert_eq!(
        headings(&source("")),
        ["1. a", "b", "1.2. c", "2. d", "2.1. e", "2.1.1. f", "g"]
    );
    // The contents settles it for the headings it lists.
    assert_eq!(
        headings(&source(":toc:\n")),
        ["1. a", "b", "c", "2. d", "e", "2.1.1. f", "g"]
    );
}

#[test]
fn a_depth_that_begins_with_no_number_shows_none() {
    for (levels, expected) in [
        (" 2x", ["1. a", "1.1. b", "c"]),
        (" x", ["a", "b", "c"]),
        ("", ["a", "b", "c"]),
        (" 0", ["a", "b", "c"]),
    ] {
        let source =
            format!("= T\n:sectnums:\n:sectnumlevels:{levels}\n\n== a\n\n=== b\n\n==== c\n");
        assert_eq!(headings(&source), expected, "{levels:?}");
    }
}

#[test]
fn numbering_can_be_switched_part_way() {
    assert_eq!(
        headings(
            "= T\n:sectnums:\n\n== a\n\n:sectnums!:\n\n== b\n\n=== c\n\n\
             :sectnums:\n\n== d\n\n=== e\n"
        ),
        ["1. a", "b", "c", "2. d", "2.1. e"]
    );
}

#[test]
fn a_number_under_an_unnumbered_section_begins_at_itself() {
    // Asciidoctor prints `.1. b`, an empty parent number and its stop. A
    // number with nothing in front of its first stop is not worth copying.
    assert_eq!(
        headings("= T\n\n== a\n\n:sectnums:\n\n=== b\n"),
        ["a", "1. b"]
    );
}

#[test]
fn a_skipped_level_is_not_filled_in() {
    assert_eq!(
        headings("= T\n:sectnums:\n\n== a\n\n==== b\n"),
        ["1. a", "1.1. b"]
    );
}

#[test]
fn a_discrete_heading_takes_no_number() {
    assert_eq!(
        headings("= T\n:sectnums:\n\n== a\n\n[discrete]\n== aside\n\nText.\n\n== b\n"),
        ["1. a", "2. b"]
    );
}

#[test]
fn a_special_section_is_unnumbered_and_consumes_nothing() {
    assert_eq!(
        headings("= T\n:sectnums:\n\n== a\n\n[glossary]\n== g\n\n== b\n"),
        ["1. a", "g", "2. b"]
    );
    assert_eq!(
        headings("= T\n:sectnums:\n\n[preface]\n== p\n\n=== inside\n\n== a\n"),
        ["p", "inside", "1. a"]
    );
}

#[test]
fn numbering_everything_numbers_special_sections() {
    assert_eq!(
        headings("= T\n:sectnums: all\n\n== a\n\n[glossary]\n== g\n\n== b\n"),
        ["1. a", "2. g", "3. b"]
    );
}

#[test]
fn numbering_everything_can_be_switched_part_way() {
    assert_eq!(
        headings(
            "= T\n:numbered:\n\n[glossary]\n== g\n\n:sectnums: all\n\n\
             [glossary]\n== h\n\n== a\n"
        ),
        ["g", "1. h", "2. a"]
    );
}

#[test]
fn a_manual_page_s_name_and_synopsis_are_unnumbered() {
    assert_eq!(
        headings(
            "= cmd(1)\nAnn\n:doctype: manpage\n:sectnums:\n\n== Name\n\ncmd - does it\n\n\
             == Synopsis\n\ncmd\n\n== Options\n\nNone.\n"
        ),
        ["Name", "Synopsis", "1. Options"]
    );
}

#[test]
fn an_abstract_is_a_numbered_chapter_in_a_book() {
    assert_eq!(
        headings("= T\n:doctype: book\n:sectnums:\n\n[abstract]\n== a\n\n== b\n"),
        ["1. a", "2. b"]
    );
    assert_eq!(
        headings("= T\n:sectnums:\n\n[abstract]\n== a\n\n== b\n"),
        ["a", "1. b"]
    );
}

#[test]
fn an_abstract_in_an_article_is_counted_but_shows_no_number() {
    assert_eq!(
        headings("= T\n:sectnums: all\n\n[abstract]\n== a\n\n=== b\n\n== c\n"),
        ["a", "1.1. b", "2. c"]
    );
}

#[test]
fn only_an_article_s_abstract_is_kept_out_of_the_contents() {
    let listed = |doctype: &str| {
        let source = format!("= T\n:doctype: {doctype}\n\n[abstract]\n== a\n\n== b\n");
        parse(&source)
            .document
            .body()
            .iter()
            .map(|block| match block {
                Block::Section(section) => section.is_listed(),
                other => panic!("expected a section, got {other:?}"),
            })
            .collect::<Vec<_>>()
    };

    assert_eq!(listed("article"), [false, true]);
    assert_eq!(listed("book"), [true, true]);
}

#[test]
fn appendices_are_lettered_whether_or_not_sections_are_numbered() {
    let sections = "== a\n\n[appendix]\n== x\n\n=== y\n\n[appendix]\n== z\n";

    assert_eq!(
        headings(&format!("= T\n\n{sections}")),
        ["a", "Appendix A: x", "y", "Appendix B: z"]
    );
    assert_eq!(
        headings(&format!("= T\n:sectnums:\n\n{sections}")),
        ["1. a", "Appendix A: x", "A.1. y", "Appendix B: z"]
    );
}

#[test]
fn the_document_chooses_the_appendix_caption() {
    assert_eq!(
        headings("= T\n:appendix-caption: Annex\n\n[appendix]\n== x\n"),
        ["Annex A: x"]
    );
    assert_eq!(
        headings("= T\n:appendix-caption!:\n\n[appendix]\n== x\n"),
        ["A. x"]
    );
}

#[test]
fn an_appendix_takes_the_caption_that_holds_where_it_ends() {
    assert_eq!(
        headings(
            "= T\n\n[appendix]\n== x\n\n:appendix-caption: Annex\n\n[appendix]\n== y\n\n\
             Text.\n\n:appendix-caption!:\n"
        ),
        ["Annex A: x", "B. y"]
    );
}

#[test]
fn the_document_chooses_where_its_letters_begin() {
    assert_eq!(
        headings("= T\n:sectnums:\n:appendix-number: \u{3b1}\n\n[appendix]\n== x\n\n=== y\n"),
        ["Appendix \u{3b2}: x", "\u{3b2}.1. y"]
    );
}

#[test]
fn an_appendix_may_sit_deeper_than_the_first_level() {
    // Asciidoctor prints `1.A.1. z`; here the letter starts the number, as it
    // does in every other appendix.
    assert_eq!(
        headings("= T\n:sectnums:\n\n== a\n\n[appendix]\n=== x\n\n==== z\n\n[appendix]\n== y\n"),
        ["1. a", "Appendix A: x", "A.1. z", "Appendix B: y"]
    );
}

#[test]
fn a_chapter_declared_by_its_level_counts_with_the_others() {
    // Asciidoctor counts it apart and prints `Chapter 1.` twice. The word is
    // not part of the number here.
    assert_eq!(
        headings("= T\n:doctype: book\n:sectnums:\n\n== One\n\na\n\n[sect1]\n== Two\n\nb\n"),
        ["1. One", "2. Two"]
    );
}

#[test]
fn an_appendix_inside_another_is_lettered_after_it() {
    // Asciidoctor letters the inner one first: `Appendix B: Outer` over
    // `Appendix A: Inner`.
    assert_eq!(
        headings("= T\n\n[appendix]\n== Outer\n\n[appendix]\n=== Inner\n\nText.\n"),
        ["Appendix A: Outer", "Appendix B: Inner"]
    );
}

#[test]
fn a_styled_section_that_adds_nothing_is_not_reported() {
    for style in [
        "preface",
        "abstract",
        "glossary",
        "colophon",
        "dedication",
        "acknowledgments",
        "appendix",
        "sect1",
    ] {
        let source = format!("= T\n\n[{style}]\n== Heading\n\nWritten content.\n");

        assert_eq!(skipped(&source), [""; 0], "{style}");
        let outcome = parse(&source);
        let [Block::Section(section)] = outcome.document.body() else {
            panic!("{style} must be a section");
        };
        assert_eq!(section.heading().plain_text(), "Heading");
        assert_eq!(section.body().len(), 1, "{style} keeps its content");
    }
}

#[test]
fn a_section_generated_from_elsewhere_is_reported_and_keeps_what_was_written() {
    for (style, construct) in [
        ("index", "index section"),
        ("bibliography", "bibliography section"),
        ("sidenotes", "section style \"sidenotes\""),
    ] {
        let source = format!("= T\n\n[{style}]\n== Heading\n\nWritten content.\n");

        assert_eq!(skipped(&source), [construct]);
        let outcome = parse(&source);
        assert_eq!(outcome.skipped[0].location.line, 3);
        let [Block::Section(section)] = outcome.document.body() else {
            panic!("{style} must be a section");
        };
        assert_eq!(section.body().len(), 1, "{style} keeps its content");
    }
}

#[test]
fn a_glossary_list_is_a_description_list() {
    let terms = "apple:: a fruit\npear:: another\n";
    let glossary = parse(&format!("[glossary]\n{terms}"));

    assert!(glossary.skipped.is_empty(), "got: {:?}", glossary.skipped);
    assert_eq!(glossary.document, parse(terms).document);
}

#[test]
fn a_glossary_style_on_a_list_without_terms_is_reported() {
    assert_eq!(
        skipped("[glossary]\n* apple\n"),
        ["list style \"glossary\""]
    );
}
