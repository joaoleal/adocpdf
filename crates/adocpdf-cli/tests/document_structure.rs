//! Numbers, parts and chapters as they land on the page and in the PDF's
//! own outline.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

const NUMBERED: &str = "= Title\n:sectnums:\n\n\
                        == First\n\nBody.\n\n=== Inner\n\nBody.\n\n\
                        [appendix]\n== Extra\n\nBody.\n\n=== More\n\nBody.\n";

#[test]
fn a_number_and_a_caption_are_part_of_the_heading_on_the_page() {
    let lines = layout::render(NUMBERED)[0].line_texts();

    for heading in ["1. First", "1.1. Inner", "Appendix A: Extra", "A.1. More"] {
        assert!(
            lines.iter().any(|line| line == heading),
            "no line reads {heading:?}, got: {lines:?}"
        );
    }
}

#[test]
fn a_number_and_a_caption_are_part_of_the_pdf_outline() {
    assert_eq!(
        layout::bookmarks(NUMBERED),
        [
            (1, "1. First".to_owned()),
            (2, "1.1. Inner".to_owned()),
            (1, "Appendix A: Extra".to_owned()),
            (2, "A.1. More".to_owned()),
        ]
    );
}

const BOOK: &str = "= Title: Subtitle\nAnn Author\n:doctype: book\n:sectnums:\n:partnums:\n\n\
                    = Start\n\n== One\n\nFirst words.\n\n=== Inner\n\nInner words.\n\n\
                    == Two\n\nSecond words.\n\n= End\n\n== Three\n\nThird words.\n";

fn lines_by_page(source: &str) -> Vec<Vec<String>> {
    layout::render_with(source, &layout::built_in_themes())
        .iter()
        .map(layout::Page::line_texts)
        .collect()
}

#[test]
fn a_book_begins_its_parts_and_chapters_on_pages_of_their_own() {
    assert_eq!(
        lines_by_page(BOOK),
        [
            vec!["Title", "Subtitle", "Ann Author"],
            vec!["Part I: Start"],
            vec![
                "Chapter 1. One",
                "First words.",
                "1.1. Inner",
                "Inner words."
            ],
            vec!["Chapter 2. Two", "Second words."],
            vec!["Part II: End"],
            vec!["Chapter 3. Three", "Third words."],
        ]
    );
}

#[test]
fn a_part_is_set_larger_than_a_chapter() {
    let pages = layout::render(BOOK);

    assert!(
        layout::run_containing(&pages[1], "Start").size
            > layout::run_containing(&pages[2], "One").size
    );
}

#[test]
fn chapters_sit_beneath_their_part_in_the_pdf_outline() {
    assert_eq!(
        layout::bookmarks(BOOK),
        [
            (1, "Part I: Start".to_owned()),
            (2, "Chapter 1. One".to_owned()),
            (3, "1.1. Inner".to_owned()),
            (2, "Chapter 2. Two".to_owned()),
            (1, "Part II: End".to_owned()),
            (2, "Chapter 3. Three".to_owned()),
        ]
    );
}

#[test]
fn a_chapter_is_set_the_same_whether_or_not_it_is_in_a_part() {
    let alone = "= Title\n:doctype: book\n\n== One\n\nWords.\n";
    let in_a_part = "= Title\n:doctype: book\n\n= Start\n\n== One\n\nWords.\n";
    let size = |source: &str| {
        let pages = layout::render(source);
        layout::run_containing(pages.last().unwrap(), "One").size
    };

    assert!((size(alone) - size(in_a_part)).abs() < f64::EPSILON);
}

#[test]
fn a_chapter_that_changes_the_page_adds_no_blank_one() {
    let source = "= Title\n:doctype: book\n\n== One\n\nFirst.\n\n\
                  [theme=wide]\n== Two\n\nSecond.\n\n== Three\n\nThird.\n";

    assert_eq!(
        lines_by_page(source),
        [
            vec!["Title"],
            vec!["One", "First."],
            vec!["Two", "Second."],
            vec!["Three", "Third."],
        ]
    );
}

#[test]
fn a_page_break_written_before_a_chapter_is_the_one_it_begins_with() {
    let source = "= Title\n:doctype: book\n\n== One\n\nFirst.\n\n<<<\n\n== Two\n\nSecond.\n";

    assert_eq!(lines_by_page(source).len(), 3);
}
