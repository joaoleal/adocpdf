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

/// Characters each made of more than one code point.
const CLUSTERS: [(&str, &str); 4] = [
    ("e with a combining acute", "e\u{301}"),
    (
        "a family emoji",
        "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
    ),
    ("a flag", "\u{1F1F5}\u{1F1F9}"),
    ("the Devanagari ki", "\u{915}\u{93F}"),
];

#[test]
fn a_word_wider_than_the_page_is_divided_only_between_whole_characters() {
    let mut cut = Vec::new();
    for (what, cluster) in CLUSTERS {
        let pages = abstract_of(&format!(
            "{}{} and more.",
            "w".repeat(90),
            cluster.repeat(30)
        ));
        let lines = pages[0].line_texts();
        let text: String = pages[0].runs.iter().map(|run| run.text.as_str()).collect();

        assert!(
            lines.len() >= 2,
            "{what}: the word is not divided: {lines:?}"
        );
        if text.matches(cluster).count() != 30 {
            cut.push((what, text.escape_unicode().to_string()));
        }
    }
    assert!(cut.is_empty(), "characters cut in two: {cut:#?}");
}

/// The right edge of the page's text under the default theme, in points.
const RIGHT_MARGIN: f64 = 547.04;

/// Each line of `pages` that runs past the right margin, with its right edge.
fn past_the_margin(pages: &[Page]) -> Vec<(String, f64)> {
    pages
        .iter()
        .flat_map(Page::lines)
        .filter(|line| line.right > RIGHT_MARGIN + 0.01)
        .map(|line| (line.text.escape_unicode().to_string(), line.right))
        .collect()
}

#[test]
fn a_word_of_characters_no_typeface_has_is_divided_inside_the_margin() {
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    let ki = "\u{915}\u{93F}";
    for (what, word) in [
        ("family emoji", family.repeat(40)),
        ("Devanagari", ki.repeat(80)),
    ] {
        for (place, pages) in [
            (
                "a paragraph",
                layout::render(&format!("{word} and more.\n")),
            ),
            ("an abstract", abstract_of(&format!("{word} and more."))),
        ] {
            assert!(pages[0].lines().len() >= 2, "{what} in {place}");
            assert_eq!(past_the_margin(&pages), [], "{what} in {place}");
        }
    }
}

#[test]
fn a_word_in_a_paragraph_is_divided_only_between_whole_characters() {
    for (what, cluster) in [
        ("the Devanagari ki", "\u{915}\u{93F}"),
        ("Thai ko kai with sara i", "\u{E01}\u{E34}"),
        (
            "Thai tho thahan with sara ii and mai ek",
            "\u{E17}\u{E35}\u{E48}",
        ),
    ] {
        let pages = layout::render(&format!("{} and more.\n", cluster.repeat(200)));
        let lines = pages[0].line_texts();
        let first: char = cluster.chars().next().unwrap();

        assert!(lines.len() >= 3, "{what}: {lines:?}");
        let cut: Vec<_> = lines
            .iter()
            .filter(|line| !line.starts_with(first) && !line.starts_with("and"))
            .map(|line| line.escape_unicode().to_string())
            .collect();
        assert_eq!(
            cut,
            Vec::<String>::new(),
            "{what}: lines that begin inside a character"
        );
        assert_eq!(past_the_margin(&pages), [], "{what}");
    }
}

#[test]
fn a_word_of_characters_only_a_fallback_font_has_is_divided_inside_the_margin() {
    let word = "\u{1F468}".repeat(60);
    for (place, body) in [
        ("a paragraph", format!("{word} and more.\n")),
        (
            "an abstract",
            format!("[abstract]\n--\n{word} and more.\n--\n"),
        ),
    ] {
        let pages = layout::render(&format!(
            "= Title\n:pdf-theme: default-with-font-fallbacks\n\n{body}"
        ));
        assert_eq!(past_the_margin(&pages), [], "{place}");
    }
}

/// The pages of an abstract of `text` under a theme whose abstract's first
/// line is in `case`.
fn abstract_in_case(text: &str, case: LetterCase) -> Vec<Page> {
    let themes = changed(|look| look.abstract_block.first_line.letter_case = Some(case));
    layout::render_with(&format!("[abstract]\n--\n{text}\n--\n"), &themes)
}

#[test]
fn a_word_too_wide_only_in_capitals_starts_a_line_of_its_own_after_the_first_word() {
    let pages = abstract_in_case(
        &format!("Short {} and more.", "a".repeat(60)),
        LetterCase::Uppercase,
    );
    let lines = pages[0].line_texts();

    // The reference ends the first line before a word wider than a line.
    assert_eq!(lines[0].trim_end(), "SHORT", "{lines:?}");
    assert_eq!(past_the_margin(&pages), []);
}

#[test]
fn a_first_word_too_wide_only_in_capitals_is_divided_inside_the_margin() {
    let pages = abstract_in_case(
        &format!("{} and more.", "a".repeat(60)),
        LetterCase::Uppercase,
    );
    let lines = pages[0].line_texts();

    assert!(lines.len() >= 2, "{lines:?}");
    assert!(lines[0].starts_with("AAAA"), "{lines:?}");
    assert_eq!(past_the_margin(&pages), []);
}

#[test]
fn a_divided_first_word_is_capitalized_once() {
    let pages = abstract_in_case(
        &format!("{} and more.", "a".repeat(90)),
        LetterCase::Capitalize,
    );
    let lines = pages[0].line_texts();

    assert!(lines.len() >= 2, "{lines:?}");
    assert!(lines[0].starts_with("Aaaa"), "{lines:?}");
    assert_eq!(pages[0].text().matches('A').count(), 1, "{lines:?}");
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

/// Words that fill a line of the default theme and go on to the next.
const WORDS: &str = "Words and more words that fill a line of the page and go on to the next ";

/// `middle` between two runs of [`WORDS`], as one paragraph.
fn among_words(middle: &str) -> String {
    format!("{}{middle} {}", WORDS.repeat(2), WORDS.repeat(2))
}

/// The baselines of `paragraph` set between two plain paragraphs, the one
/// before first and the one after last, in points from the top of the page.
fn baselines(paragraph: &str) -> Vec<f64> {
    let pages = layout::render(&format!(
        "= Mixed\n\nPlain before.\n\n{paragraph}\n\nPlain after.\n"
    ));
    pages[0]
        .lines()
        .iter()
        .skip(1)
        .take_while(|line| line.y < 800.0)
        .map(|line| line.y)
        .collect()
}

/// How far apart each baseline is from the one before it.
fn apart(baselines: &[f64]) -> Vec<f64> {
    baselines.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

/// Within a hundredth of a point or two of `expected`, as read from the
/// reference's PDF.
fn assert_near(found: f64, expected: f64, what: &str) {
    assert!(
        (found - expected).abs() < 0.02,
        "{what}: {found} where {expected} was expected"
    );
}

// The distances below were read from the PDF Asciidoctor PDF 2.3.24 makes of
// the same paragraphs under its default theme. A line of plain text is 15.78
// points below the one above, and a paragraph's first line 27.78 points below
// the last line of the paragraph before.

#[test]
fn a_line_with_larger_text_is_as_far_from_the_one_above_as_the_reference_puts_it() {
    let lines = apart(&baselines(&among_words("[.big]#bigger words#")));

    assert_near(lines[1], 18.64, "the line with the larger text");
    assert_near(lines[2], 15.78, "the line after it");
}

#[test]
fn larger_text_on_the_first_line_is_as_far_from_the_paragraph_above_as_the_reference_puts_it() {
    let lines = apart(&baselines(&format!(
        "[.big]#Bigger words# first, {}",
        WORDS.repeat(3)
    )));

    assert_near(lines[0], 30.02, "the first line");
    assert_near(lines[1], 15.78, "the line after it");
}

#[test]
fn a_line_with_smaller_and_larger_text_is_as_far_from_the_one_above_as_the_reference_puts_it() {
    let lines = apart(&baselines(&among_words("[.small]#small# and [.big]#big#")));

    assert_near(lines[1], 18.64, "the line with both");
}

#[test]
fn a_line_with_smaller_text_leaves_the_lines_evenly_apart() {
    let lines = apart(&baselines(&among_words("[.small]#smaller words#")));

    assert_near(lines[1], 15.78, "the line with the smaller text");
    assert_near(lines[2], 15.78, "the line after it");
}

#[test]
fn inline_code_in_a_line_of_prose_leaves_every_baseline_where_the_reference_has_it() {
    let lines = apart(&baselines(&among_words("`code`")));

    assert_near(lines[0], 27.78, "the first line");
    for line in &lines[1..lines.len() - 1] {
        assert_near(*line, 15.78, "a line after it");
    }
    assert_near(lines[lines.len() - 1], 27.78, "the paragraph after");
}

#[test]
fn a_paragraph_of_nothing_but_code_is_a_little_further_from_the_one_above_than_the_reference_puts_it()
 {
    let lines = apart(&baselines("`only code here`"));

    // The reference sets it 25.59 points below; the approved difference "The
    // first and last lines of a paragraph that mixes faces" puts it 0.95
    // further.
    assert_near(lines[0], 25.59 + 0.95, "the line of code");
    assert_near(lines[1], 26.19, "the paragraph after it");
}

#[test]
fn the_paragraph_after_larger_text_starts_a_little_lower_than_the_reference_puts_it() {
    let lines = apart(&baselines(&format!(
        "[.big]#Bigger words# first, {}",
        WORDS.repeat(3)
    )));

    // 27.78 in the reference: the paragraph's last line ends as deep as its
    // larger text reaches.
    assert_near(lines[lines.len() - 1], 27.78 + 0.61, "the paragraph after");
}

#[test]
fn a_paragraph_with_larger_text_on_its_last_line_starts_a_little_higher_than_the_reference_puts_it()
{
    let lines = apart(&baselines(&format!(
        "{}and [.big]#big at the end#",
        WORDS.repeat(3)
    )));

    // 27.78 in the reference: the first line reaches only as deep as the
    // paragraph's larger text, which is on its last.
    assert_near(lines[0], 27.78 - 0.61, "the first line");
    assert_near(lines[lines.len() - 2], 18.63, "the last line");
    assert_near(lines[lines.len() - 1], 28.40, "the paragraph after");
}

#[test]
fn base_theme_first_lines_are_as_far_down_as_the_specification_puts_them() {
    let pages = layout::render(
        "= T\n:pdf-theme: base\n\nplain one\n\nplain two\n\n*bold three*\n\nplain four\n\n\
         `code five`\n\nplain six\n\nplain *bold* seven\n",
    );
    let lines: Vec<f64> = pages[0].lines()[1..8].iter().map(|line| line.y).collect();
    let lines = apart(&lines);
    let near = |found: f64, expected: f64, what: &str| {
        assert!(
            (found - expected).abs() < 0.05,
            "{what}: {found} where {expected} was expected"
        );
    };

    // Read from the reference's PDF under its base theme: 27.67 points from
    // one paragraph of Helvetica to the next, and 26.60 to a paragraph of
    // Courier. The first line of a paragraph with bold Helvetica on it is
    // lower by what bold reaches above regular, line gap included, and a
    // paragraph of nothing but code by the spread of the faces' descents and
    // line gaps: the approved difference "The first and last lines of a
    // paragraph that mixes faces".
    near(lines[0], 27.67, "plain after plain");
    near(lines[1], 27.67 + 0.39, "a paragraph of bold");
    near(lines[2], 27.67, "plain after bold");
    near(lines[3], 26.60 + 0.45, "a paragraph of code");
    near(lines[4], 27.08, "plain after code");
    near(lines[5], 27.67 + 0.40, "bold on a first line of prose");
}
