//! Where a page ends when the break is written inside another block.
//!
//! The layout engine refuses a page break inside a container, so every one of
//! these documents used to fail to render at all.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

/// The text on each page of `source`.
fn pages(source: &str) -> Vec<String> {
    layout::render(source)
        .iter()
        .map(|page| page.line_texts().join(" "))
        .collect()
}

#[test]
fn a_page_break_divides_every_kind_of_block() {
    for (opening, closing) in [
        ("====\n", "\n===="),
        ("****\n", "\n****"),
        ("--\n", "\n--"),
        ("____\n", "\n____"),
        ("[NOTE]\n====\n", "\n===="),
        ("====\n****\n--\n", "\n--\n****\n===="),
    ] {
        let source = format!("{opening}One.\n\n<<<\n\nTwo.{closing}\n\nThree.\n");
        let pages = pages(&source);

        assert_eq!(pages.len(), 2, "{source:?} gave {pages:?}");
        assert!(pages[0].contains("One."), "{source:?} gave {pages:?}");
        assert!(pages[1].ends_with("Two. Three."), "{source:?}: {pages:?}");
    }
}

#[test]
fn a_page_break_divides_every_kind_of_list_item() {
    for (form, first, second) in [
        ("", "* ", "* "),
        ("", ". ", ". "),
        ("", "a:: ", "b:: "),
        ("[horizontal]\n", "a:: ", "b:: "),
        ("[qanda]\n", "a:: ", "b:: "),
        ("", "* [x] ", "* [ ] "),
    ] {
        let source = format!("{form}{first}One.\n+\n<<<\n+\nTwo.\n{second}Three.\n");
        let pages = pages(&source);

        assert_eq!(pages.len(), 2, "{source:?} gave {pages:?}");
        assert!(pages[0].ends_with("One."), "{source:?} gave {pages:?}");
        assert!(pages[1].starts_with("Two."), "{source:?} gave {pages:?}");
        assert!(pages[1].ends_with("Three."), "{source:?} gave {pages:?}");
    }
}

#[test]
fn a_page_break_that_ends_an_item_moves_the_item_after_it() {
    for (form, first, second, last) in [
        ("", "* ", "* ", "* "),
        ("", ". ", ". ", ". "),
        ("", "a:: ", "b:: ", "c:: "),
        ("[horizontal]\n", "a:: ", "b:: ", "c:: "),
        ("[qanda]\n", "a:: ", "b:: ", "c:: "),
        ("", "* [x] ", "* [ ] ", "* "),
    ] {
        let source =
            format!("{form}{first}One.\n+\n<<<\n\n{second}Two.\n{last}Three.\n+\n<<<\n\nAfter.\n");
        let pages = pages(&source);

        assert_eq!(pages.len(), 3, "{source:?} gave {pages:?}");
        assert!(pages[0].ends_with("One."), "{source:?} gave {pages:?}");
        assert!(pages[1].ends_with("Three."), "{source:?} gave {pages:?}");
        assert_eq!(pages[2], "After.", "{source:?}");
    }
}

#[test]
fn a_page_break_that_opens_a_block_moves_the_block_and_its_title() {
    let pages = pages("Before.\n\n.Its title\n====\n<<<\n\nInside.\n====\n");

    assert_eq!(pages, ["Before.", "Its title Inside."]);
}

#[test]
fn a_page_break_on_the_edge_of_a_block_leaves_no_empty_piece_of_it() {
    let laid_out = layout::render("Before.\n\n====\n<<<\n\nInside.\n\n<<<\n====\n\nAfter.\n");

    assert_eq!(laid_out.len(), 3);
    let boxes: Vec<bool> = laid_out.iter().map(|page| page.boxes > 0).collect();
    assert_eq!(boxes, [false, true, false]);
}

#[test]
fn a_divided_block_is_drawn_on_both_pages() {
    let laid_out = layout::render("****\nOne.\n\n<<<\n\nTwo.\n****\n");

    assert!(laid_out.iter().all(|page| page.boxes > 0));
}

#[test]
fn a_page_break_that_closes_a_block_moves_what_follows_it() {
    assert_eq!(
        pages("****\nInside.\n\n<<<\n****\n\nAfter.\n"),
        ["Inside.", "After."]
    );
}

#[test]
fn a_page_break_with_nothing_on_one_side_of_it_makes_no_blank_page() {
    for source in [
        "====\n<<<\n\nOnly.\n====\n",
        "====\nOnly.\n\n<<<\n====\n",
        "====\n<<<\n====\n\nOnly.\n",
        "* Only.\n+\n<<<\n",
        "<<<\n\n====\n****\n<<<\n\nOnly.\n\n<<<\n****\n<<<\n====\n\n<<<\n",
    ] {
        let pages = pages(source);
        assert!(
            pages.last().unwrap().ends_with("Only."),
            "{source:?}: {pages:?}"
        );
        assert!(
            pages.iter().all(|page| !page.is_empty()),
            "{source:?}: {pages:?}"
        );
    }
}

#[test]
fn breaks_in_a_row_are_one_wherever_they_are_written() {
    assert_eq!(
        pages("One.\n\n====\n<<<\n\n****\n<<<\n\nTwo.\n\n<<<\n\n<<<\n\nThree.\n****\n====\n"),
        ["One.", "Two.", "Three."]
    );
}

#[test]
fn the_contents_of_a_book_have_pages_of_their_own_inside_a_block() {
    let pages = pages(
        "= Title\n:doctype: book\n:toc: macro\n\n== One\n\n\
         ****\nAbove.\n\ntoc::[]\n\nBelow.\n****\n",
    );

    assert_eq!(pages.len(), 4, "{pages:?}");
    assert!(pages[1].ends_with("Above."), "{pages:?}");
    assert!(pages[2].starts_with("Table of Contents"), "{pages:?}");
    assert!(pages[3].starts_with("Below."), "{pages:?}");
}
