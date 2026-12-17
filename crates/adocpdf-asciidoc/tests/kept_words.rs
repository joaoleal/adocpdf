//! Nothing an author wrote in or after a list is lost without a word: whatever
//! the lines are, each word of them is set, or is in what is reported.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fmt::Write;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::Block;
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Lines of a document, with `@` wherever a word goes.
type Lines = Vec<&'static str>;

fn items() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "* @", "* @", "** @", "*** @", "- @", ". @", ".. @", "* @ $", "** @ $", ". @ $",
    ])
}

fn terms() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "@:: @",
        "@:: @",
        "@::",
        "@::: @",
        "@;; @",
        "@ {v}:: @",
        "@:: @ $",
    ])
}

fn text() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "@",
        "@ $",
        " @",
        "   @",
        " @ $",
        "\t@",
        "  ifdef::@[]",
        "  ....",
        "  ----",
    ])
}

fn declarations() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "[square]",
        "[start=3]",
        "[horizontal]",
        "[.lead]",
        "[[id]]",
        "[style]",
        "[source]",
        "[source,subs=attributes+]",
        "[listing]",
        "[literal]",
        "[verse]",
        "[NOTE]",
        ".@",
        ".@ {v}",
        ":v: val",
    ])
}

fn comments() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["// @", "// @:: @", "//", "////\n@\n////"])
}

fn blocks() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "----\n@ $\n* @\n----",
        "====\n@ $\n\n* @\n====",
        "****\n@:: @\n+\n @\n****",
        "....\n@\n....",
        "----",
        "====",
        "<<<",
        "'''",
        "== @",
    ])
}

fn lines() -> impl Strategy<Value = Lines> {
    let line = |list: BoxedStrategy<&'static str>| {
        prop_oneof![
            6 => list,
            5 => Just("+"),
            4 => Just(""),
            3 => text(),
            3 => declarations(),
            1 => comments(),
            1 => blocks(),
        ]
    };
    let mixed = prop_oneof![items(), terms()].boxed();
    let with = move |list: BoxedStrategy<&'static str>| prop::collection::vec(line(list), 1..16);
    prop_oneof![with(items().boxed()), with(terms().boxed()), with(mixed)]
}

/// The document with the lines in it, each word its own. Where a line has a
/// `$`, a counter or a note goes.
fn source(lines: &Lines, is_noted: bool) -> String {
    let mut source = "= T\nAnn Author\n:v: val\n\n".to_owned();
    let mut words = 0;
    for character in lines.join("\n").chars() {
        match character {
            '@' => {
                words += 1;
                write!(source, "w{words}x").unwrap();
            }
            '$' if is_noted => write!(source, "footnote:[f{words}x]").unwrap(),
            '$' => source.push_str("{counter:n}"),
            other => source.push(other),
        }
    }
    source.push('\n');
    source
}

fn parse(source: &str) -> ParseOutcome {
    AsciidocParser::new()
        .parse(source, "book.adoc", Date::new(2026, 8, 16).unwrap())
        .expect("the source parses")
}

/// All of the text, in the order it is in.
fn set(body: &[Block], text: &mut String) {
    for block in body {
        match block {
            Block::Section(section) => {
                text.push_str(&section.heading().plain_text());
                text.push('\n');
                set(section.body(), text);
            }
            Block::Paragraph(paragraph) => text.push_str(&paragraph.text().plain_text()),
            Block::Verbatim(code) => text.push_str(code.content()),
            Block::Admonition(admonition) => set(admonition.body(), text),
            Block::Quotation(quotation) => set(quotation.body(), text),
            Block::Container(container) => set(container.body(), text),
            Block::List(list) => {
                for item in list.items() {
                    if let Some(term) = item.term() {
                        text.push_str(&term.plain_text());
                        text.push('\n');
                    }
                    set(item.body(), text);
                }
            }
            Block::Break(_) => {}
            Block::Titled { title, block } => {
                text.push_str(&title.plain_text());
                text.push('\n');
                set(std::slice::from_ref(block), text);
            }
            other => panic!("not expected here: {other:?}"),
        }
        text.push('\n');
    }
}

/// The words that begin with `letter`, in order.
fn words(text: &str, letter: char) -> Vec<&str> {
    text.split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| word.starts_with(letter) && word.ends_with('x'))
        .collect()
}

/// The source without its comments, which are to be left out.
fn without_comments(source: &str) -> String {
    let mut is_in_block = false;
    let mut kept = String::new();
    for line in source.lines() {
        let is_delimiter = line == "////";
        is_in_block ^= is_delimiter;
        if !is_delimiter && !is_in_block && !line.starts_with("//") {
            kept.push_str(line);
            kept.push('\n');
        }
    }
    kept
}

/// The numbers set right after a word, with or without brackets.
fn numbers(text: &str) -> Vec<usize> {
    text.split("x ")
        .skip(1)
        .filter_map(|after| {
            let after = after.strip_prefix('[').unwrap_or(after);
            let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            after[..digits].parse().ok()
        })
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "proptest-regressions/kept_words.txt",
        ))),
        ..ProptestConfig::with_cases(512)
    })]

    #[test]
    fn every_word_is_set_once_or_reported(lines in lines(), is_noted: bool) {
        let source = source(&lines, is_noted);
        let outcome = parse(&source);
        let mut text = String::new();
        set(outcome.document.body(), &mut text);
        let reported: Vec<&str> =
            (outcome.skipped.iter().map(|skipped| skipped.construct.as_str())).collect();
        let reported = reported.join("\n");

        let mut seen = words(&text, 'w');
        seen.sort_unstable();
        let before = seen.len();
        seen.dedup();
        prop_assert_eq!(seen.len(), before, "a word twice in\n{}\nas\n{}", source, text);

        let kept = without_comments(&source);
        for word in words(&kept, 'w') {
            let is_reported = words(&reported, 'w').contains(&word);
            prop_assert!(
                seen.binary_search(&word).is_ok() || is_reported,
                "{} is lost in\n{}\nas\n{}\nand\n{}", word, source, text, reported
            );
        }
        let lost_notes = words(&kept, 'f').len() - words(&text, 'f').len().min(words(&kept, 'f').len());
        prop_assert!(
            reported.matches("footnote").count() >= lost_notes,
            "a note is lost in\n{}\nas\n{}\nand\n{}", source, text, reported
        );
        for skipped in &outcome.skipped {
            let line = skipped.location.line as usize;
            prop_assert!((1..=source.lines().count()).contains(&line), "{:?}", skipped);
        }
    }

    #[test]
    fn what_is_counted_goes_on_from_list_to_list(lines in lines(), is_noted: bool) {
        let source = source(&lines, is_noted);
        let mut text = String::new();
        set(parse(&source).document.body(), &mut text);

        let found = numbers(&text);
        let expected: Vec<usize> = (1..=found.len()).collect();
        prop_assert_eq!(found, expected, "{}\nis set as\n{}", source, text);
    }
}
