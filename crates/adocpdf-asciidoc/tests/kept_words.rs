//! Nothing an author wrote is lost without a word: whatever the lines are,
//! each word of them is set, or is in what is reported, with the line it is
//! on. And whatever they are, they are read to the end.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fmt::Write;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::Block;
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

/// Lines of a document, with `@` wherever a word goes, `^` wherever the name of
/// something declared does. A word goes in a comment wherever `~` is, and in
/// what a condition leaves out wherever `?` is.
type Lines = Vec<String>;

/// How long one document may take to read, which is milliseconds.
const BUDGET: Duration = Duration::from_secs(20);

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
        "::: @",
        ":::",
        "::::",
        ";;;",
        ";;; @",
        "@::::: @",
        "@;;; @",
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
        "{^}",
        "\\ifdef::@[]",
        " \\include::@[]",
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
        "[quote]",
        "[quote, ^]",
        "[pass]",
        "[subs=none]",
        "[subs=quotes]",
        "[verse,subs=attributes]",
        "[.^]",
        "[%^]",
        "[[^]]",
        ".@",
        ".@ {v}",
        ":v: val",
    ])
}

fn comments() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["// @", "// @:: @", "//", "////\n@\n////"])
}

fn comment_styles() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["[comment]", "[comment]\n~", "[comment]\n--\n~\n--"])
}

fn conditionals() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "ifdef::nope[]\n?\nendif::[]",
        "ifndef::nope[]\n@\nendif::[]",
        "ifndef::nope[]\n@\n\n* @\nendif::[]",
        "ifdef::nope[]\n\n[comment]\n?\n\nendif::[]",
        "ifndef::nope[@]",
    ])
}

/// Lines between which a condition can leave others out. None of them begins
/// code or a comment, in which no conditional is one.
fn around_conditions() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "a",
        "",
        "* b",
        "c:: d",
        "e::",
        "+",
        "[square]",
        ":x: y",
        ":!x:",
        "ifdef::x[f]",
        "ifdef::x[]\ng\nendif::[]",
        "ifndef::x[]\nh\n\n* i\nendif::[]",
        "====\n:x: y\n\nj\n====",
    ])
}

/// Lists with comments around them that have conditionals in them. No comment
/// ends in what a condition leaves out, or Asciidoctor would set the rest.
fn around_comments() -> impl Strategy<Value = &'static str> {
    prop_oneof![
        prop::sample::select(vec!["* @", "** @", ". @", "@:: @", "@::"]),
        prop::sample::select(vec!["", "+", "@", " @", ":v: x", ".@", "[NOTE]"]),
        prop::sample::select(vec![
            "////\n@\n\nifdef::nope[]\n?\nendif::[]\n////",
            "////\nifdef::nope[?]\n\n@\n////",
            "////\n* @\n\nendif::[]\n////",
            "[comment]\n@",
            "[comment]\nifdef::nope[?]",
            "[comment]\nifdef::nope[]\n?\nendif::[]",
            "[comment]\n--\n@\n\nifdef::nope[]\n?\nendif::[]\n--",
        ]),
        prop::sample::select(vec![
            "ifdef::nope[]\n?\nendif::[]",
            "ifdef::nope[]\n* ?\nendif::[]",
            "ifndef::nope[]\n@\nendif::[]",
            "ifdef::nope[?]",
        ]),
    ]
}

fn left_out() -> impl Strategy<Value = Option<&'static str>> {
    prop::option::of(prop::sample::select(vec![
        "k",
        "",
        "* l",
        "m::",
        "+",
        ":x: z",
        ":!x:",
        "[comment]",
        "[source]",
        "----",
        "====",
        "////",
        "ifdef::x[n]",
    ]))
}

fn blocks() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "----\n@ $\n* @\n----",
        "====\n@ $\n\n* @\n====",
        "****\n@:: @\n+\n @\n****",
        "....\n@\n....",
        "----",
        "====",
        "--\n@\n\n* @\n--",
        "<<<",
        "'''",
        "== @",
    ])
}

/// What begins a block, whether or not anything ends it. A `--` is not among
/// them, because after a `[comment]` it can be either.
fn delimiters() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        "----", "....", "====", "****", "____", "______", "++++",
    ])
}

/// Lines with `list` among them, in which blocks can be inside one another.
fn lines_with(list: BoxedStrategy<&'static str>) -> impl Strategy<Value = Lines> {
    let line = prop_oneof![
        6 => list,
        5 => Just("+"),
        4 => Just(""),
        3 => text(),
        4 => declarations(),
        1 => comments(),
        1 => comment_styles(),
        1 => blocks(),
        1 => conditionals(),
        1 => delimiters(),
    ];
    let line = line.prop_map(str::to_owned);
    let block = line.prop_recursive(3, 24, 6, |line| {
        let inside = prop::collection::vec(line, 1..6);
        (delimiters(), inside)
            .prop_map(|(fence, inside)| format!("{fence}\n{}\n{fence}", inside.join("\n")))
    });
    prop::collection::vec(block, 1..16)
}

fn lines() -> impl Strategy<Value = Lines> {
    prop_oneof![
        lines_with(items().boxed()),
        lines_with(terms().boxed()),
        lines_with(prop_oneof![items(), terms()].boxed()),
        lines_with(text().boxed()),
    ]
}

/// What comes before the lines: a header or none, with a byte order mark or
/// none.
fn header() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec![
        HEADER,
        HEADER,
        HEADER,
        "\u{feff}= T\n:v: val\n\n",
        "\u{feff}",
        "",
    ])
}

const HEADER: &str = "= T\nAnn Author\n:v: val\n\n";

/// The document with the lines in it, each word its own. Where a line has a
/// `$`, a counter or a note goes.
fn source(header: &str, lines: &[impl AsRef<str>], is_noted: bool) -> String {
    let lines: Vec<&str> = lines.iter().map(AsRef::as_ref).collect();
    let mut source = header.to_owned();
    let mut words = 0;
    for character in lines.join("\n").chars() {
        match character {
            '@' | '^' | '~' | '?' => {
                words += 1;
                let letter = match character {
                    '@' => 'w',
                    '^' => 'd',
                    '~' => 'c',
                    _ => 'n',
                };
                write!(source, "{letter}{words}x").unwrap();
            }
            '$' if is_noted => write!(source, "footnote:[f{words}x]").unwrap(),
            '$' => source.push_str("{counter:n}"),
            other => source.push(other),
        }
    }
    source.push('\n');
    source
}

/// Reads the document, and fails if that does not come to an end.
fn parse(source: &str) -> ParseOutcome {
    let (sender, receiver) = mpsc::channel();
    let read = source.to_owned();
    thread::spawn(move || {
        let today = Date::new(2026, 8, 16).unwrap();
        // Nobody listens anymore if it took too long.
        drop(sender.send(AsciidocParser::new().parse(
            &read,
            "book.adoc",
            today,
            &adocpdf_domain::limits::DocumentLimits::default(),
        )));
    });
    let outcome = receiver.recv_timeout(BUDGET);
    let outcome = outcome.unwrap_or_else(|_| panic!("{source:?} is not read to the end"));
    outcome.expect("the source parses")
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

/// The source with its conditions settled, as far as [`conditionals`] goes.
fn settled(source: &str) -> String {
    let mut is_left_out = false;
    let mut settled = String::new();
    for line in source.trim_start_matches('\u{feff}').lines() {
        is_left_out |= line == "ifdef::nope[]";
        let inside = line.strip_prefix("ifndef::nope[");
        let line = inside.map_or(line, |inside| inside.trim_end_matches(']'));
        if !is_left_out && line != "endif::[]" && (inside.is_none() || !line.is_empty()) {
            settled.push_str(line);
            settled.push('\n');
        }
        is_left_out &= line != "endif::[]";
    }
    settled
}

/// The source without its comments, which are to be left out, with whatever is
/// declared about them.
fn without_comments(source: &str) -> String {
    let mut end = None;
    let mut is_declared = false;
    let mut has_title = false;
    let mut is_in_paragraph = false;
    let mut kept = String::new();
    let mut before_declarations = 0;
    for line in source.lines() {
        if end.is_some() {
            end = end.filter(|end| *end != line);
            continue;
        }
        if line == "////" {
            end = Some(line);
            continue;
        }
        let is_declaration = line.starts_with('[')
            || line.starts_with(":v:")
            || line.starts_with('.') && !ends(line) && !begins_item(line);
        is_in_paragraph &= !line.is_empty() && line != "+" && !line.starts_with('[') && !ends(line);
        if line == "[comment]" {
            is_declared = true;
            has_title = false;
        } else if is_declared && (line == "+" || is_declaration && !line.starts_with('[')) {
            // Under the text of an item a title is none, but the comment, and
            // it goes on over the items after it. So does a `+` outside one.
            if line == "+" {
                kept.truncate(before_declarations);
            }
            has_title = true;
            continue;
        } else if is_declared && !is_declaration && !line.is_empty() && !line.starts_with("//") {
            is_declared = false;
            is_in_paragraph = !ends(line) && (has_title || !begins_item(line));
            end = Some(line).filter(|line| *line == "--");
            if is_in_paragraph || end.is_some() {
                kept.truncate(before_declarations);
            }
        }
        if end.is_none() && !is_in_paragraph && !line.starts_with("//") {
            kept.push_str(line);
            kept.push('\n');
            if !is_declaration && !matches!(line, "" | "+") {
                before_declarations = kept.len();
            }
        }
    }
    kept
}

/// Whether the line is a delimiter, which ends a comment that is a paragraph.
fn ends(line: &str) -> bool {
    ["----", "....", "====", "****", "____", "++++"]
        .iter()
        .any(|delimiter| line.starts_with(delimiter))
        || line == "--"
}

/// Whether the line begins an item, which is never a comment.
fn begins_item(line: &str) -> bool {
    let first = line.split(' ').next().unwrap_or_default();
    !first.is_empty() && first.chars().all(|c| "*-.".contains(c))
        || line
            .split(' ')
            .any(|word| word.ends_with("::") || word.ends_with(";;"))
}

/// What a report has between quotation marks: the name of what it is about, or
/// the line.
fn quoted(construct: &str) -> Option<String> {
    let inside = construct.split_once('"')?.1.rsplit_once('"')?.0;
    Some(inside.replace("\\\"", "\"").replace("\\\\", "\\"))
}

/// Checks that each word is set once, or is in what is reported, and that this
/// is on the line it is said to be.
fn check_words(source: &str) -> Result<(), TestCaseError> {
    let outcome = parse(source);
    let mut text = String::new();
    set(outcome.document.body(), &mut text);
    let reported: Vec<&str> = (outcome
        .skipped
        .iter()
        .map(|skipped| skipped.construct.as_str()))
    .collect();
    let reported = reported.join("\n");

    let mut seen = words(&text, 'w');
    seen.sort_unstable();
    let before = seen.len();
    seen.dedup();
    prop_assert_eq!(
        seen.len(),
        before,
        "a word twice in\n{}\nas\n{}",
        source,
        text
    );

    let kept = without_comments(&settled(source));
    for word in words(&kept, 'w') {
        let is_reported = words(&reported, 'w').contains(&word);
        prop_assert!(
            seen.binary_search(&word).is_ok() || is_reported,
            "{} is lost in\n{}\nas\n{}\nand\n{}",
            word,
            source,
            text,
            reported
        );
    }
    let lost_notes = words(&kept, 'f')
        .len()
        .saturating_sub(words(&text, 'f').len());
    prop_assert!(
        reported.matches("footnote").count() >= lost_notes,
        "a note is lost in\n{}\nas\n{}\nand\n{}",
        source,
        text,
        reported
    );
    prop_assert!(
        !text.contains("textmark"),
        "a mark is set in\n{}\nas\n{}",
        source,
        text
    );
    check_lines(source, &outcome)
}

/// Checks that what a report names is on the line it is said to be on.
fn check_lines(source: &str, outcome: &ParseOutcome) -> Result<(), TestCaseError> {
    let lines: Vec<&str> = source.lines().collect();
    for skipped in &outcome.skipped {
        let line = (skipped.location.line as usize).checked_sub(1);
        let line = line.and_then(|line| lines.get(line));
        prop_assert!(line.is_some(), "{:?} is nowhere in\n{}", skipped, source);
        // What is found in a paragraph is said to be where that begins.
        let is_inline = skipped.construct.starts_with("anchor");
        if let (Some(line), Some(quoted), false) = (line, quoted(&skipped.construct), is_inline) {
            prop_assert!(
                line.contains(&quoted),
                "{:?} is not there in\n{}",
                skipped,
                source
            );
        }
    }
    Ok(())
}

/// Checks that counters and notes are numbered in the order they are set in.
fn check_numbers(source: &str) -> Result<(), TestCaseError> {
    let mut text = String::new();
    set(parse(source).document.body(), &mut text);

    let found = numbers(&text);
    let expected: Vec<usize> = (1..=found.len()).collect();
    prop_assert_eq!(found, expected, "{}\nis set as\n{}", source, text);
    Ok(())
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
    fn every_word_is_set_once_or_reported_where_it_is(
        header in header(),
        lines in lines(),
        is_noted: bool,
    ) {
        check_words(&source(header, &lines, is_noted))?;
    }

    #[test]
    fn what_is_counted_goes_on_from_list_to_list(
        header in header(),
        lines in lines(),
        is_noted: bool,
    ) {
        check_numbers(&source(header, &lines, is_noted))?;
    }

    #[test]
    fn what_is_left_out_by_a_condition_is_never_set(
        header in header(),
        lines in lines_with(text().boxed()),
    ) {
        // In a list, what looks like the end of a block of code can begin one,
        // which the conditions are settled too early to know.
        let source = source(header, &lines, false).replace("* ", "").replace(":: ", " ");
        let mut text = String::new();
        set(parse(&source).document.body(), &mut text);
        prop_assert!(words(&text, 'n').is_empty(), "{}\nis set as\n{}", source, text);
    }

    #[test]
    fn what_is_left_out_by_a_condition_near_a_comment_is_never_set(
        header in header(),
        lines in prop::collection::vec(around_comments(), 1..12),
    ) {
        let source = source(header, &lines, false);
        let mut text = String::new();
        set(parse(&source).document.body(), &mut text);
        prop_assert!(words(&text, 'n').is_empty(), "{}\nis set as\n{}", source, text);
        prop_assert!(!text.contains("nope"), "{}\nis set as\n{}", source, text);
    }

    #[test]
    fn what_a_condition_leaves_out_changes_nothing_around_it(
        pieces in prop::collection::vec((around_conditions(), left_out()), 1..9),
    ) {
        let (mut with, mut without) = (String::new(), String::new());
        for (piece, left_out) in pieces {
            if let Some(text) = left_out {
                writeln!(with, "ifdef::nope[]\n{text}\nendif::[]").unwrap();
            }
            writeln!(with, "{piece}").unwrap();
            writeln!(without, "{piece}").unwrap();
        }
        let body = |source| parse(source).document.body().to_vec();
        prop_assert_eq!(body(&with), body(&without), "{}", with);
    }

    #[test]
    fn every_document_is_read_to_its_end(source in "[:;*+.=_|/\\[\\]a \n-]{0,60}") {
        parse(&source);
    }
}

/// Lines that once lost a word or a number, with the notes they had. The seeds
/// they were found with give others since there is more to choose from.
const FOUND: &[(&[&str], bool)] = &[
    (&["----", "* @"], false),
    (&["@ $", "// @", "* @ $"], false),
    (&[".@", "'''"], false),
    (&["[source]", "====", "----", "@:: @"], false),
    (&["* @", "+", ".@", "== @"], false),
    (&["@::", "", "", "////\n@\n////", "* @"], false),
    (&["@::", "[verse]", "", "* @ $", " @ $"], false),
    (
        &[
            "@::: @",
            "@;; @",
            "",
            "+",
            "// @",
            "----\n@ $\n* @\n----",
            ".@",
            "@::: @",
        ],
        false,
    ),
    (
        &[
            "* @",
            "+",
            "* @",
            "[source,subs=attributes+]",
            "////\n@\n////",
            "+",
            "* @ $",
        ],
        true,
    ),
    (
        &[
            "@:: @", "* @", "+", " @", "----", "+", "+", "", "[square]", "* @",
        ],
        false,
    ),
    (
        &["[source,subs=attributes+]", "[horizontal]", " @ $", " @ $"],
        false,
    ),
    (
        &[". @", "+", "[source,subs=attributes+]", ":v: val", ". @ $"],
        true,
    ),
    (&["* @", "@::", "", "+", "// @", ".@", "[square]"], false),
    (
        &[
            "@:: @",
            "+",
            "////\n@\n////",
            "----\n@ $\n* @\n----",
            ".@",
            "@:: @",
        ],
        false,
    ),
    (
        &["* @", "@::", "", "@::", "", "@", "@:: @ $", " @ $"],
        false,
    ),
    (
        &[
            "[literal]",
            "== @",
            "@::: @",
            "== @",
            "@ {v}:: @",
            "@::: @",
            ".@",
            "@ {v}:: @",
        ],
        false,
    ),
    (&["** @", "* @", "[square]", ".@", "* @"], false),
    (
        &["* @", "@:: @", "** @", "+", "+", "@:: @ $", " @ $"],
        false,
    ),
    (&["@::", "// @", "", "@", "@:: @", " @ $", "@ $"], false),
    (
        &[
            "@:: @",
            "+",
            "// @",
            ".@",
            "----\n@ $\n* @\n----",
            ".@",
            "@:: @",
        ],
        false,
    ),
    (
        &[
            "*** @",
            "+",
            "[source,subs=attributes+]",
            "[NOTE]",
            ":v: val",
            "* @ $",
        ],
        true,
    ),
    (&["* @ $", "@ $", "  ...."], false),
    (
        &["- @", "* @", "** @", "", "+", ".@", "+", "+", "", "+", "@"],
        false,
    ),
    (
        &[
            "** @ $", "[square]", "+", " @", "** @ $", "+", ".@", "+", "@",
        ],
        false,
    ),
    (&["@;; @", "@:: @", ".@", ":v: val", "@::: @"], false),
    (
        &["** @", "@:: @", "[verse]", ":v: val", "* @ $", " @ $"],
        false,
    ),
    (
        &[
            "@::: @", "@:: @", "+", "[verse]", " @", "@::: @", ".@", "@:: @",
        ],
        false,
    ),
    (
        &[
            ".. @", "[source]", "<<<", "+", " @", ".. @", "----", "== @", "+", "+",
        ],
        false,
    ),
    (&["** @", "[NOTE]", "@", "* @", "+", "", ".@", "* @"], false),
    (&["* @", "[NOTE]", ".@", "[square]"], false),
    (&["* @", "[NOTE]", ":v: val", ".@"], false),
    (
        &[
            "@;; @",
            "@::: @",
            "",
            "[square]",
            "@:: @",
            "@::: @",
            ".@",
            "@ {v}:: @",
        ],
        false,
    ),
];

#[test]
fn what_once_lost_a_word_or_a_number_does_not() {
    for (lines, is_noted) in FOUND {
        let source = source(HEADER, lines, *is_noted);
        check_words(&source).unwrap();
        check_numbers(&source).unwrap();
    }
}
