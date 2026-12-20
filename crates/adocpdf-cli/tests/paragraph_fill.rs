//! Where a paragraph's lines end.
//!
//! AsciiDoc fills paragraphs: an ordinary newline inside one is a soft wrap the
//! author's editor put there, not a break the reader should see. These tests
//! read the laid-out page, because that is the only place the difference shows
//! — the emitted markup looks identical either way, which is how the defect
//! these tests were written for survived a suite of markup assertions.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

/// The same prose, wrapped in the source and not.
///
/// Wrapped at a deliberately narrow width, well short of the measure, so that
/// honouring the source's newlines and honouring the measure cannot produce the
/// same answer by accident.
const WRAPPED: &str = "Alpha alpha alpha alpha alpha\n\
                       alpha alpha alpha alpha alpha\n\
                       alpha alpha alpha alpha omega.\n";

const UNWRAPPED: &str = "Alpha alpha alpha alpha alpha alpha alpha alpha alpha \
                         alpha alpha alpha alpha alpha omega.\n";

#[test]
fn source_wrapping_does_not_reach_the_page() {
    let wrapped = layout::render(WRAPPED);
    let unwrapped = layout::render(UNWRAPPED);

    assert_eq!(
        wrapped[0].line_texts(),
        unwrapped[0].line_texts(),
        "the same paragraph must render the same however its source is wrapped"
    );
}

#[test]
fn a_wrapped_paragraph_fills_the_measure() {
    // Stated separately from the comparison above so that a failure says which
    // of the two is wrong. Three source lines that fit on two rendered ones
    // prove the text was refilled rather than passed through.
    let pages = layout::render(WRAPPED);
    let lines = pages[0].line_texts();

    assert!(
        lines.len() < 3,
        "three short source lines must be refilled to fewer, got: {lines:?}"
    );
}

#[test]
fn a_wider_measure_produces_longer_lines() {
    // The same paragraph, once on A4 and once on the landscape `wide` theme.
    // Before paragraphs were filled this test could not have failed: the text
    // arrived pre-broken at the portrait measure and the wider page simply left
    // the right half of itself empty.
    let longer = WRAPPED.repeat(3);
    let narrow = layout::render_with(&longer, &layout::built_in_themes());
    let wide = layout::render_with(
        &format!("[theme=wide]\n== Wide\n\n{longer}"),
        &layout::built_in_themes(),
    );

    // Counted over the paragraph's own lines: the wide fixture needs a section
    // to hang the theme on, and its heading is a line like any other.
    let paragraph_lines = |page: &layout::Page| {
        page.line_texts()
            .into_iter()
            .filter(|line| line != "Wide")
            .count()
    };

    assert!(
        paragraph_lines(&wide[0]) < paragraph_lines(&narrow[0]),
        "the wider page must use fewer lines: {:?} against {:?}",
        wide[0].line_texts(),
        narrow[0].line_texts()
    );
}

#[test]
fn a_hard_break_breaks_and_a_source_wrap_does_not() {
    // Both kinds of line ending in one paragraph. The first must break the
    // line; the second must not.
    let pages = layout::render("Alpha alpha alpha +\nbeta beta beta\nbeta beta beta beta.\n");
    let lines = pages[0].line_texts();

    assert_eq!(
        lines.len(),
        2,
        "one break, and one wrap that is not a break, got: {lines:?}"
    );
    assert_eq!(
        lines[0], "Alpha alpha alpha",
        "the hard break ends the line"
    );
    assert_eq!(
        lines[1], "beta beta beta beta beta beta beta.",
        "the source wrap is filled away"
    );
}

/// How many of a range of paragraphs divide `pair` between two lines.
///
/// The word before the pair grows by one letter at a time, so the pair passes
/// over the end of the line one letter at a time too.
fn times_divided(pair: &str) -> usize {
    (40..80)
        .filter(|&letters| {
            let before = "a".repeat(letters);
            let pages = layout::render(&format!("{before} {pair} end.\n"));
            let lines = pages[0].line_texts();
            let holds = |word: &str| lines.iter().position(|line| line.contains(word));

            let first = holds("Alpha").expect("the first word is on the page");
            let second = holds("omega").expect("the second word is on the page");
            first != second
        })
        .count()
}

#[test]
fn words_joined_by_a_no_break_space_are_never_divided() {
    // The same words with an ordinary space are divided somewhere in the
    // range. Without that, never reaching the margin would pass as well.
    assert!(times_divided("Alpha omega") > 0);

    for pair in ["Alpha{nbsp}omega", "Alpha&#160;omega", "Alpha&#8239;omega"] {
        assert_eq!(times_divided(pair), 0, "for {pair:?}");
    }
}

#[test]
fn a_no_break_space_beside_a_source_wrap_is_kept() {
    let pages = layout::render("Alpha{nbsp}\nomega.\n");

    assert_eq!(pages[0].line_texts(), ["Alpha\u{a0} omega."]);
}

/// The paragraph the reference fills differently from a breaker that looks
/// at the whole paragraph.
const FOX: &str = "The quick brown fox jumps over the lazy dog while extraordinarily \
                   incomprehensible counterrevolutionaries deliberate unconstitutionally \
                   over institutionalization in a room with no windows and one door.\n";

/// A paragraph whose first line a breaker that looks at the whole paragraph
/// ends a word earlier than the reference does.
const CROWDED: &str = "Which that on said home new what little think put as need to need also \
                       spell more too no the say be extraordinarily any around had hand want \
                       an world should much go from no look still counterrevolutionaries her \
                       has america try great mean.\n";

#[test]
fn a_paragraph_is_filled_line_by_line_as_in_the_reference() {
    // Justified under the default theme, and ragged-right: the reference
    // fills the lines the same way either way. Each line end is the
    // reference's, read from its PDF.
    for (paragraph, line, end) in [(FOX, 1, "in a room with no"), (CROWDED, 0, "the say be")] {
        for source in [paragraph.to_owned(), format!("[.text-left]\n{paragraph}")] {
            let lines = layout::render(&source)[0].line_texts();

            assert!(
                lines[line].trim_end().ends_with(end),
                "{source:?}: {lines:?}"
            );
        }
    }
}
