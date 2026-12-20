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

/// A page for each entry: its text, and whether a block is drawn on it.
fn pages_and_boxes(source: &str) -> Vec<(String, bool)> {
    layout::render(source)
        .iter()
        .map(|page| (page.line_texts().join(" "), page.boxes > 0))
        .collect()
}

#[test]
fn a_page_break_that_opens_a_block_moves_it_and_then_divides_it() {
    for (title, left_behind) in [("", ""), (".Title\n", "Title")] {
        for delimiter in ["====", "****"] {
            let source = format!(
                "Before.\n\n{title}{delimiter}\n<<<\n\nInside.\n\n<<<\n{delimiter}\n\nAfter.\n"
            );
            assert_eq!(
                pages_and_boxes(&source),
                [
                    ("Before.".to_owned(), false),
                    (left_behind.to_owned(), true),
                    ("Inside.".to_owned(), true),
                    ("After.".to_owned(), false),
                ],
                "{source:?}"
            );
        }
    }
    assert_eq!(
        pages("Before.\n\n--\n<<<\n\nInside.\n--\n"),
        ["Before.", "Inside."],
        "an open block draws nothing to leave behind"
    );
}

#[test]
fn a_block_holding_only_a_page_break_has_a_page_to_itself() {
    for (block, drawn) in [
        ("====\n<<<\n====", ("", true)),
        ("****\n<<<\n****", ("", true)),
        ("____\n<<<\n____", ("", true)),
        ("[NOTE]\n====\n<<<\n====", ("NOTE", true)),
        (".Title\n====\n<<<\n====", ("Title", true)),
        (".Title\n****\n<<<\n****", ("Title", true)),
        (".Title\n--\n<<<\n--", ("Title", false)),
        (".Title\n____\n<<<\n____", ("Title", true)),
    ] {
        let alone = (drawn.0.to_owned(), drawn.1);
        let page = |text: &str| (text.to_owned(), false);

        let between = format!("Before.\n\n{block}\n\nAfter.\n");
        assert_eq!(
            pages_and_boxes(&between),
            [page("Before."), alone.clone(), page("After.")],
            "{block:?}"
        );
        let last = format!("Before.\n\n{block}\n");
        assert_eq!(
            pages_and_boxes(&last),
            [page("Before."), alone.clone()],
            "{block:?}"
        );
        let first = format!("= T\n:title-page:\n\n{block}\n\nAfter.\n");
        assert_eq!(
            pages_and_boxes(&first),
            [page("T"), alone, page("After.")],
            "{block:?}"
        );
        assert_eq!(layout::page_labels(&first), ["i", "1", "2"]);
    }
}

#[test]
fn an_open_block_holding_only_a_page_break_is_that_break() {
    assert_eq!(
        pages("Before.\n\n--\n<<<\n--\n\nAfter.\n"),
        ["Before.", "After."]
    );
    assert_eq!(pages("Before.\n\n--\n<<<\n--\n"), ["Before."]);
    assert_eq!(
        pages("= T\n:title-page:\n\n--\n<<<\n--\n\nAfter.\n"),
        ["T", "After."]
    );
}

#[test]
fn an_abstract_with_a_title_stays_where_it_is() {
    let source = |body: &str| format!("Before.\n\n.Title\n[abstract]\n--\n{body}\n--\n\nAfter.\n");

    assert_eq!(
        pages(&source("<<<\n\nInside.")),
        ["Before. Title", "Inside. After."]
    );
    assert_eq!(pages(&source("<<<")), ["Before. Title", "After."]);
    assert_eq!(
        pages(&source("====\n<<<\n====\n\nInside.")),
        ["Before. Title", "", "Inside. After."]
    );
}

#[test]
fn an_admonition_with_a_title_stays_where_it_is() {
    for (body, rest) in [("<<<", "After."), ("<<<\n\nInside.", "Inside. After.")] {
        let source = format!("Before.\n\n.Title\n[NOTE]\n====\n{body}\n====\n\nAfter.\n");
        assert_eq!(pages(&source), ["Before. Title NOTE", rest]);
    }
}

#[test]
fn who_a_quotation_is_from_goes_after_the_break_that_ends_it() {
    assert_eq!(
        pages("[quote,Ann]\n____\nSaid.\n\n<<<\n____\n\nAfter.\n"),
        ["Said.", "\u{2014} Ann After."]
    );
}

#[test]
fn a_marker_stays_where_it_is_when_its_item_begins_with_a_page_break() {
    for (form, first, second, marker) in [
        ("", "* ", "* ", "\u{2022}"),
        ("", ". ", ". ", "1."),
        ("", "a:: ", "b:: ", "a"),
        ("[horizontal]\n", "a:: ", "b:: ", "a"),
        ("[qanda]\n", "a:: ", "b:: ", "1.a"),
        ("", "* [x] ", "* [ ] ", "\u{2611}"),
    ] {
        let item =
            |held: &str| format!("Before.\n\n{form}{first}{{empty}}\n+\n{held}\n{second}Last.\n");
        let text = |source: &str| -> Vec<String> {
            pages(source)
                .iter()
                .map(|page| page.trim().to_owned())
                .collect()
        };

        let divided = text(&item("<<<\n+\nInside."));
        assert_eq!(divided.len(), 2, "{form}{first}: {divided:?}");
        assert_eq!(divided[0], format!("Before. {marker}"));
        assert!(divided[1].starts_with("Inside."), "{divided:?}");

        let ended = text(&item("<<<"));
        assert_eq!(ended.len(), 2, "{form}{first}: {ended:?}");
        assert_eq!(ended[0], format!("Before. {marker}"));

        let boxed = text(&item("====\n<<<\n===="));
        assert_eq!(boxed.len(), 3, "{form}{first}: {boxed:?}");
        assert_eq!(boxed[0], format!("Before. {marker}"));
        assert_eq!(boxed[1], "");
    }
}

#[test]
fn a_divided_block_is_drawn_on_both_pages() {
    let laid_out = layout::render("****\nOne.\n\n<<<\n\nTwo.\n****\n");

    assert!(laid_out.iter().all(|page| page.boxes > 0));
}

#[test]
fn a_divided_block_is_drawn_down_to_the_foot_of_the_page() {
    for source in [
        "****\nOne.\n\n<<<\n\nTwo.\n****\n",
        "****\n<<<\n\nTwo.\n****\n",
        "****\n* One.\n+\n--\nMore.\n\n<<<\n\nTwo.\n--\n****\n",
    ] {
        let laid_out = layout::render(source);
        let page = &laid_out[0];

        assert!(
            page.boxes_end > page.height * 0.9,
            "{source:?}: {} of {}",
            page.boxes_end,
            page.height
        );
        assert!(laid_out[1].boxes_end < page.height * 0.2, "{source:?}");
    }
}

#[test]
fn a_page_break_that_closes_a_block_moves_what_follows_it() {
    assert_eq!(
        pages("****\nInside.\n\n<<<\n****\n\nAfter.\n"),
        ["Inside.", "After."]
    );
}

#[test]
fn a_page_break_with_nothing_to_divide_makes_no_blank_page() {
    for source in [
        "====\nOnly.\n\n<<<\n====\n",
        "--\n<<<\n\nOnly.\n--\n",
        "--\n<<<\n--\n\nOnly.\n",
        "* Only.\n+\n<<<\n",
        "<<<\n\n--\n====\nOnly.\n\n<<<\n====\n\n<<<\n--\n\n<<<\n",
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
        pages("One.\n\n--\n<<<\n\n<<<\n\nTwo.\n\n<<<\n\n<<<\n--\n\n<<<\n\nThree.\n"),
        ["One.", "Two.", "Three."]
    );
    assert_eq!(
        pages("One.\n\n====\n<<<\n\n<<<\n\nTwo.\n\n<<<\n\n<<<\n====\n\n<<<\n\nThree.\n"),
        ["One.", "", "Two.", "Three."]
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

#[test]
fn the_contents_inside_a_block_is_in_its_box_and_leaves_no_empty_one() {
    // Asciidoctor PDF draws no box around the contents, and adds a page with
    // nothing but an empty box.
    let pages = pages_and_boxes(
        "= Title\n:doctype: book\n:toc: macro\n\n== One\n\n\
         ====\nAbove.\n\ntoc::[]\n\nBelow.\n====\n",
    );

    assert_eq!(pages.len(), 4, "{pages:?}");
    for (text, has_box) in &pages[1..] {
        assert!(has_box, "no box around {text:?}");
        assert!(!text.is_empty(), "{pages:?}");
    }
}

#[test]
fn a_block_title_at_the_foot_of_a_page_goes_to_the_next_with_its_block() {
    // Every place on a page, so that one of them puts the title last.
    for before in 20..60 {
        let source = format!(
            "{}.The title\n----\nfirst row\nsecond row\n----\n",
            "A line.\n\n".repeat(before)
        );
        let pages = layout::render(&source);
        let page_of = |text: &str| {
            pages
                .iter()
                .position(|page| page.line_texts().iter().any(|line| line.contains(text)))
        };

        assert_eq!(
            page_of("The title"),
            page_of("first row"),
            "after {before} lines"
        );
    }
}
