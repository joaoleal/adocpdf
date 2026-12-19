//! What a theme asks of text, where the reference corpus cannot show it: lines
//! that break, characters a typeface lacks, and themes that are not the
//! default.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use adocpdf_core::look::HeadingRank;
use adocpdf_core::style::{Color, InlineLook, LetterCase, TextChange};
use adocpdf_core::theme::ThemeId;
use layout::{Page, Run, changed};

/// The runs of each line on `page`, the uppermost line first.
fn runs_by_line(page: &Page) -> Vec<Vec<&Run>> {
    page.lines()
        .iter()
        .map(|line| {
            page.runs
                .iter()
                .filter(|run| (run.y - line.y).abs() < 0.25)
                .collect()
        })
        .collect()
}

fn faces(runs: &[&Run]) -> Vec<String> {
    let mut faces: Vec<_> = runs.iter().map(|run| run.face.clone()).collect();
    faces.dedup();
    faces
}

fn abstract_of(text: &str) -> Vec<Page> {
    layout::render(&format!("[abstract]\n--\n{text}\n--\n"))
}

#[test]
fn the_first_line_of_an_abstract_is_bold_italic_and_the_rest_italic() {
    let text = "The wall was built in three stages over forty years, and every \
                stage was paid for by a different group of people. "
        .repeat(3);
    let pages = abstract_of(&text);
    let lines = runs_by_line(&pages[0]);

    assert!(lines.len() >= 3, "{:?}", pages[0].line_texts());
    assert_eq!(faces(&lines[0]), ["NotoSerif-BoldItalic"]);
    for line in &lines[1..] {
        assert_eq!(faces(line), ["NotoSerif-Italic"]);
    }
    for run in lines.iter().flatten() {
        assert!((run.size - 13.0).abs() < 0.01 && run.color == "5C6266");
    }
    let first = &pages[0].lines()[0];
    assert!(
        (first.right - 547.04).abs() < 0.5,
        "it fills the measure, but ends at {}",
        first.right
    );
}

#[test]
fn an_abstract_that_fits_on_a_line_is_that_line_and_nothing_more() {
    for text in ["Short.", "One line of words, and no more than that."] {
        let pages = abstract_of(text);
        let lines = runs_by_line(&pages[0]);

        assert_eq!(pages[0].line_texts(), [text]);
        assert_eq!(faces(&lines[0]), ["NotoSerif-BoldItalic"]);
    }
}

#[test]
fn a_word_wider_than_the_page_is_divided_across_an_abstract_s_first_lines_as_in_the_reference() {
    let word = "w".repeat(90);
    let pages = abstract_of(&format!("{word} and more."));
    let lines = runs_by_line(&pages[0]);

    let texts = pages[0].line_texts();
    let texts: Vec<_> = texts.iter().map(|line| line.trim_end()).collect();
    // The reference's lines, read from its PDF: as many letters as fit, the
    // first line's in its own face.
    assert_eq!(
        texts,
        ["w".repeat(43), "w".repeat(46), "w and more.".to_owned()]
    );
    assert!(
        faces(&lines[0])
            .iter()
            .all(|face| face == "NotoSerif-BoldItalic")
    );
    assert!(
        faces(&lines[1])
            .iter()
            .all(|face| face == "NotoSerif-Italic")
    );
}

#[test]
fn formatting_across_the_end_of_an_abstract_s_first_line_goes_on_in_the_next() {
    let words = "seven or eight ordinary words for each one of these ".repeat(4);
    let pages = abstract_of(&format!("*{}*", words.trim()));
    let lines = runs_by_line(&pages[0]);

    assert!(lines.len() > 1);
    for line in &lines {
        assert_eq!(faces(line), ["NotoSerif-Bold"], "upright, as in a caption");
    }
    let text = pages[0].line_texts().join(" ");
    let text: Vec<_> = text.split_whitespace().collect();
    assert_eq!(text.join(" "), words.trim());
}

#[test]
fn the_first_line_of_an_abstract_ends_where_its_source_breaks_it() {
    let pages = abstract_of("One. +\nTwo.");
    let lines = runs_by_line(&pages[0]);

    assert_eq!(pages[0].line_texts(), ["One.", "Two."]);
    assert_eq!(faces(&lines[0]), ["NotoSerif-BoldItalic"]);
    assert_eq!(faces(&lines[1]), ["NotoSerif-Italic"]);
}

#[test]
fn an_entry_longer_than_a_line_keeps_clear_of_the_page_numbers() {
    let title =
        "A chapter whose title is a good deal longer than one line of the contents ".repeat(2);
    let pages = layout::render(&format!("= Title\n:toc:\n\n== {title}\n\nText.\n"));
    let number = pages[0]
        .runs
        .iter()
        .find(|run| run.text == "1")
        .expect("the entry has a page number");
    let entry: Vec<_> = pages[0]
        .runs
        .iter()
        .filter(|run| run.y <= number.y && (run.size - 10.5).abs() < 0.01 && run.x < 500.0)
        .collect();

    assert!(entry.iter().any(|run| run.y < number.y - 10.0), "two lines");
    for run in entry.iter().filter(|run| !run.text.contains('.')) {
        assert!(run.right() <= number.x, "{run:?} runs under {number:?}");
    }
}

#[test]
fn characters_the_theme_s_typeface_lacks_come_from_the_last_resort() {
    let pages = layout::render("Words ★ שלום 😀 and words.\n");

    for run in &pages[0].runs {
        let plain = run
            .text
            .chars()
            .all(|letter| letter.is_ascii_alphabetic() || ". ".contains(letter));
        let expected = if plain { "NotoSerif" } else { "DejaVuSans" };
        assert!(
            run.face == expected || run.text.trim().is_empty(),
            "{run:?} is not in {expected}"
        );
    }
    let text = pages[0].text();
    assert!(text.contains('★') && text.contains('😀'), "got: {text}");
}

#[test]
fn a_role_a_theme_styles_sets_the_text_that_has_it() {
    let red = Color::rgb(0xFF, 0, 0);
    let themes = changed(|look| {
        look.roles.insert(
            "big".to_owned(),
            InlineLook {
                text: TextChange {
                    color: Some(red),
                    letter_case: Some(Some(LetterCase::Uppercase)),
                    ..TextChange::default()
                },
                ..InlineLook::default()
            },
        );
    });
    let pages = layout::render_with("[.big]#stop _now_# and go on.\n", &themes);

    for (text, face) in [("STOP", "NotoSerif"), ("NOW", "NotoSerif-Italic")] {
        let run = layout::run_containing(&pages[0], text);
        assert_eq!((run.color.as_str(), run.face.as_str()), ("FF0000", face));
    }
    assert_eq!(layout::run_containing(&pages[0], "go on").color, "333333");
}

#[test]
fn the_room_a_theme_wants_below_a_heading_decides_the_page_it_is_on() {
    // Lines that end about a hundred and fifty points above the foot of the page.
    let lines = "Line.\n\n".repeat(22);
    let source = format!("{lines}== Heading\n\nText.\n");
    let page_of = |room: f64| {
        let themes = changed(|look| {
            look.headings.min_height_after =
                adocpdf_core::style::Distance::from_points(room).unwrap();
        });
        layout::render_with(&source, &themes)
            .iter()
            .position(|page| page.text().contains("Heading"))
            .unwrap()
    };

    assert_eq!(page_of(0.0), 0);
    assert_eq!(page_of(400.0), 1);
}

#[test]
fn the_ranks_of_headings_are_set_one_by_one() {
    let default = layout::built_in_themes();
    let headings = &default.default_theme().look().headings;

    let sizes: Vec<_> = HeadingRank::ALL
        .iter()
        .map(|rank| headings.of(*rank).text.size)
        .collect();
    assert_eq!(sizes.len(), 6);
    assert!(sizes.windows(2).all(|pair| pair[0] != pair[1]), "{sizes:?}");
}

#[test]
fn a_section_whose_theme_only_colours_the_page_has_pages_of_that_colour() {
    let themes = layout::built_in_themes();
    let blue = Color::rgb(0xDD, 0xEE, 0xFF);
    let coloured = themes.default_theme().clone().with_background(Some(blue));
    let themes = themes.with(ThemeId::new("blue").unwrap(), coloured);
    let pages = layout::render_with(
        "== Before\n\nOne.\n\n[theme=blue]\n== Apart\n\nTwo.\n\n== After\n\nThree.\n",
        &themes,
    );

    let found: Vec<_> = pages
        .iter()
        .map(|page| (page.line_texts().join(" "), page.background.as_deref()))
        .collect();
    assert_eq!(
        found,
        [
            ("Before One.".to_owned(), None),
            ("Apart Two.".to_owned(), Some("DDEEFF")),
            ("After Three.".to_owned(), None),
        ]
    );
}

#[test]
fn larger_text_in_a_line_leaves_the_lines_evenly_apart() {
    let words = "word ".repeat(30);
    let pages = layout::render(&format!(
        "{words}[.big]#bigger words# {words}[.small]#smaller words# {words}\n"
    ));
    let lines = pages[0].lines();
    assert!(lines.len() > 4, "{lines:?}");

    let gaps: Vec<f64> = lines.windows(2).map(|pair| pair[1].y - pair[0].y).collect();
    for gap in &gaps {
        assert!((gap - gaps[0]).abs() < 0.01, "{gaps:?}");
    }
}
