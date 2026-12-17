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

const WITH_CONTENTS: &str = "= Title\n:doctype: book\n:sectnums:\n:partnums:\n:toc:\n\n\
                             = Start\n\n== One\n\nWords.\n\n=== Inner\n\nWords.\n\n\
                             ==== Innermost\n\nWords.\n\n[discrete]\n== Aside\n\nWords.\n\n\
                             [appendix]\n== Extra\n\nWords.\n";

/// The entries of the contents on `page`, each as its text and its page
/// number, without the leader between them.
fn entries(page: &layout::Page) -> Vec<(String, String)> {
    page.line_texts()
        .iter()
        .filter_map(|line| {
            let (text, rest) = line.split_once(". . ")?;
            let number = rest.trim_start_matches(['.', ' ']);
            Some((text.trim().to_owned(), number.trim().to_owned()))
        })
        .collect()
}

fn entry(text: &str, page: &str) -> (String, String) {
    (text.to_owned(), page.to_owned())
}

#[test]
fn the_contents_lists_each_heading_with_its_page_and_no_signifier() {
    let pages = layout::render(WITH_CONTENTS);

    assert_eq!(pages[0].line_texts(), ["Title"]);
    assert_eq!(pages[1].line_texts()[0], "Table of Contents");
    assert_eq!(
        entries(&pages[1]),
        [
            entry("I: Start", "1"),
            entry("1. One", "2"),
            entry("1.1. Inner", "2"),
            entry("Appendix A: Extra", "3"),
        ]
    );
    assert_eq!(pages[1].line_texts().len(), 5, "and nothing else");
    assert!(
        pages[3].line_texts().contains(&"Chapter 1. One".to_owned()),
        "the heading keeps its signifier"
    );
}

#[test]
fn each_level_of_the_contents_is_set_further_in_and_at_the_size_of_text() {
    let pages = layout::render(WITH_CONTENTS);
    let run = |text: &str| layout::run_containing(&pages[1], text).clone();
    let body = layout::run_containing(&pages[3], "Words").size;

    assert!(run("Start").x < run("One").x);
    assert!(run("One").x < run("Inner").x);
    for text in ["Start", "One", "Inner"] {
        assert!((run(text).size - body).abs() < f64::EPSILON, "{text}");
    }
}

#[test]
fn the_pdf_outline_keeps_what_the_contents_leaves_out() {
    assert_eq!(
        layout::bookmarks(WITH_CONTENTS),
        [
            (1, "Table of Contents".to_owned()),
            (1, "Part I: Start".to_owned()),
            (2, "Chapter 1. One".to_owned()),
            (3, "1.1. Inner".to_owned()),
            (4, "1.1.1. Innermost".to_owned()),
            (2, "Appendix A: Extra".to_owned()),
        ]
    );
}

#[test]
fn the_document_chooses_how_deep_the_contents_goes_and_its_title() {
    let source = "= Title\n:toc:\n:toclevels: 1\n:toc-title: Contents\n\n\
                  == One\n\nWords.\n\n=== Inner\n\nWords.\n\n== Two\n\nWords.\n";
    let page = &layout::render(source)[0];

    assert_eq!(page.line_texts()[..2], ["Title", "Contents"]);
    assert_eq!(entries(page), [entry("One", "1"), entry("Two", "1")]);
}

#[test]
fn a_contents_placed_by_macro_is_where_the_macro_is() {
    let source = "= Title\n:toc: macro\n\n== One\n\nWords.\n\ntoc::[]\n\n== Two\n\nMore.\n";
    let lines = layout::render(source)[0].line_texts();
    let place = |text: &str| lines.iter().position(|line| line == text).unwrap();

    assert!(place("Words.") < place("Table of Contents"));
    assert!(place("Table of Contents") < place("More."));
}

#[test]
fn a_contents_inside_a_block_of_a_book_is_set_there_on_its_own_page() {
    let source = "= Title\n:doctype: book\n:toc: macro\n\n== One\n\n\
                  ****\nBefore.\n\ntoc::[]\n\nAfter.\n****\n";
    let pages = layout::render(source);

    assert_eq!(pages.len(), 4);
    assert_eq!(entries(&pages[2]), [entry("One", "1")]);
}

#[test]
fn formatting_in_a_heading_is_kept_in_its_entry() {
    let source = "= Title\n:toc:\n\n== A *Bold* Step\n\nWords.\n";
    let page = &layout::render(source)[0];
    let weights: Vec<u16> = page
        .runs
        .iter()
        .filter(|run| run.text.contains("Bold"))
        .map(|run| run.weight)
        .collect();

    assert_eq!(weights.len(), 2, "the entry and the heading");
    assert!(weights[0] > layout::run_containing(page, "Words").weight);
    assert_eq!(entries(page), [entry("A Bold Step", "1")]);
}

#[test]
fn a_document_with_a_contents_renders_to_the_same_bytes_every_time() {
    assert_eq!(layout::pdf(WITH_CONTENTS), layout::pdf(WITH_CONTENTS));
}

#[test]
fn a_discrete_heading_leaves_the_outline_around_it_alone() {
    let source = "= Title\n\n== One\n\n=== Inner\n\n[discrete]\n== Aside\n\nWords.\n\n\
                  ==== Innermost\n\n=== Next\n";

    assert_eq!(
        layout::bookmarks(source),
        [
            (1, "One".to_owned()),
            (2, "Inner".to_owned()),
            (3, "Innermost".to_owned()),
            (2, "Next".to_owned()),
        ]
    );
}

#[test]
fn a_heading_that_skips_a_level_is_beside_the_contents_in_the_outline() {
    let source = "= Title\n:toc:\n\n=== Deep\n\nWords.\n\n== A\n\nWords.\n\n==== Far\n\nWords.\n";

    assert_eq!(
        layout::bookmarks(source),
        [
            (1, "Table of Contents".to_owned()),
            (1, "Deep".to_owned()),
            (1, "A".to_owned()),
            (2, "Far".to_owned()),
        ]
    );
}

#[test]
fn the_sections_of_an_article_nest_under_a_level_0_heading() {
    let source = "= Title\n:toc:\n:sectnums:\n\n= Zero\n\n== A\n\nWords.\n\n=== B\n\nWords.\n";

    assert_eq!(
        layout::bookmarks(source),
        [
            (1, "Table of Contents".to_owned()),
            (1, "Zero".to_owned()),
            (2, "1. A".to_owned()),
            (3, "1.1. B".to_owned()),
        ]
    );
    let page = &layout::render(source)[0];
    let left = |text| layout::run_containing(page, text).x;
    assert!(left("Zero") < left("1. A") && left("1. A") < left("1.1. B"));
}

#[test]
fn a_special_section_at_level_0_is_beside_the_sections_under_it() {
    for attributes in ["[appendix]", "[appendix,theme=wide]"] {
        let source =
            format!("= Title\n:doctype: book\n\n{attributes}\n= X\n\nWords.\n\n== next\n\nMore.\n");

        assert_eq!(
            layout::bookmarks(&source),
            [(1, "Appendix A: X".to_owned()), (1, "next".to_owned())],
            "{attributes}"
        );
        let widths: Vec<bool> = layout::render_with(&source, &layout::built_in_themes())
            .iter()
            .map(|page| page.width > page.height)
            .collect();
        let wide = attributes.contains("wide");
        assert_eq!(widths, [false, wide, false], "{attributes}");
    }
}

#[test]
fn any_number_of_spans_and_authors_renders() {
    let spans = "*a* _b_ ".repeat(3_000);
    layout::pdf(&format!("= Title\n\n{spans}\n"));

    let authors = vec!["Ann Author <a@b.c>"; 5_000].join("; ");
    layout::pdf(&format!("= Title\n{authors}\n:doctype: book\n\nBody.\n"));
}

#[test]
fn a_part_s_numeral_is_in_the_heading_the_contents_and_the_outline() {
    let source = "= Title\n:doctype: book\n:sectnums:\n:partnums:\n:toc:\n\n\
                  = P\n\n=== Deep One\n\nWords.\n\n= Q\n\n=== Deep Two\n\nWords.\n";
    let pages = layout::render(source);

    let listed: Vec<String> = entries(&pages[1])
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    assert_eq!(listed, ["I: P", "I.1. Deep One", "II: Q", "II.1. Deep Two"]);
    assert!(pages[2].text().contains("I.1. Deep One"));
    let outline: Vec<String> = layout::bookmarks(source)
        .into_iter()
        .map(|(_, title)| title)
        .collect();
    assert!(
        outline.contains(&"II.1. Deep Two".to_owned()),
        "{outline:?}"
    );
}

#[test]
fn a_preface_begins_a_page_under_its_title_and_is_in_the_contents() {
    let source = "= Title\n:doctype: book\n:toc:\n:sectnums:\n:preface-title: Foreword\n\n\
                  Before.\n\n== One\n\nText.\n";
    let pages = layout::render(source);

    assert_eq!(
        entries(&pages[1]),
        [entry("Foreword", "1"), entry("1. One", "2")]
    );
    assert_eq!(pages[2].line_texts(), ["Foreword", "Before."]);
    assert_eq!(
        layout::run_containing(&pages[2], "Foreword").size.to_bits(),
        layout::run_containing(&pages[3], "One").size.to_bits(),
        "set as a chapter"
    );
}

#[test]
fn a_divided_heading_has_two_lines_on_the_page_and_one_in_the_outline() {
    let source = "= Title\n:toc:\n:sectnums:\n:title-separator: :\n\n\
                  == Storms: A history\n\nText.\n\n== Calm\n\nText.\n";
    let page = &layout::render(source)[0];
    let lines = page.lines();
    let line = |text: &str| lines.iter().rfind(|line| line.text == text).unwrap();

    let (main, subtitle) = (line("1. Storms"), line("A history"));
    assert!(main.y < subtitle.y, "beneath it");
    assert!(main.size > subtitle.size, "and smaller");
    assert!(
        (main.size - line("2. Calm").size).abs() < 1e-6,
        "the main title is as large as any other"
    );
    assert_eq!(
        entries(page),
        [entry("1. Storms: A history", "1"), entry("2. Calm", "1")]
    );
    assert_eq!(
        layout::bookmarks(source),
        [
            (1, "Table of Contents".to_owned()),
            (1, "1. Storms: A history".to_owned()),
            (1, "2. Calm".to_owned()),
        ]
    );
}

#[test]
fn a_contents_deep_inside_other_blocks_renders() {
    let mut nested = "toc::[]\n".to_owned();
    for depth in 0..20 {
        // Alternating delimiters, each longer than those inside it.
        let delimiter = ["=", "*"][depth % 2].repeat(4 + depth);
        nested = format!("{delimiter}\n{nested}{delimiter}\n");
    }
    for doctype in ["article", "book"] {
        let source =
            format!("= Title\n:doctype: {doctype}\n:toc: macro\n\n== One\n\nText.\n\n{nested}");
        let pages = layout::render(&source);
        let listed = pages
            .iter()
            .flat_map(layout::Page::line_texts)
            .filter(|line| line.contains("One"))
            .count();
        assert_eq!(listed, 2, "{doctype}: in the text and in the contents");
    }
}
