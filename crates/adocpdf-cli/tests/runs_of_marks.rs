//! Runs of formatting marks between two words, as the parser reads them.
//!
//! Asciidoctor runs its constrained pass over the output of its unconstrained
//! one, so six underscores become pairs that overlap, and it prints none of
//! them. The user chose to keep the parser's reading here: each pair is a span
//! and what it encloses is its text. An author who wants the marks as typed
//! writes them between plus signs.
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
fn six_underscores_between_words_print_two_the_first_in_italics() {
    let pages = layout::render("w1 ______ w2\n");

    assert_eq!(pages[0].line_texts(), ["w1 __ w2"]);
    let italic: Vec<&str> = pages[0]
        .runs
        .iter()
        .filter(|run| run.face.contains("Italic"))
        .map(|run| run.text.as_str())
        .collect();
    assert_eq!(italic, ["_"], "runs: {:?}", pages[0].runs);
}

#[test]
fn six_of_the_other_marks_between_words_print_two() {
    assert_eq!(lines("w1 ****** w2\n"), ["w1 ** w2"]);
    assert_eq!(lines("w1 `````` w2\n"), ["w1 `` w2"]);
    assert_eq!(lines("w1 ###### w2\n"), ["w1 ## w2"]);
}

#[test]
fn six_tildes_print_two_in_a_subscript_as_the_reference_does() {
    let pages = layout::render("w1 ~~~~~~ w2\n");
    let mut runs = pages[0].runs.clone();
    runs.sort_by(|one, other| one.x.total_cmp(&other.x));
    let text: String = runs.iter().map(|run| run.text.as_str()).collect();
    let words = layout::run_containing(&pages[0], "w1");

    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>(),
        ["w1", "~~", "w2"]
    );
    for marks in runs.iter().filter(|run| run.text.contains('~')) {
        assert!(marks.y > words.y, "the marks sit lower: {runs:?}");
        assert!(marks.size < words.size, "the marks are smaller: {runs:?}");
    }
}

#[test]
fn marks_between_plus_signs_print_as_typed() {
    assert_eq!(lines("w1 +______+ w2\n"), ["w1 ______ w2"]);
}
