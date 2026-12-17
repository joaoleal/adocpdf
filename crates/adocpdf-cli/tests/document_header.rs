//! The header as it lands on the page.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

const FULL: &str = "= A *Bold* Title: The Subtitle\n\
                    Ann Author <ann@example.org>; Bob Builder <bob@example.org>\n\
                    v1.2, 2026-01-02: First draft\n\n\
                    Opening words.\n";

#[test]
fn every_part_of_the_header_reaches_the_page_in_order() {
    let pages = layout::render(FULL);

    assert_eq!(pages.len(), 1);
    assert_eq!(
        pages[0].line_texts(),
        [
            "A Bold Title",
            "The Subtitle",
            "Ann Author <ann@example.org>, Bob Builder <bob@example.org>",
            "Version 1.2, 2026-01-02: First draft",
            "Opening words.",
        ]
    );
}

#[test]
fn the_subtitle_is_set_apart_from_the_title() {
    let page = &layout::render(FULL)[0];
    let title = layout::run_containing(page, "Title");
    let subtitle = layout::run_containing(page, "Subtitle");
    let body = layout::run_containing(page, "Opening");

    assert!(title.size > subtitle.size, "smaller than the title");
    assert!(subtitle.size > body.size, "larger than the text");
    assert!(title.weight > subtitle.weight, "and not as heavy");
}

#[test]
fn a_header_with_only_a_title_is_set_as_it_was() {
    let markup = layout::markup("= Title\n\nBody.\n");

    assert_eq!(
        markup
            .lines()
            .filter(|line| line.contains("#align"))
            .count(),
        1,
        "nothing but the title belongs in the header, got:\n{markup}"
    );
}
