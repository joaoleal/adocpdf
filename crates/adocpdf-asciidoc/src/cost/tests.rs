use asciidoc_parser::Parser;
use asciidoc_parser::blocks::{Block, FindBlocks};
use proptest::prelude::*;

use super::*;
use crate::parser::{baseline_value, new_parser};
use adocpdf_domain::limits::DocumentLimits;
use adocpdf_domain::ports::Date;

fn parser() -> Parser {
    new_parser("t.adoc", Date::new(2026, 8, 16).expect("a real date"), None)
}

/// A reference to the attribute `name`.
fn reference(name: &str) -> String {
    format!("{{{name}}}")
}

fn counted(source: &str) -> Count {
    let parser = parser();
    count(source, &|name: &str| baseline_value(&parser, name))
}

#[test]
fn an_entry_is_a_name_between_colons_then_a_space_or_nothing() {
    let shape = |line| entry(line).map(|entry| (entry.name, entry.value, entry.unset));
    assert_eq!(shape(":a: b"), Some(("a", "b", false)));
    assert_eq!(shape(":!a:"), Some(("a", "", true)));
    assert_eq!(shape(":a-b!:"), Some(("a-b", "", true)));
    assert_eq!(shape(":a:b"), None);
    assert_eq!(shape("::"), None);
    assert_eq!(shape(":-a: b"), None);
    assert_eq!(shape("a: b"), None);
}

#[test]
fn a_reference_to_nothing_adds_nothing() {
    assert_eq!(counted("= T\n\n{name} and {id}\n").referred, 0);
}

#[test]
fn a_reference_adds_the_longest_value_its_name_could_have() {
    let source = format!(":a: {}\n\nx{{a}}y\n", "v".repeat(100));
    assert_eq!(counted(&source).referred, 97);
    assert_eq!(counted("{nbsp}{amp}").referred, 0, "shorter than written");
}

#[test]
fn a_header_attribute_is_as_long_as_the_header_lines() {
    let title = "t".repeat(1_000);
    let source = format!("= {title}\nAn Author\n\n{{doctitle}} {{author_2}}\n");
    assert_eq!(
        counted(&source).referred,
        2 * 1_002 - "{doctitle}{author_2}".len()
    );
}

#[test]
fn a_long_line_that_is_no_header_does_not_lengthen_header_attributes() {
    let source = format!("{}\n\n{{doctitle}}\n", "w".repeat(20_000));
    assert_eq!(counted(&source).referred, 0);
}

#[test]
fn set_and_counter_give_values_too() {
    let source = format!("{{set:a:{}}}\n\n{{a}}\n", "v".repeat(50));
    assert_eq!(counted(&source).referred, 50 - 3);
    assert_eq!(counted("{counter:n}\n\n{n}\n").referred, COUNTER_VALUE - 3);
}

#[test]
fn a_value_built_of_references_is_no_longer_than_the_parser_allows() {
    let a = "x".repeat(4_000);
    let source = format!(
        ":a: {a}\n:b: {}\n\n{}\n",
        reference("a").repeat(10),
        reference("b").repeat(5_000)
    );
    assert_eq!(counted(&source).referred, 5_000 * (LONGEST_VALUE - 3));
}

#[test]
fn a_value_continued_on_later_lines_is_as_long_as_all_of_them() {
    let line = "x".repeat(1_000);
    let value = format!("{line} \\\n").repeat(4);
    let source = format!(":a: {value}{line}\n\n{{a}}\n");
    assert_eq!(counted(&source).referred, LONGEST_VALUE - 3);
}

#[test]
fn a_verbatim_block_adds_nothing_unless_it_names_its_substitutions() {
    let a = ":a: vvvvvvvvvv\n\n";
    for delimiter in ["----", "....", "////", "++++", "```"] {
        let plain = format!("{a}{delimiter}\n{{a}}\n:e: x\n{delimiter}\n");
        assert_eq!(
            counted(&plain),
            Count {
                entries: 1,
                referred: 0
            },
            "{delimiter}"
        );
    }
    let subs = format!("{a}[subs=attributes+]\n----\n{{a}}\n----\n");
    assert_eq!(counted(&subs).referred, 7);
    let comment = format!("{a}[subs=attributes+]\n////\n{{a}}\n////\n");
    assert_eq!(counted(&comment).referred, 0);
}

#[test]
fn a_delimiter_where_the_parser_could_be_in_a_paragraph_leaves_nothing_out() {
    for source in [
        "p\n----\n:e: x\n----\n",
        "[*]\n----\n:e: x\n----\n",
        "====\n----\n:e: x\n----\n====\n",
        "|===\n\n----\n:e: x\n----\n",
        "\n----\n:e: x\n",
    ] {
        assert!(counted(source).entries >= 1, "{source:?}");
    }
    assert_eq!(counted(".Title\n[source]\n----\n:e: x\n----\n").entries, 0);
}

#[test]
fn a_conditional_leaves_lines_out_only_when_it_certainly_does() {
    // Whether the entry `:e: x` under the conditional is left out.
    let left_out =
        |source: &str| counted(source).entries == counted(&source.replace(":e: x", "x")).entries;
    for source in [
        "ifdef::never[]\n:e: x\nendif::[]\n",
        "ifndef::backend-pdf[]\n:e: x\nendif::[]\n",
        "ifdef::a,b[]\n:e: x\nendif::[]\n",
        ":b: y\n\nifdef::a+b[]\n:e: x\nendif::[]\n",
        "ifdef::never[]\n:e: x\n",
        "ifdef::backend-pdf[]\nifdef::never[]\n:e: x\nendif::[]\nendif::[]\n",
    ] {
        assert!(left_out(source), "{source:?}");
    }
    for source in [
        ":never: y\n\nifdef::never[]\n:e: x\nendif::[]\n",
        "ifdef::doctitle[]\n:e: x\nendif::[]\n",
        ":!backend-pdf:\n\nifndef::backend-pdf[]\n:e: x\nendif::[]\n",
        ":b: y\n\nifdef::a,b[]\n:e: x\nendif::[]\n",
        "ifeval::[1 == 2]\n:e: x\nendif::[]\n",
        "ifdef::backend-pdf[:e: x]\n",
        "////\nifdef::never[]\n////\n:e: x\nendif::[]\n",
        "ifdef::never[]  \n:e: x\nendif::[]\n",
    ] {
        assert!(!left_out(source), "{source:?}");
    }
}

#[test]
fn entries_are_counted_up_to_the_limit() {
    let source = ":a: b\n".repeat(MOST_ENTRIES + 1);
    let none = |_: &str| None;
    assert_eq!(
        judge(&source, &none, DocumentLimits::default().reference_estimate),
        Err(TooCostly::Entries(MOST_ENTRIES + 1))
    );
    assert_eq!(
        judge(
            &":a: b\n".repeat(MOST_ENTRIES),
            &none,
            DocumentLimits::default().reference_estimate
        ),
        Ok(())
    );
}

#[test]
fn many_unclosed_delimiters_are_judged_in_moments() {
    let mut source = String::new();
    for width in 4..3_000 {
        source.push('\n');
        source.push_str(&"-".repeat(width));
        source.push('\n');
    }
    let started = std::time::Instant::now();
    let _ = counted(&source);
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
}

/// The value of `big` in the documents the property builds.
const BIG: &str = "Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9Zq9";

/// The pieces the property builds documents from: each a line, or a few.
fn piece() -> impl Strategy<Value = &'static str> {
    let mut pieces = BLOCK_PIECES.to_vec();
    pieces.extend(LINE_PIECES);
    prop::sample::select(pieces)
}

/// Pieces that open, close or mark blocks.
const BLOCK_PIECES: [&str; 29] = [
    "",
    "",
    "p {big}",
    "{big}",
    ":e: x",
    ":!big:",
    "----",
    "----  ",
    "-----",
    "....",
    "////",
    "++++",
    "```",
    "```ruby",
    "====",
    "****",
    "--",
    "|===",
    "!===",
    "| cell {big}",
    "a| cell",
    "[source]",
    "[subs=attributes+]",
    "[*]",
    "[[id]]",
    ".Title {big}",
    "..x",
    "// comment {big}",
    "ifdef::never[]",
];

/// Pieces of text, entries and conditionals.
const LINE_PIECES: [&str; 30] = [
    "ifdef::big[]",
    "ifndef::big[]",
    "ifndef::never[]",
    "ifdef::never[:e: x]",
    "ifeval::[1 == 1]",
    "endif::[]",
    "endif::[]  ",
    "* item {big}",
    "+",
    "term:: {big}",
    "  indented {big}",
    "NOTE: {big}",
    "\\{big}",
    "pass:[{big}]",
    "{set:never:x}",
    "{BIG}",
    "\\ifdef::never[]",
    "endif::never[]",
    "endif::[x]",
    "[comment]",
    "ifdef::big,never[]",
    "ifdef::never+big[]",
    "ifndef::backend-pdf[]",
    "ifdef::backend-pdf[]",
    ":never: x",
    "ifdef::BIG[]",
    "....",
    "|===",
    "= Part {big}",
    "== Section {big}",
];

/// The attribute entries the parser read in a document, wherever they are.
fn entries_read(source: &str) -> usize {
    let mut parser = parser();
    let parsed = parser.parse(source);
    let in_body = parsed
        .descendant_blocks()
        .filter(|block| matches!(block, Block::DocumentAttribute(_)))
        .count();
    parsed.header().attributes().count() + in_body
}

/// How many times the parser put the value of `big` in a document's text.
fn replaced(source: &str) -> usize {
    let mut parser = parser();
    let text = format!("{:?}", parser.parse(source));
    // The same document referring to nothing, for the copies of the value
    // that are not replaced references.
    let unreferred = source.replace("{big}", "{nil}");
    let defined = format!("{:?}", parser.parse(&unreferred));
    text.matches(BIG)
        .count()
        .saturating_sub(defined.matches(BIG).count())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn the_count_is_never_below_what_the_parser_takes(
        pieces in prop::collection::vec(piece(), 0..48),
    ) {
        let source = format!(":big: {BIG}\n\n{}\n", pieces.join("\n"));
        let count = counted(&source);

        prop_assert!(count.entries >= entries_read(&source), "{source}");
        let each = BIG.len() - "{big}".len();
        prop_assert!(count.referred >= replaced(&source) * each, "{source}");
    }
}
