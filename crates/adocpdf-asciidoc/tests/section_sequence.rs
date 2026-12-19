//! Which section titles are reported as out of sequence.
//!
//! Every expected report is what asciidoctor 2.0.26 logs for the same source,
//! but for its other complaints, which are not about the sequence.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_domain::ports::{Date, DocumentParser};

/// The line and the levels of each report about the sequence.
fn reports(source: &str) -> Vec<(u32, String)> {
    AsciidocParser::new()
        .parse(
            source,
            "book.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses")
        .skipped
        .into_iter()
        .filter_map(|skipped| {
            let levels = skipped
                .construct
                .strip_prefix("section title out of sequence: ")?
                .to_owned();
            Some((skipped.location.line, levels))
        })
        .collect()
}

fn assert_reports(source: &str, expected: &[(u32, &str)]) {
    let expected: Vec<(u32, String)> = expected
        .iter()
        .map(|&(line, levels)| (line, levels.to_owned()))
        .collect();
    assert_eq!(reports(source), expected, "{source:?}");
}

const ONE_TWO: &str = "expected level 1, got level 2";
const TWO_THREE: &str = "expected level 2, got level 3";

#[test]
fn every_section_that_skips_a_level_in_an_article_is_reported() {
    assert_reports("= T\n\n== a\n\n=== b\n\n==== c\n\n== d\n", &[]);
    assert_reports("= T\n\n=== a\n", &[(3, ONE_TWO)]);
    assert_reports(
        "= T\n\nx\n\n=== a\n\n=== a2\n",
        &[(5, ONE_TWO), (7, ONE_TWO)],
    );
    assert_reports("= T\n\n= Z\n\n=== a\n", &[(5, ONE_TWO)]);
    assert_reports("= T\n:doctype: manpage\n\n=== x\n", &[(4, ONE_TWO)]);
}

#[test]
fn a_book_s_parts_and_chapters_are_both_expected_at_its_top() {
    assert_reports("= T\n:doctype: book\n\n= P\n\n== a\n\n=== b\n", &[]);
    assert_reports(
        "= T\n:doctype: book\n\n=== a\n",
        &[(4, "expected levels 0 or 1, got level 2")],
    );
    assert_reports(
        "= T\n:doctype: book\n\n= P\n\n=== a\n\n=== b\n\n==== c\n",
        &[(6, ONE_TWO), (8, ONE_TWO)],
    );
}

#[test]
fn a_special_section_expects_what_its_style_allows() {
    assert_reports("= T\n\n[preface]\n== p\n\n==== q\n", &[(6, TWO_THREE)]);
    assert_reports("= T\n\n[glossary]\n== p\n\n==== q\n", &[]);
    assert_reports(
        "= T\n\n== a\n\n[appendix]\n==== z\n\n====== y\n",
        &[(6, TWO_THREE), (8, "expected level 4, got level 5")],
    );
}

#[test]
fn a_special_section_at_level_0_is_at_level_1() {
    assert_reports(
        "= T\n:doctype: book\n\n= P\n\n[appendix]\n= A\n\n=== q\n\n== r\n\n==== s\n",
        &[(13, TWO_THREE)],
    );
    assert_reports(
        "= T\n:doctype: book\n\n[appendix]\n= A\n\n== q\n\n==== z\n",
        &[(9, TWO_THREE)],
    );
    assert_reports("= T\n:doctype: book\n\n[preface]\n= A\n\n=== q\n", &[]);
}

#[test]
fn a_document_that_opens_with_a_section_sets_its_own_first_level() {
    assert_reports("=== a\n\n== b\n\n==== c\n", &[(5, TWO_THREE)]);
    assert_reports("x\n\n=== a\n", &[(3, ONE_TWO)]);
}

#[test]
fn a_discrete_heading_is_not_in_the_sequence() {
    assert_reports("= T\n\n== a\n\n[discrete]\n==== d\n\n=== b\n", &[]);
}

#[test]
fn a_level_offset_is_counted() {
    assert_reports("= T\n:leveloffset: 1\n\n== a\n", &[(4, ONE_TWO)]);
}
