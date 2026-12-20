//! What the document header says beneath the title.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, Document, InlineNode, InlineStyle, InlineText};
use adocpdf_domain::ports::{Date, DocumentParser};

fn document(source: &str) -> Document {
    let outcome = AsciidocParser::new()
        .parse(
            source,
            "book.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses");
    assert!(
        outcome.skipped.is_empty(),
        "a header is honoured in full, got: {:?}",
        outcome.skipped
    );
    outcome.document
}

/// The main title and the subtitle, as a reader would see them.
fn titles(source: &str) -> (String, Option<String>) {
    let document = document(source);
    let title = document.title().unwrap();
    (
        title.main().plain_text(),
        title.subtitle().map(InlineText::plain_text),
    )
}

fn text(value: &str) -> InlineText {
    InlineText::new(value)
}

#[test]
fn a_subtitle_is_split_from_the_title_without_the_separator() {
    assert_eq!(
        titles("= Main Title: The Subtitle\n"),
        ("Main Title".to_owned(), Some("The Subtitle".to_owned()))
    );
}

#[test]
fn the_whole_title_is_kept_beside_its_parts() {
    for title in ["Main *Title*: The Subtitle", ": Sub", "One: Two: Three"] {
        let document = document(&format!("= {title}\n"));
        assert_eq!(
            document.title().unwrap().whole().plain_text(),
            title.replace('*', "")
        );
    }
}

#[test]
fn a_title_with_nothing_before_the_separator_keeps_what_follows_it() {
    assert_eq!(titles("= : Sub\n"), (String::new(), Some("Sub".to_owned())));
}

#[test]
fn the_last_separator_divides_the_title() {
    assert_eq!(
        titles("= One: Two: Three\n"),
        ("One: Two".to_owned(), Some("Three".to_owned()))
    );
}

#[test]
fn a_title_without_a_separator_has_no_subtitle() {
    assert_eq!(
        titles("= Ratio 3:2 wins\n"),
        ("Ratio 3:2 wins".into(), None)
    );
}

#[test]
fn formatting_survives_on_both_sides_of_the_separator() {
    let document = document("= A *Bold* Title: An _italic_ one\n");

    let bold = InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("Bold")]);
    let italic = InlineNode::styled(InlineStyle::Emphasis, vec![InlineNode::text("italic")]);
    assert_eq!(
        document.title().unwrap().main().nodes(),
        [InlineNode::text("A "), bold, InlineNode::text(" Title")]
    );
    assert_eq!(
        document.title().unwrap().subtitle().unwrap().nodes(),
        [InlineNode::text("An "), italic, InlineNode::text(" one")]
    );
}

#[test]
fn a_subtitle_may_begin_with_formatting() {
    let document = document("= Title: *Bold*\n");

    assert_eq!(
        document.title().unwrap().subtitle().unwrap().nodes(),
        [InlineNode::styled(
            InlineStyle::Strong,
            vec![InlineNode::text("Bold")]
        )]
    );
}

#[test]
fn a_separator_inside_a_span_still_divides_the_title() {
    for source in ["= A *B: C*\n", "= A: B *C: D*\n"] {
        let (main, subtitle) = titles(source);
        let last = source.trim_end().trim_end_matches('*');

        assert!(last.ends_with(&subtitle.unwrap()), "{source:?}");
        assert!(!main.contains('*'), "{main:?}");
    }
}

#[test]
fn a_span_divided_with_the_title_is_set_on_both_sides() {
    let document = document("= A *b _c: d_ e* f\n");
    let title = document.title().unwrap();
    let strong = |nodes| InlineNode::styled(InlineStyle::Strong, nodes);
    let italic = |value| InlineNode::styled(InlineStyle::Emphasis, vec![InlineNode::text(value)]);

    assert_eq!(
        title.main().nodes(),
        [
            InlineNode::text("A "),
            strong(vec![InlineNode::text("b "), italic("c")])
        ]
    );
    assert_eq!(
        title.subtitle().unwrap().nodes(),
        [
            strong(vec![italic("d"), InlineNode::text(" e")]),
            InlineNode::text(" f"),
        ]
    );
}

#[test]
fn a_title_divided_inside_bold_text_prints_no_tags() {
    // Asciidoctor PDF prints `A <strong>B` over `C</strong> D`.
    assert_eq!(
        titles("= A *B: C* D\n"),
        ("A B".to_owned(), Some("C D".to_owned()))
    );
}

#[test]
fn an_empty_separator_divides_nothing() {
    for entry in [":title-separator:", ":title-separator: {empty}"] {
        assert_eq!(
            titles(&format!("= One: Two\n{entry}\n")),
            ("One: Two".to_owned(), None)
        );
    }
    assert_eq!(
        titles("= One: Two\n:title-separator!:\n"),
        ("One".to_owned(), Some("Two".to_owned()))
    );
}

#[test]
fn a_title_attribute_alone_is_no_title() {
    assert_eq!(document(":title: Set\n\nBody.\n").title(), None);
}

#[test]
fn the_document_may_choose_its_separator() {
    assert_eq!(
        titles("= One: Two; Three\n:title-separator: ;\n"),
        ("One: Two".to_owned(), Some("Three".to_owned()))
    );
}

#[test]
fn a_separator_named_above_the_title_divides_it_and_the_sections() {
    let document = document("[separator=;]\n= A: B; C\n\n== One; Two\n");
    let title = document.title().unwrap();
    let Block::Section(section) = &document.body()[0] else {
        panic!("expected a section");
    };

    assert_eq!(title.main(), &text("A: B"));
    assert_eq!(title.subtitle(), Some(&text("C")));
    assert_eq!(section.title().subtitle(), Some(&text("Two")));
}

#[test]
fn a_title_attribute_wins_over_the_title_line() {
    assert_eq!(
        titles("= Written: Here\n:title: Set: There\n"),
        ("Set".to_owned(), Some("There".to_owned()))
    );
    assert_eq!(
        titles("= Written: Here\n:title: Set\n"),
        ("Set".to_owned(), None)
    );
}

#[test]
fn a_character_reference_in_a_title_does_not_cost_it_its_subtitle() {
    assert_eq!(
        titles("= Section &#167;4: The rule\n"),
        ("Section \u{a7}4".to_owned(), Some("The rule".to_owned()))
    );
}

#[test]
fn a_character_reference_in_a_title_does_not_cost_it_its_formatting() {
    let document = document("= Ann &#167; *Bob*: Sub\n");

    assert_eq!(
        document.title().unwrap().main().nodes(),
        [
            InlineNode::text("Ann \u{a7} "),
            InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("Bob")]),
        ]
    );
    assert_eq!(document.title().unwrap().subtitle(), Some(&text("Sub")));
}

#[test]
fn a_character_reference_beside_a_span_holding_the_separator_is_resolved() {
    assert_eq!(
        titles("= Ann &#167; *Bob: Sub*\n"),
        ("Ann \u{a7} Bob".to_owned(), Some("Sub".to_owned()))
    );
}

#[test]
fn character_references_in_the_rest_of_the_header_are_resolved() {
    let document = document(
        "= T\n:author: Ann &#167; Co\n:version-label: N&#176;\n:revnumber: 1&#189;\n\
         :revremark: a&#8212;b\n",
    );

    assert_eq!(document.authors()[0].name(), &text("Ann \u{a7} Co"));
    let revision = document.revision();
    assert_eq!(revision.label(), Some(&text("N\u{b0}")));
    assert_eq!(revision.number(), Some(&text("1\u{bd}")));
    assert_eq!(revision.remark(), Some(&text("a\u{2014}b")));
}

#[test]
fn a_title_set_by_attribute_has_a_subtitle_too() {
    assert_eq!(
        titles(":doctitle: Main: Sub\n\nBody.\n"),
        ("Main".to_owned(), Some("Sub".to_owned()))
    );
}

#[test]
fn every_author_is_read_with_an_email() {
    let document =
        document("= T\nAnn Author <ann@example.org>; Bob B. Builder <bob@example.org>\n");

    let authors: Vec<(String, Option<String>)> = document
        .authors()
        .iter()
        .map(|author| {
            (
                author.name().plain_text(),
                author.email().map(InlineText::plain_text),
            )
        })
        .collect();
    assert_eq!(
        authors,
        [
            ("Ann Author".into(), Some("ann@example.org".into())),
            ("Bob B. Builder".into(), Some("bob@example.org".into())),
        ]
    );
}

#[test]
fn an_ampersand_in_the_header_reaches_the_model_once() {
    let document = document("= T\nAnn & Co\nv1, May & June: nuts & bolts\n");

    assert_eq!(document.authors()[0].name(), &text("Ann & Co"));
    assert_eq!(document.authors()[0].email(), None);
    assert_eq!(document.revision().date(), Some(&text("May & June")));
    assert_eq!(document.revision().remark(), Some(&text("nuts & bolts")));
}

#[test]
fn a_revision_line_gives_its_number_date_and_remark() {
    let document = document("= T\nAnn Author\nv1.2, 2026-01-02: First draft\n");
    let revision = document.revision();

    assert_eq!(revision.label(), Some(&text("Version")));
    assert_eq!(revision.number(), Some(&text("1.2")));
    assert_eq!(revision.date(), Some(&text("2026-01-02")));
    assert_eq!(revision.remark(), Some(&text("First draft")));
}

#[test]
fn a_revision_may_be_a_number_alone() {
    let document = document("= T\nAnn Author\nv7\n:version-label: Edition\n");
    let revision = document.revision();

    assert_eq!(revision.label(), Some(&text("Edition")));
    assert_eq!(revision.number(), Some(&text("7")));
    assert_eq!(revision.date(), None);
    assert_eq!(revision.remark(), None);
}

#[test]
fn a_revision_may_be_given_by_attributes() {
    let document = document("= T\n:revnumber: beta\n:!version-label:\n:revdate: May\n");
    let revision = document.revision();

    assert_eq!(revision.label(), None);
    assert_eq!(revision.number(), Some(&text("beta")));
    assert_eq!(revision.date(), Some(&text("May")));
}

#[test]
fn a_header_with_only_a_title_says_nothing_more() {
    let document = document("= T\n\nBody.\n");

    assert_eq!(document.title().unwrap().subtitle(), None);
    assert!(document.authors().is_empty());
    assert!(document.revision().is_empty());
}

#[test]
fn a_document_without_a_title_has_no_header() {
    let document = document(":author: Ann\n:revnumber: 1\n\nBody.\n");

    assert!(document.authors().is_empty());
    assert!(document.revision().is_empty());
}
