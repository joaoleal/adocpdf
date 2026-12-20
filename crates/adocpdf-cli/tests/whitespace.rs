//! Spaces, tabs and line feeds, which Asciidoctor PDF sets as one space in
//! prose and keeps as they are where it does not normalize the text. The
//! `whitespace` document of the reference corpus holds the same cases
//! against the reference's own pages.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

/// Every line of the first page of `source`.
fn lines(source: &str) -> Vec<String> {
    layout::render(source)[0].line_texts()
}

#[test]
fn runs_of_spaces_in_prose_are_set_as_one() {
    let spaced = layout::render("a  b    c d\n");
    let single = layout::render("a b c d\n");

    assert_eq!(spaced[0].line_texts(), ["a b c d"]);
    let width = |pages: &[layout::Page]| pages[0].runs.iter().map(|run| run.width).sum::<f64>();
    assert!(
        (width(&spaced) - width(&single)).abs() < 1e-9,
        "{} for {}",
        width(&spaced),
        width(&single)
    );
}

#[test]
fn a_tab_in_prose_is_a_space_a_line_may_end_at() {
    assert_eq!(
        lines("alpha\tbeta gamma, alpha\t\t\tbeta gamma\n"),
        ["alpha beta gamma, alpha beta gamma"]
    );
    // The reference fills the first line to `yyyyy`, ending it at the tab
    // after it.
    let source = format!("{}x x x x x x x x\t\tyyyyy\tend\n", "x ".repeat(45));
    let lines = lines(&source);
    assert!(lines[0].trim_end().ends_with("x yyyyy"), "{lines:?}");
    assert_eq!(lines[1], "end", "{lines:?}");
}

#[test]
fn spaces_on_either_side_of_formatting_are_each_kept_once() {
    assert_eq!(lines("a  *b*  c, d *e  f* g\n"), ["a b c, d e f g"]);
}

#[test]
fn inline_code_is_collapsed_too() {
    assert_eq!(
        lines("and `code  with    spaces` here\n"),
        ["and code with spaces here"]
    );
}

#[test]
fn no_break_spaces_are_not_collapsed() {
    assert_eq!(
        lines("ten{nbsp}{nbsp}kilometres\n"),
        ["ten\u{a0}\u{a0}kilometres"]
    );
}

#[test]
fn verbatim_text_keeps_every_space() {
    let lines = lines("----\nlisting  keeps    spaces\n----\n\n literal  keeps   spaces\n");

    assert!(
        lines.iter().any(|line| line == "listing  keeps    spaces"),
        "{lines:?}"
    );
    assert!(
        lines.iter().any(|line| line == "literal  keeps   spaces"),
        "{lines:?}"
    );
}

#[test]
fn an_attribution_keeps_its_spaces() {
    // The reference does not normalize a quotation's attribution and
    // citation.
    let lines = lines("[quote,Somebody  Famous,A  Book]\n____\nquoted   words\n____\n");

    assert!(lines.iter().any(|line| line == "quoted words"), "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| line == "\u{2014} Somebody  Famous, A  Book"),
        "{lines:?}"
    );
}
