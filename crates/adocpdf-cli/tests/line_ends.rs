//! Where a line may end inside a run of text with no space in it.
//!
//! The reference cuts text into tokens and ends a line only between them; the
//! engine ends one wherever Unicode's line-breaking rules allow. These tests
//! set two characters side by side, between words too long to share a line,
//! and read where the engine ended the line.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use std::fmt::Write as _;

/// Characters to set side by side: letters of several scripts, figures, every
/// ASCII mark, the dashes, quotes and spaces the parser makes, and ideographs.
const CHARACTERS: &str = "n1!\"#$%&'()*,-./:;<=>?@[\\^_`{|}~\u{a0}\u{ad}\u{2009}\u{2010}\
                          \u{2011}\u{2013}\u{2014}\u{2018}\u{2019}\u{201c}\u{201d}\u{2026}\
                          \u{b7}\u{2022}\u{a9}\u{b0}\u{20ac}\u{a3}\u{d7}\u{2192}\u{ab}\u{bb}\
                          \u{a7}\u{2032}\u{200b}\u{3001}\u{3002}\u{5b57}\u{3042}\u{ac00}\
                          \u{e9}\u{3b1}\u{416}\u{5d0}\u{627}\u{915}\u{2605}+]";

/// Half of the run the two characters are set in.
fn word() -> String {
    "o".repeat(22)
}

/// Words before the run, which leave room on the first line for the half of
/// it up to either of the two characters, and not for all of it.
fn before_the_run() -> String {
    "x ".repeat(33)
}

/// The places the reference may end a line in `text`, a run with no space,
/// as character offsets: Prawn's own token pattern, matched as Ruby matches
/// it, leftmost alternative first.
fn reference_ends(text: &[char]) -> Vec<usize> {
    let breaking = |letter: char| matches!(letter, ' ' | '\t' | '\u{200b}' | '\u{ad}' | '-');
    let spacing = |letter: char| matches!(letter, ' ' | '\t' | '\u{200b}');
    let run = |from: usize, within: &dyn Fn(char) -> bool| {
        text[from..]
            .iter()
            .take_while(|&&letter| within(letter))
            .count()
    };
    let mut ends = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let word = run(at, &|letter| !breaking(letter));
        let length = if word > 0 && text.get(at + word) == Some(&'\u{ad}') {
            word + 1
        } else if word > 0 && text.get(at + word) == Some(&'-') {
            word + run(at + word, &|letter| letter == '-')
        } else if word > 0 {
            word
        } else if spacing(text[at]) {
            run(at, &spacing)
        } else if text[at] == '-' {
            let hyphens = run(at, &|letter| letter == '-');
            hyphens + run(at + hyphens, &|letter| !breaking(letter))
        } else {
            1
        };
        at += length;
        if at < text.len() {
            ends.push(at);
        }
    }
    ends
}

/// The paragraphs of `pages`, each as its lines.
fn paragraphs(pages: &[layout::Page]) -> Vec<Vec<String>> {
    let mut paragraphs: Vec<Vec<String>> = Vec::new();
    for page in pages {
        let mut above: Option<f64> = None;
        for line in page.lines() {
            let apart = above.is_none_or(|y| line.y - y > 20.0);
            if apart {
                paragraphs.push(Vec::new());
            }
            paragraphs.last_mut().unwrap().push(line.text);
            above = Some(line.y);
        }
    }
    paragraphs
}

/// Without the characters a line drops where it ends, or that are not drawn.
fn visible(line: &str) -> String {
    line.chars()
        .filter(|letter| !matches!(letter, '\u{ad}' | '\u{200b}' | '\u{2060}'))
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[test]
fn a_line_ends_between_two_characters_only_where_the_reference_ends_one() {
    let word = word();
    let words = before_the_run();
    let characters: Vec<char> = CHARACTERS.chars().collect();
    let mut runs = Vec::new();
    let mut source = String::from("= Pairs\n:pdf-theme: default-with-font-fallbacks\n\n");
    for &before in &characters {
        for &after in &characters {
            // The pair goes through as it is written, in a passthrough that
            // neither of its characters can end.
            let (open, close) = if before == ']' || after == ']' {
                ("+++", "+++")
            } else {
                ("pass:[", "]")
            };
            if open == "+++" && (before == '+' || after == '+') {
                continue;
            }
            let run = format!("{word}{before}{after}{word}");
            write!(source, "{words}{open}{run}{close}\n\n").unwrap();
            runs.push(run);
        }
    }

    let paragraphs = paragraphs(&layout::render(&source));
    let paragraphs = &paragraphs[1..];
    assert_eq!(paragraphs.len(), runs.len(), "one paragraph for each pair");

    let mut wrong = Vec::new();
    for (run, lines) in runs.iter().zip(paragraphs) {
        let text: Vec<char> = run.chars().collect();
        let first = visible(&lines[0]);
        // Every place in the run fits on the first line, so the reference
        // takes the last; where there is none, the run starts the next.
        let taken = reference_ends(&text)
            .last()
            .map_or_else(String::new, |&end| text[..end].iter().collect());
        if first != visible(&format!("{words}{taken}")) {
            let pair = &run[word.len()..run.len() - word.len()];
            wrong.push(format!("{pair:?}: {lines:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} pairs:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// The lines of a paragraph of `run` after words that leave room on the first
/// line for half of it.
fn lines_of(run: &str) -> Vec<String> {
    let source = format!("{}{run}\n", before_the_run());
    layout::render(&source)[0].line_texts()
}

#[test]
fn a_dash_or_an_ellipsis_the_source_spells_out_may_end_a_line_as_in_the_reference() {
    let word = word();
    for (run, ends) in [("--", "\u{2014}"), ("...", "\u{2026}")] {
        let lines = lines_of(&format!("{word}{run}{word}"));

        assert!(
            visible(&lines[0]).ends_with(&format!("o{ends}")),
            "{run:?}: {lines:?}"
        );
    }
}

#[test]
fn a_dash_or_an_ellipsis_typed_as_itself_ends_no_line() {
    let word = word();
    for typed in ["\u{2014}", "\u{2026}"] {
        let lines = lines_of(&format!("{word}{typed}{word}"));

        assert!(visible(&lines[0]).ends_with('x'), "{typed:?}: {lines:?}");
    }
}

#[test]
fn a_link_that_shows_its_address_ends_a_line_only_after_a_slash_as_in_the_reference() {
    let lines = lines_of("https://example.com/aaaaaaaaaaaa/bbbbbbbbbbbbbbbbbb.ccccccc");

    assert!(visible(&lines[0]).ends_with("aaaaaaaaaaaa/"), "{lines:?}");
}

#[test]
fn a_path_in_prose_ends_no_line_inside_it() {
    let lines = lines_of("example.com/aaaaaaaaaaaa/bbbbbbbbbbbbbbbbbb/ccccccc");

    assert!(visible(&lines[0]).ends_with('x'), "{lines:?}");
}

#[test]
fn a_word_wider_than_a_line_starts_one_and_is_divided_where_it_is_full() {
    let long = "a".repeat(130);
    let lines = layout::render(&format!("x x x {long} end\n"))[0].line_texts();

    assert_eq!(visible(&lines[0]), "x x x", "{lines:?}");
    assert!(
        lines[1].starts_with("aaaa") && !lines[1].contains(' '),
        "{lines:?}"
    );
    assert!(lines[2].ends_with("a end"), "{lines:?}");
}

/// How many of `letter` set in the body's text are as wide as a line of
/// the page's text can hold, and no more: a word of them fits the page's
/// text and no narrower place in it.
fn as_wide_as_the_body(letter: char) -> usize {
    let pages = layout::render(&format!("x {letter}\n"));
    let page = &pages[0];
    let run = layout::run_containing(page, &letter.to_string());
    let (_, advance) = run
        .advances
        .iter()
        .find(|(text, _)| text.starts_with(letter))
        .unwrap();
    let left = page.lines()[0].left;
    let body = left.mul_add(-2.0, page.width);
    let count = (1..10_000_u32)
        .take_while(|count| f64::from(*count) * advance <= body)
        .last()
        .unwrap();
    assert!(count > 1, "{body} {advance}");
    usize::try_from(count).unwrap()
}

/// The lines of `source`'s first page that hold `x x`, `a` or `end`, as a
/// reader sees them: the label of an admonition is left out.
fn lines_with_the_word(source: &str) -> Vec<String> {
    layout::render(source)[0]
        .line_texts()
        .iter()
        .map(|line| visible(line).replace("NOTE", ""))
        .filter(|line| line.contains("x x") || line.contains('a') || line.contains("end"))
        .collect()
}

/// Whether `lines` are `x x`, then a line of the word alone, then the rest of
/// the word and `end`: the word was divided where its line was full.
fn divided_at_the_edge(lines: &[String]) -> bool {
    lines.len() == 3
        && lines[0].ends_with("x x")
        && !lines[1].contains(' ')
        && lines[1].starts_with('a')
        && lines[2].ends_with("a end")
}

#[test]
fn a_word_wider_than_a_list_item_is_divided_at_its_edge() {
    let word = "a".repeat(as_wide_as_the_body('a'));
    let lines = lines_with_the_word(&format!("* x x {word} end\n"));

    assert!(divided_at_the_edge(&lines), "{lines:?}");
}

#[test]
fn a_word_wider_than_an_item_of_a_nested_list_is_divided_at_its_edge() {
    // Narrower than the page's text by less than one list's indent, and
    // wider than the text of an item three lists in.
    let word = "a".repeat(as_wide_as_the_body('a') * 95 / 100);
    let lines = lines_with_the_word(&format!("* y\n** y\n*** x x {word} end\n"));

    assert!(divided_at_the_edge(&lines), "{lines:?}");
}

#[test]
fn a_word_wider_than_an_admonitions_text_is_divided_at_its_edge() {
    let word = "a".repeat(as_wide_as_the_body('a'));
    let lines = lines_with_the_word(&format!("NOTE: x x {word} end\n"));

    assert!(divided_at_the_edge(&lines), "{lines:?}");
}

#[test]
fn a_word_wider_than_a_box_is_divided_at_its_edge() {
    let word = "a".repeat(as_wide_as_the_body('a'));
    let lines = lines_with_the_word(&format!("====\nx x {word} end\n====\n"));

    assert!(divided_at_the_edge(&lines), "{lines:?}");
}

#[test]
fn a_word_wider_than_a_horizontal_description_is_divided_at_its_edge() {
    let word = "a".repeat(as_wide_as_the_body('a'));
    let lines = lines_with_the_word(&format!("[horizontal]\nterm:: x x {word} end\n"));

    assert!(divided_at_the_edge(&lines), "{lines:?}");
}

#[test]
fn a_word_continued_across_formatting_is_measured_whole() {
    let half = "a".repeat(as_wide_as_the_body('a') * 2 / 3);
    let lines = lines_with_the_word(&format!("x x **{half}**{half} end\n"));

    assert!(divided_at_the_edge(&lines), "{lines:?}");
}

#[test]
fn the_text_a_reader_copies_holds_no_mark_of_where_a_line_may_end() {
    let pdf = layout::pdf("A x--y, a wait...more, a https://example.com/a/b and 25%-50%.\n");
    let text = pdf_extract::extract_text_from_mem(&pdf).unwrap();

    assert!(!text.contains(['\u{200b}', '\u{2060}']), "{text:?}");
    // The extractor puts a space where one run of text gives way to the
    // next, which a viewer does not; the characters are what is asked about.
    let letters = text.replace(' ', "");
    assert!(
        letters.contains("x\u{2014}y,") && letters.contains("wait\u{2026}more,"),
        "{text:?}"
    );
}

/// The text a reader copies from the PDF of `source`, without the spaces the
/// extractor puts between runs.
fn copied(source: &str) -> String {
    let pdf = layout::pdf(source);
    pdf_extract::extract_text_from_mem(&pdf)
        .unwrap()
        .replace([' ', '\n'], "")
}

#[test]
fn a_soft_hyphen_inside_a_line_is_not_copied() {
    let text = copied("super&#173;cali&#173;fragilistic\n");

    assert!(text.contains("supercalifragilistic"), "{text:?}");
    assert!(!text.contains('\u{ad}'), "{text:?}");
}

#[test]
fn a_line_ending_at_a_soft_hyphen_copies_one() {
    // The reference ends the first line after `fragilistic`, at x = 543.78,
    // and copies it with one U+00AD, the hyphen it draws there.
    let source = format!(
        "{}super&#173;cali&#173;fragilistic&#173;expialidocious end\n",
        "x ".repeat(43)
    );
    let lines = layout::render(&source)[0].line_texts();
    assert!(
        lines[0].ends_with("supercalifragilistic\u{ad}"),
        "{lines:?}"
    );
    assert_eq!(lines[1], "expialidocious end", "{lines:?}");

    let text = copied(&source);
    assert_eq!(text.matches('\u{ad}').count(), 1, "{text:?}");
    assert!(text.contains("supercalifragilistic\u{ad}"), "{text:?}");
}
