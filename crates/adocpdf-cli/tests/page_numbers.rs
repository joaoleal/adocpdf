//! The number of each page: at its foot, in the table of contents and in the
//! label a PDF viewer shows for it.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use adocpdf_core::look::VerticalAlignment;

/// A book of a title page, a page of contents, and two chapters of which the
/// first has two pages.
fn book(entries: &str) -> String {
    format!(
        "= Title\n:doctype: book\n:toc:\n{entries}\n\
         == One\n\nText.\n\n<<<\n\nMore.\n\n== Two\n\nText.\n"
    )
}

/// An article of three pages.
fn article(entries: &str) -> String {
    format!("= Title\n{entries}\nOne.\n\n<<<\n\nTwo.\n\n<<<\n\nThree.\n")
}

/// What is at the foot of each page.
fn footers(source: &str) -> Vec<String> {
    layout::render(source)
        .iter()
        .map(|page| page.footer.iter().map(|run| run.text.as_str()).collect())
        .collect()
}

/// The numbers the contents gives its entries.
fn listed(source: &str) -> Vec<String> {
    layout::render(source)[1]
        .line_texts()
        .iter()
        .skip(1)
        .map(|line| {
            line.rsplit(|character: char| !character.is_alphanumeric())
                .next()
                .unwrap()
                .to_owned()
        })
        .collect()
}

#[test]
fn a_book_counts_its_pages_from_the_body() {
    let source = book("");

    assert_eq!(layout::page_labels(&source), ["i", "ii", "1", "2", "3"]);
    assert_eq!(footers(&source), ["", "", "1", "2", "3"]);
    assert_eq!(listed(&source), ["1", "3"]);
}

#[test]
fn a_book_may_count_its_pages_from_somewhere_else() {
    for (place, labels, entries) in [
        ("title", ["1", "2", "3", "4", "5"], ["3", "5"]),
        ("cover", ["1", "2", "3", "4", "5"], ["3", "5"]),
        ("toc", ["i", "1", "2", "3", "4"], ["2", "4"]),
        ("after-toc", ["i", "ii", "1", "2", "3"], ["1", "3"]),
        ("2", ["i", "ii", "iii", "1", "2"], ["iii", "2"]),
    ] {
        let source = book(&format!(":page-numbering-start-at: {place}\n"));

        assert_eq!(layout::page_labels(&source), labels, "{place}");
        assert_eq!(listed(&source), entries, "{place}");
        assert_eq!(
            footers(&source),
            ["", "", labels[2], labels[3], labels[4]],
            "{place}"
        );
    }
}

#[test]
fn contents_asked_for_by_macro_are_in_the_body_wherever_they_are() {
    let book = |entries: &str| {
        format!(
            "= Title\n:doctype: book\n:toc: macro\n{entries}\ntoc::[]\n\n\
             == One\n\nText.\n\n== Two\n\nText.\n"
        )
    };
    let article = |entries: &str| book(entries).replace("doctype: book", "title-page:");

    for (source, last) in [(book(""), ["2", "3"]), (article(""), ["2", "2"])] {
        assert_eq!(layout::page_labels(&source)[..3], ["i", "1", "2"]);
        assert_eq!(footers(&source)[..3], ["", "1", "2"]);
        assert_eq!(listed(&source), last);
    }

    let second = book(":page-numbering-start-at: 2\n");
    assert_eq!(layout::page_labels(&second), ["i", "ii", "1", "2"]);
    assert_eq!(footers(&second), ["", "ii", "1", "2"]);

    let after = book(":running-content-start-at: after-toc\n");
    assert_eq!(footers(&after), ["", "", "2", "3"]);
    let from = book(":running-content-start-at: toc\n");
    assert_eq!(footers(&from), ["", "1", "2", "3"]);
}

#[test]
fn a_count_from_a_title_page_that_is_not_there_is_from_the_first_page() {
    for contents in [":toc: macro\n", ":toc: preamble\n", ":toc:\n", ""] {
        let source = format!(
            ":doctype: book\n:page-numbering-start-at: title\n{contents}\n\
             Before.\n\n== One\n\ntoc::[]\n\n== Two\n"
        );
        assert_eq!(
            layout::page_labels(&source)[..3],
            ["1", "2", "3"],
            "{contents:?}"
        );
    }
}

#[test]
fn a_footer_asked_for_from_the_cover_starts_at_the_body() {
    let cover = book(":running-content-start-at: cover\n");
    assert_eq!(footers(&cover), ["", "", "1", "2", "3"]);

    // And the count with it, as in Asciidoctor PDF.
    let both = book(":running-content-start-at: cover\n:page-numbering-start-at: title\n");
    assert_eq!(layout::page_labels(&both), ["i", "ii", "1", "2", "3"]);
}

#[test]
fn the_footer_may_start_somewhere_else_and_shows_the_same_numbers() {
    assert_eq!(
        footers(&book(":running-content-start-at: title\n")),
        ["i", "ii", "1", "2", "3"]
    );
    assert_eq!(
        footers(&book(":running-content-start-at: toc\n")),
        ["", "ii", "1", "2", "3"]
    );
    assert_eq!(
        footers(&book(":running-content-start-at: 2\n")),
        ["", "", "", "2", "3"]
    );
}

#[test]
fn an_article_counts_every_page_unless_told_which_is_the_first() {
    assert_eq!(layout::page_labels(&article("")), ["1", "2", "3"]);
    assert_eq!(footers(&article("")), ["1", "2", "3"]);

    let later = article(":page-numbering-start-at: 2\n");
    assert_eq!(layout::page_labels(&later), ["i", "1", "2"]);
    assert_eq!(footers(&later), ["i", "1", "2"]);
}

#[test]
fn a_count_that_starts_past_the_last_page_never_starts() {
    let source = article(":page-numbering-start-at: 9\n");

    assert_eq!(layout::page_labels(&source), ["i", "ii", "iii"]);
    assert_eq!(footers(&source), ["i", "ii", "iii"]);
}

#[test]
fn the_number_is_on_the_right_of_an_odd_page_and_the_left_of_an_even_one() {
    let pages = layout::render(&article(""));
    let (first, second) = (&pages[0].footer[0], &pages[1].footer[0]);

    assert!(first.x > pages[0].width / 2.0, "at {}", first.x);
    assert!(second.x < pages[1].width / 2.0, "at {}", second.x);
    let text = layout::run_containing(&pages[1], "Two");
    assert!(
        (second.x - text.x - 1.0).abs() < 0.1,
        "a point in from the margin, which is the footer's padding"
    );
    assert!(second.size < text.size);
}

#[test]
fn a_document_may_do_without_the_footer() {
    for entry in [":nofooter:\n", ":pagenums!:\n"] {
        let source = book(entry);

        assert!(footers(&source).iter().all(String::is_empty), "{entry:?}");
        assert_eq!(listed(&source), ["1", "3"], "{entry:?}");
        assert_eq!(layout::page_labels(&source), ["i", "ii", "1", "2", "3"]);
    }
}

#[test]
fn a_section_in_another_theme_keeps_the_document_s_footer() {
    let source = "= Title\n\nOne.\n\n[theme=large-print]\n== Two\n\n<<<\n\nText.\n\n\
                  [theme=wide]\n== Three\n\nText.\n";
    let pages = layout::render_with(source, &layout::built_in_themes());

    let sizes: Vec<f64> = pages.iter().map(|page| page.footer[0].size).collect();
    assert_eq!(footers_of(&pages), ["1", "2", "3"]);
    assert!(
        sizes.iter().all(|size| (size - sizes[0]).abs() < 1e-6),
        "got {sizes:?}"
    );
}

fn footers_of(pages: &[layout::Page]) -> Vec<String> {
    pages
        .iter()
        .map(|page| page.footer[0].text.clone())
        .collect()
}

#[test]
fn a_footer_in_the_middle_or_at_the_bottom_stands_where_the_reference_puts_it() {
    // Asciidoctor PDF 2.3.24, a theme extending `default` with `footer:
    // vertical-align:` set: the page number's baseline from the top of the page.
    for (alignment, reference) in [
        (VerticalAlignment::Middle, 833.44),
        (VerticalAlignment::Bottom, 839.26),
    ] {
        let themes = layout::changed(|look| look.footer.alignment = alignment);
        let pages = layout::render_with("= Doc\n\na\n", &themes);
        let number = &pages[0].footer[0];

        assert!(
            (number.y - reference).abs() < 0.5,
            "{alignment:?}: at {}, and the reference at {reference}",
            number.y
        );
    }
}
