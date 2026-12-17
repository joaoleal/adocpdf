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
