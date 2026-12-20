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

/// The same header, on a title page.
fn titled(entries: &str) -> String {
    FULL.replace("\n\n", &format!("\n:title-page:\n{entries}\n"))
}

#[test]
fn an_article_prints_its_whole_title_and_nothing_more_of_its_header() {
    let pages = layout::render(FULL);

    assert_eq!(pages.len(), 1);
    assert_eq!(
        pages[0].line_texts(),
        ["A Bold Title: The Subtitle", "Opening words."]
    );
}

#[test]
fn a_title_page_shows_every_part_of_the_header_in_order() {
    let book = FULL.replace("\n\n", "\n:doctype: book\n\n");
    for source in [titled(""), book] {
        let pages = layout::render(&source);

        assert_eq!(pages.len(), 2);
        assert_eq!(
            pages[0].line_texts(),
            [
                "A Bold Title",
                "The Subtitle",
                "Ann Author, Bob Builder",
                "Version 1.2, 2026-01-02: First draft",
            ]
        );
        assert_eq!(pages[1].line_texts(), ["Opening words."]);
    }
}

#[test]
fn a_document_chooses_what_its_title_page_says() {
    let source = titled(
        ":title-page-authors-content-with-email: \\{author} <\\{email}>\n\
         :title-page-authors-delimiter: &#32;and&#32;\n\
         :title-page-revision-display: none\n",
    );

    assert_eq!(
        layout::render(&source)[0].line_texts(),
        [
            "A Bold Title",
            "The Subtitle",
            "Ann Author <ann@example.org> and Bob Builder <bob@example.org>",
        ]
    );
}

#[test]
fn a_title_that_is_not_to_be_shown_leaves_the_body_alone() {
    for entry in [":notitle:", ":notitle:\n:doctype: book"] {
        let source = FULL.replace("\n\n", &format!("\n{entry}\n\n"));
        let pages = layout::render(&source);

        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].line_texts(), ["Opening words."]);
    }
}

#[test]
fn the_subtitle_is_set_apart_from_the_title() {
    let pages = layout::render(&titled(""));
    let title = layout::run_containing(&pages[0], "Title");
    let subtitle = layout::run_containing(&pages[0], "Subtitle");
    let body = layout::run_containing(&pages[1], "Opening");

    assert!(title.size > subtitle.size, "smaller than the title");
    assert!(subtitle.size > body.size, "larger than the text");
    assert!(
        subtitle.weight > title.weight && subtitle.weight > body.weight,
        "and heavier than both"
    );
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
