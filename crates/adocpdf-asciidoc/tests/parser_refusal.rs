//! The parse boundary's refusals, and the ones it has withdrawn.
//!
//! `asciidoc-parser` 0.29 needed three guards in front of it: two for inputs it
//! did not return from, and one for characters that could forge inline
//! structure while that structure travelled as characters in a string. 0.31.3
//! returns on every one of those inputs, and inline structure now arrives as a
//! tree, so all three were withdrawn. Each test that asserted a refusal now
//! asserts what the specification asks for instead: the document renders, the
//! characters it held are content, and nothing about the old refusal is
//! reported.
//!
//! `tests/hang_regressions.rs` in the CLI crate records the inputs fuzzing
//! found and asserts they terminate, unchanged: it was written to pass once the
//! defect was gone.
//!
//! The last group records inputs that once *panicked* the parser, and asserts
//! that each now renders.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fmt::Write as _;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, InlineNode};
use adocpdf_domain::error::DomainError;
use adocpdf_domain::limits::DocumentLimits;
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome};

fn parse(source: &str) -> Result<ParseOutcome, DomainError> {
    let today = Date::new(2026, 8, 16).expect("a real date");
    AsciidocParser.parse(source, "boundary.adoc", today, &DocumentLimits::default())
}

/// Every paragraph's text in a parsed document, joined.
fn plain_text(outcome: &ParseOutcome) -> String {
    let mut out = String::new();
    for block in outcome.document.body() {
        if let Block::Paragraph(paragraph) = block {
            out.push_str(&paragraph.text().plain_text());
            out.push('\n');
        }
    }
    out
}

/// Whether every paragraph in a parsed document is plain text, with no span.
fn holds_no_structure(outcome: &ParseOutcome) -> bool {
    outcome.document.body().iter().all(|block| match block {
        Block::Paragraph(paragraph) => paragraph
            .text()
            .nodes()
            .iter()
            .all(|node| matches!(node, InlineNode::Text(_))),
        _ => true,
    })
}

/// Every document a withdrawn refusal used to decline, one per shape.
const ONCE_REFUSED: [&str; 8] = [
    "\u{c}",
    "  \u{b}\n",
    "Hello\u{c}world",
    "\n\r\r\r",
    "= T\n\n\r\r",
    "Ordinary text \u{fdd0} more text\n",
    "text \u{e001} more",
    "pass:[\u{fdd1}] and +++\u{fdd2}+++\n",
];

// ---------------------------------------------------------------------------
// Vertical tab and form feed: once refused because the parser did not return.
// ---------------------------------------------------------------------------

#[test]
fn a_whitespace_only_document_containing_a_form_feed_renders() {
    let outcome = parse("\u{c}").expect("the parser now returns on a form feed");

    assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);
}

#[test]
fn a_whitespace_only_document_containing_a_vertical_tab_renders() {
    let outcome = parse("  \u{b}\n").expect("the parser now returns on a vertical tab");

    assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);
}

#[test]
fn a_vertical_tab_or_form_feed_renders_wherever_it_appears() {
    // The first four rendered under 0.29 too until the guard had to be widened
    // to the whole character; the rest are the shapes that hung, each of which
    // defeated a narrower rule in turn.
    for source in [
        "Hello\u{c}world",
        "a\u{c}",
        "\u{c}a",
        "\u{b}text",
        "[;;\n\u{b}",
        "= T\n\n\u{b}",
        ";toc::  \u{c}",
        "a\n\u{c}",
    ] {
        assert!(
            parse(source).is_ok(),
            "a vertical tab or form feed must not stop a document rendering: {source:?}"
        );
    }

    let outcome = parse("Hello\u{c}world").expect("renders");
    let text = plain_text(&outcome);
    assert!(
        text.contains("Hello") && text.contains("world"),
        "the text around the character reaches the page, got: {text:?}"
    );
}

#[test]
fn control_characters_render() {
    // Every control character, and ordinary text, parses. There is no longer
    // a rule about any of them.
    for source in [
        "a\tb",
        "a\u{7}b",
        "a\u{1b}b",
        "a\u{85}b",
        "a\u{b}b",
        "a\u{c}b",
        "ordinary text",
    ] {
        assert!(
            parse(source).is_ok(),
            "this document must still parse: {source:?}"
        );
    }
}

#[test]
fn ordinary_empty_documents_are_still_accepted() {
    for source in ["", "   ", "\n", "\n\n  \t "] {
        assert!(
            parse(source).is_ok(),
            "{source:?} contains no offending character and must be accepted"
        );
    }
}

#[test]
fn a_withdrawn_refusal_leaves_no_report_behind() {
    // The specification's own test of a withdrawal: a document once refused
    // only because of a component defect renders, and nothing reported about
    // it refers to the refusal that was withdrawn.
    for source in ONCE_REFUSED {
        let outcome = parse(source).expect("every once-refused document renders");

        assert!(
            outcome.skipped.is_empty(),
            "nothing about {source:?} should be reported, got: {:?}",
            outcome.skipped
        );
    }
}

#[test]
fn nothing_said_about_a_once_refused_document_blames_the_parser() {
    // The refusals said the parser could not handle the document. That is no
    // longer true, so nothing the renderer says may still claim it.
    for source in ONCE_REFUSED {
        let outcome = parse(source).expect("renders");

        for skipped in &outcome.skipped {
            assert!(
                !skipped.construct.contains("asciidoc-parser")
                    && !skipped.construct.contains("terminate"),
                "{source:?} reported {:?}",
                skipped.construct
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Noncharacters: once refused because they were this crate's markers.
//
// Inline structure travelled as characters in a string, and these were the
// characters. Passthrough content reached that string verbatim, so a document
// that could type one could forge a span. Structure is now read from the
// parser's tree, so each is content and nothing else.
// ---------------------------------------------------------------------------

#[test]
fn a_document_containing_a_once_reserved_marker_renders_it_as_text() {
    let outcome = parse("Ordinary text \u{fdd0} more text\n").expect("renders");

    assert_eq!(plain_text(&outcome), "Ordinary text \u{fdd0} more text\n");
    assert!(
        holds_no_structure(&outcome),
        "U+FDD0 once opened a strong span"
    );
}

#[test]
fn a_once_reserved_marker_is_reported_as_nothing() {
    let outcome = parse("\u{fdef}").expect("renders");

    assert_eq!(plain_text(&outcome), "\u{fdef}\n");
    assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);
}

#[test]
fn every_character_in_the_once_reserved_range_renders_as_text() {
    for code_point in 0xFDD0..=0xFDEF_u32 {
        let character = char::from_u32(code_point).expect("a noncharacter is still a char");
        let source = format!("text {character} text");

        let outcome = parse(&source).expect("renders");

        assert_eq!(
            plain_text(&outcome),
            format!("{source}\n"),
            "U+{code_point:04X} must be carried as text, unchanged"
        );
        assert!(
            holds_no_structure(&outcome),
            "U+{code_point:04X} must create no structure"
        );
    }
}

#[test]
fn a_marker_inside_a_passthrough_is_text_too() {
    // The channel the old guard existed for: passthrough content bypasses
    // every substitution. With no in-band encoding, there is nothing for it to
    // reach.
    let outcome = parse("pass:[\u{fdd1}] and +++\u{fdd2}+++\n").expect("renders");

    assert_eq!(plain_text(&outcome), "\u{fdd1} and \u{fdd2}\n");
    assert!(holds_no_structure(&outcome));
}

#[test]
fn ordinary_documents_are_unaffected() {
    // Characters that sit near the once-reserved ranges, and characters that
    // look exotic but are perfectly ordinary content.
    for source in [
        "Plain text.\n",
        "Arabic presentation forms: \u{fdcf} and \u{fdf0}\n",
        "Emoji \u{1f600}, CJK \u{4e2d}\u{6587}, private use \u{f8ff} and \u{e000}\n",
        "= Title\n\nBody with *bold* and _italic_.\n",
    ] {
        assert!(
            parse(source).is_ok(),
            "this document must still parse: {source:?}"
        );
    }
}

#[test]
fn a_marker_on_a_later_line_renders_where_it_was_typed() {
    let outcome = parse("line one\nline two \u{fdd0}\n").expect("renders");

    assert_eq!(plain_text(&outcome), "line one line two \u{fdd0}\n");
}

// ---------------------------------------------------------------------------
// A carriage return followed by whitespace: once refused because the parser
// did not return.
// ---------------------------------------------------------------------------

#[test]
fn a_carriage_return_followed_by_whitespace_renders() {
    let outcome = parse("\n\r\r\r").expect("the parser now returns on this");

    assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);
}

#[test]
fn every_demonstrated_hang_of_this_family_renders() {
    // Each of these was measured against 0.29 and did not return.
    for source in [
        "\r\r",
        "\r\t",
        "\r ",
        "\n\r\r",
        "\t\r\r",
        "\r \r",
        "= T\n\n\r\r",
    ] {
        assert!(
            parse(source).is_ok(),
            "this input returns now and must render: {source:?}"
        );
    }
}

#[test]
fn a_titled_document_holding_such_a_line_keeps_its_title() {
    // The case that needed a guard of its own: `= T` is a document title, so
    // this was never a whitespace-only document.
    let outcome = parse("= T\n\n\r\r").expect("renders");

    assert_eq!(
        outcome
            .document
            .title()
            .map(|title| title.whole().plain_text()),
        Some("T".to_owned())
    );
}

#[test]
fn a_document_once_refused_for_a_carriage_return_reports_nothing() {
    let outcome = parse("= T\n\n\r\r").expect("renders");

    assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);
}

#[test]
fn windows_line_endings_are_not_refused() {
    // CRLF text puts a line feed after every carriage return. Refusing every
    // Windows document would have been a far worse defect than the hang, and
    // it renders exactly as it always has.
    for source in [
        "= Title\r\n\r\nA paragraph.\r\n",
        "\r\n\r\n\r\n",
        "One line.\r\n",
        "* one\r\n* two\r\n",
    ] {
        assert!(
            parse(source).is_ok(),
            "this document must still parse: {source:?}"
        );
    }
}

#[test]
fn the_documents_the_refusal_overreached_on_render() {
    // These parsed under 0.29 too, and the guard refused them anyway: it was
    // deliberately wider than the defect. With it gone, they render and keep
    // their text.
    for source in ["\r\ra", "a\r\r\r", "a\n\r\r"] {
        let outcome = parse(source).expect("renders");

        assert!(
            plain_text(&outcome).contains('a'),
            "the text must reach the page: {source:?}"
        );
    }
}

#[test]
fn a_carriage_return_that_is_not_followed_by_whitespace_is_accepted() {
    for source in ["\ra", "a\rb", "\r", "line\r"] {
        assert!(
            parse(source).is_ok(),
            "this document must still parse: {source:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// U+E000–U+E003: once refused because 0.29 used them as its own placeholders.
// ---------------------------------------------------------------------------

#[test]
fn a_once_reserved_parser_sentinel_renders_as_text() {
    // 0.29 bracketed its cross-reference placeholders with U+E000 and U+E001,
    // and its footnote markers with U+E002 and U+E003, on the stated assumption
    // that they "cannot collide with user text". `"*\u{e000}<<>>"` made it
    // misread its own output. 0.31.3 keeps no placeholders in text, so each is
    // just a private-use character.
    for source in [
        "*\u{e000}<<>>",
        "text \u{e001} more",
        "\u{e002}",
        "a\u{e003}b",
    ] {
        let outcome = parse(source).expect("a once-reserved sentinel renders");
        let sentinel = source
            .chars()
            .find(|character| ('\u{e000}'..='\u{e003}').contains(character))
            .expect("each sample holds one");

        assert!(
            plain_text(&outcome).contains(sentinel),
            "U+{:04X} must reach the page from {source:?}, got: {:?}",
            sentinel as u32,
            plain_text(&outcome)
        );
    }
}

#[test]
fn the_former_placeholder_shapes_are_ordinary_text() {
    // The exact shapes 0.29 wrote for its own placeholders: an index between
    // U+E000 and U+E001, a footnote between U+E002 and U+E003. A document
    // spelling one out gets the characters it typed, not a cross-reference or
    // a footnote.
    for source in [
        "see \u{e000}0\u{e001} here",
        "note \u{e002}1\u{e003} here",
        "\u{e000}0\u{e001}\u{e002}0\u{e003}",
    ] {
        let outcome = parse(source).expect("renders");

        assert_eq!(plain_text(&outcome), format!("{source}\n"));
        assert!(holds_no_structure(&outcome));
        assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);
    }
}

#[test]
fn a_character_reference_to_a_once_reserved_character_is_that_character() {
    // These were left unresolved while the guard refused the ranges, because a
    // resolved one would have put back exactly what the guard kept out. Nothing
    // reads them as structure now, so a reference means what it says.
    for (source, expected) in [
        ("&#xE000;text", "\u{e000}text"),
        ("&#57344;text", "\u{e000}text"),
        ("&#xE003;", "\u{e003}"),
        ("&#xFDD0;text", "\u{fdd0}text"),
        ("&#64976;text", "\u{fdd0}text"),
    ] {
        let outcome = parse(source).expect("a reference is content");

        assert_eq!(plain_text(&outcome).trim_end(), expected, "for {source:?}");
        assert!(holds_no_structure(&outcome), "for {source:?}");
    }

    assert!(
        parse("*&#xE000;<<>>").is_ok(),
        "the reference that once reproduced the upstream defect renders"
    );
}

#[test]
fn an_unresolvable_character_reference_is_left_as_the_author_wrote_it() {
    // A reference naming no character — a surrogate, or a code point past
    // the end of Unicode — cannot be resolved, and must not lose the text
    // either: what the author typed reaches the page, as written.
    for source in ["&#xD800;text", "&#x110000;text"] {
        let outcome = parse(source).expect("accepted");
        let reference = source.trim_end_matches("text");

        assert!(
            plain_text(&outcome).contains(reference),
            "the reference must survive as written, got: {:?}",
            plain_text(&outcome)
        );
    }
}

#[test]
fn a_reference_resolving_to_an_ampersand_does_not_decode_twice() {
    // `&#38;` is an ampersand, and the four characters after it are `lt;`. The
    // author asked for the text `&lt;`, not for a less-than sign.
    for source in ["a &#38;lt; b", "a &amp;lt; b", "a \\&lt; b"] {
        let outcome = parse(source).expect("accepted");

        assert_eq!(
            plain_text(&outcome).trim(),
            "a &lt; b",
            "the author asked for four characters, not for a sign: {source:?}"
        );
    }
}

#[test]
fn ordinary_character_references_still_resolve() {
    let outcome = parse("An em dash &#8212; and a &#x2192; arrow.").expect("accepted");
    let rendered = plain_text(&outcome);

    assert!(
        rendered.contains('\u{2014}') && rendered.contains('\u{2192}'),
        "ordinary references must still resolve, got: {rendered:?}"
    );
}

#[test]
fn ordinary_private_use_characters_are_still_accepted() {
    // Private-use characters are used in practice — icon fonts put glyphs
    // there — and every one of them, including the four 0.29 reserved,
    // renders.
    for source in ["icon \u{f8ff} here", "\u{e004}", "\u{efff}", "\u{e000}"] {
        assert!(
            parse(source).is_ok(),
            "this document must still parse: {source:?}"
        );
    }
}

// ---------------------------------------------------------------------------
// Once a panic, now a document.
//
// The cases above are all guards that read the source and decline before
// parsing. This last group is different in kind: `asciidoc-parser` 0.29.19
// *panicked* on these inputs, and the unwind was caught at the parse call and
// reported as a refusal. 0.31.3 fixed both defects, so each document now
// renders. The containment itself is still there, and is unit-tested in
// `parser.rs` with an operation that panics, because no document does.
// ---------------------------------------------------------------------------

/// The reproducer the `parse_plan_emit` fuzz target found, ten bytes as
/// libFuzzer minimised it.
///
/// Recorded as `fuzz/artifacts/parse_plan_emit/crash-50078a102232...`. The
/// trailing `\u{2}]` is incidental — the macro alone is enough, as the case
/// below shows.
const FUZZED_IMAGE_MACRO: &str = "image:[]\u{2}]";

#[test]
fn the_fuzzed_image_macro_renders_as_written() {
    let outcome = parse(FUZZED_IMAGE_MACRO).expect("this input no longer panics the parser");

    assert_eq!(plain_text(&outcome), format!("{FUZZED_IMAGE_MACRO}\n"));
}

#[test]
fn an_image_macro_with_no_target_renders_as_written_however_it_is_written() {
    // Nothing here is adversarial. `image:[Figure 1]` is what an author writes
    // when they forget the filename, and it once crashed the renderer. A macro
    // needs a target, so — as in Asciidoctor — this is not one: the text is
    // kept as typed, and there is no construct to report.
    for source in [
        "image:[]",
        "icon:[]",
        "image:[alt]",
        "icon:[x]",
        "See image:[Figure 1] here.",
        "`image:[]`",
        "image:[\n]",
    ] {
        let outcome = parse(source).expect("this input no longer panics the parser");

        assert!(
            plain_text(&outcome).contains(":["),
            "the macro's text must reach the page, got: {:?}",
            plain_text(&outcome)
        );
        assert!(
            outcome.skipped.is_empty(),
            "nothing was recognised, so nothing is reported: {source:?}, got: {:?}",
            outcome.skipped
        );
    }
}

#[test]
fn a_macro_assembled_out_of_an_attribute_renders_too() {
    // The case that decided the containment mechanism. Attribute references
    // are substituted *before* macros, so neither of these documents contains
    // the text `image:` in a form a guard reading the source could match, and
    // under 0.29 every one of them panicked. Each now renders the text the
    // substitution assembled.
    for source in [
        ":foo: imag\n{foo}e:[]",
        ":foo: e:[]\nimag{foo}",
        ":foo: image:[]\n{foo}",
        ":foo: image:\n{foo}[]",
    ] {
        let outcome = parse(source).expect("a macro assembled after substitution renders");

        assert_eq!(plain_text(&outcome), "image:[]\n", "for {source:?}");
        assert!(outcome.skipped.is_empty(), "for {source:?}");
    }
}

#[test]
fn image_macros_that_name_a_target_are_unaffected() {
    // The guard catches a panic; it refuses nothing on its own. Every image
    // macro that does not trip the upstream defect parses exactly as it did,
    // and so does prose that merely contains the word.
    for source in [
        "image:diagram.png[Architecture]",
        "image:https://example.com/x.png[]",
        "icon:tip[]",
        "image::diagram.png[]",
        "click the icon: a small bell",
        "\\image:[]",
    ] {
        assert!(
            parse(source).is_ok(),
            "this document must still parse: {source:?}"
        );
    }
}

/// The second crash the same fuzz target found, twenty bytes as libFuzzer
/// produced it.
///
/// Recorded as `fuzz/artifacts/parse_plan_emit/crash-cd41702258f4...`. It
/// minimises to two consecutive block attribute lines where the first holds a
/// `%` option shorthand, whitespace, and another `%`.
const FUZZED_SHORTHAND_ATTRLIST: &str = "\\i\n[%%%%\t\t%%%f]\r\n[f]";

#[test]
fn a_shorthand_attrlist_that_once_tripped_a_debug_assertion_renders() {
    // Under 0.29 this was a `debug_assert!` in
    // `attributes/element_attribute.rs:509`: it fired in a debug build and was
    // compiled out of a release one, so the same document was refused by one
    // profile and rendered by the other. 0.31.3 fixed it, and the two profiles
    // now agree: the document renders in both.
    for source in [
        FUZZED_SHORTHAND_ATTRLIST,
        "[%\t%f]\n[f]",
        "[% %]\n[f]",
        "[% \t%f]\n[f]",
    ] {
        assert!(
            parse(source).is_ok(),
            "this document must render in every profile: {source:?}"
        );
    }
}

#[test]
fn a_title_that_once_tripped_a_debug_assertion_renders_and_reports_the_reference() {
    // Found by the fuzz run that verified the 0.31.3 upgrade, as `# Ɍp{5}`. A
    // document title with non-ASCII text before an unset attribute reference
    // made 0.31.3 build the missing-attribute warning's location from an
    // out-of-range span, and `span/slice.rs:17` asserted against that: a debug
    // build refused the document, and a release build rendered it with the
    // warning at an empty span. 0.32.0 fixed it (asciidoc-parser#1479), so the
    // two profiles agree again, and the report points at the reference.
    for (source, name, column) in [
        ("= Café {version}", "version", 8),
        ("# \u{24c}p{5}", "5", 5),
        ("= \u{65e5}\u{672c}\u{8a9e} {x}", "x", 7),
        ("= Résumé for {who}", "who", 14),
    ] {
        let outcome = parse(source)
            .unwrap_or_else(|error| panic!("{source:?} must render in every profile: {error}"));

        let construct = format!("reference to attribute {name:?}, which is not set");
        let reported: Vec<_> = outcome
            .skipped
            .iter()
            .filter(|skipped| skipped.construct == construct)
            .map(|skipped| (skipped.location.line, skipped.location.column))
            .collect();
        assert_eq!(
            reported,
            [(1, column)],
            "for {source:?}, the reference is reported where it is: {:?}",
            outcome.skipped
        );
    }
}

#[test]
fn an_ordinary_shorthand_attrlist_is_unaffected() {
    // The neighbouring shapes, none of which trips it.
    for source in [
        "[%a%b]\np",
        "[%a b]\np",
        "[.role #id]\np",
        "[%\t%f]",
        "[%\t%f]\ntext",
    ] {
        assert!(
            parse(source).is_ok(),
            "this document must still parse: {source:?}"
        );
    }
}

/// A document defining a 4,000-byte attribute and referring to it `times`
/// times, twenty to a paragraph.
fn referring(times: usize) -> String {
    let value = "Lorem ipsum dolor sit amet consectetur. ".repeat(100);
    let mut source = format!("= T\n:a: {value}\n\n");
    for _ in 0..times.div_ceil(20) {
        source.push_str(&"{a}".repeat(20));
        source.push_str("\n\n");
    }
    source
}

fn refusal_of(source: &str) -> String {
    match parse(source) {
        Err(DomainError::ParseFailed { reason, .. }) => reason,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn a_document_whose_references_outgrow_its_source_by_a_mebibyte_is_refused() {
    let reason = refusal_of(&referring(300));
    assert!(reason.contains("1 MiB"), "{reason}");
}

#[test]
fn a_document_referring_a_few_times_to_a_long_attribute_renders() {
    let outcome = parse(&referring(200)).expect("200 references are 800 KB");
    assert!(plain_text(&outcome).len() > 790_000);
}

fn with_entries(count: usize) -> String {
    let mut source = String::from("= T\n\n");
    for entry in 0..count {
        writeln!(source, "p{entry}\n\n:v{entry}: x\n").expect("a String takes any text");
    }
    source
}

#[test]
fn a_document_with_many_attribute_entries_is_parsed() {
    // A limit of 2,000 once guarded the memory of asciidoc-parser 0.31.3,
    // which grew with the entries after paragraphs (asciidoc-parser#1463):
    // 4,000 took 1.58 GB. 0.32.0 fixed it, and the limit went with it.
    assert!(parse(&with_entries(4_000)).is_ok());
}

#[test]
fn a_document_whose_references_could_stand_for_16_mib_is_refused_unparsed() {
    let reason = refusal_of(&referring(4_200));
    assert!(reason.contains("16 MiB"), "{reason}");
}

#[test]
fn references_to_a_long_title_count_for_its_length() {
    let title = "Lorem ipsum dolor ".repeat(3_000);
    let source = format!("= {title}\n\n{}\n", "{doctitle}".repeat(400));
    let reason = refusal_of(&source);
    assert!(reason.contains("16 MiB"), "{reason}");
}

#[test]
fn many_references_to_a_short_attribute_render() {
    let source = format!("= T\n\n{}\n", "{nbsp}".repeat(20_000));
    assert!(parse(&source).is_ok());
}

fn renders(source: &str) {
    if let Err(error) = parse(source) {
        panic!("expected it to render, got {error}");
    }
}

/// A listing of `lines` lines, each one of `shapes` in turn.
fn listing(style: &str, shapes: &[&str], lines: usize) -> String {
    let body: Vec<&str> = shapes.iter().copied().cycle().take(lines).collect();
    format!("[{style}]\n----\n{}\n----\n", body.join("\n"))
}

#[test]
fn a_cookbook_of_f_strings_and_url_templates_renders() {
    let shapes = [
        r#"print(f"user {name} has {count} items")"#,
        "GET /api/users/{id}/orders/{orderId}",
    ];
    renders(&format!(
        "= API cookbook\n\n{}",
        listing("source,python", &shapes, 4_200)
    ));
}

#[test]
fn a_listing_of_4200_references_to_nothing_renders() {
    renders(&format!("= T\n\n{}", listing("source", &["{x}"], 4_200)));
}

#[test]
fn a_long_description_does_not_make_braces_in_code_cost_more() {
    let description = "d".repeat(20_000);
    let code = listing("source", &["url /users/{id}"], 900);
    renders(&format!("= T\n:description: {description}\n\n{code}"));
}

#[test]
fn a_long_first_line_without_a_header_does_not_make_braces_cost_more() {
    let first = "w ".repeat(10_000);
    let code = listing("source", &["url /users/{id}"], 900);
    renders(&format!("{first}\n\n{code}"));
}

#[test]
fn code_of_every_kind_with_braces_renders() {
    let shapes = [
        // A Rust format string, put together so that it is not one here.
        concat!(
            r#"println!("{} has {"#,
            r#"count:?} items {{literal}}", name);"#
        ),
        r#"val greeting = "Hello, ${user.name} {id}""#,
        "<li>{{#each items}}{{this}}{{/each}}</li>",
        "Hello {{name}}, you have {{count}} messages",
        r#"f"{value!r:>{width}}""#,
        "/repos/{owner}/{repo}/issues/{issue_number}",
        "let template = `${a} {b}`;",
        "{ \"key\": {\"nested\": {}} }",
    ];
    let mut source = String::from("= Code\n\n");
    for _ in 0..4 {
        source.push_str(&listing("source", &shapes, 2_000));
        source.push('\n');
    }
    source.push_str(&"Some {placeholders} in {prose} stay as written.\n\n".repeat(2_000));
    renders(&source);
}

#[test]
fn entry_lines_in_code_comments_and_left_out_conditionals_render() {
    let mut source = String::from("= T\n\n");
    for entry in 0..1_100 {
        source.push_str(&listing(
            "source,asciidoc",
            &[&format!(":attr-{entry}: value {entry}")],
            1,
        ));
        source.push('\n');
    }
    source.push_str("////\n");
    for entry in 0..500 {
        writeln!(source, ":c{entry}: x").expect("a String takes any text");
    }
    source.push_str("////\n\nifdef::never[]\n");
    for entry in 0..500 {
        writeln!(source, ":n{entry}: x\n\np\n").expect("a String takes any text");
    }
    source.push_str("endif::[]\n");
    renders(&source);
}

fn parse_within(source: &str, limits: &DocumentLimits) -> Result<ParseOutcome, DomainError> {
    let today = Date::new(2026, 8, 16).expect("a real date");
    AsciidocParser.parse(source, "boundary.adoc", today, limits)
}

fn growth_of_at_most(bytes: usize) -> DocumentLimits {
    DocumentLimits {
        reference_growth: bytes,
        ..DocumentLimits::default()
    }
}

fn estimate_of_at_most(bytes: usize) -> DocumentLimits {
    DocumentLimits {
        reference_estimate: bytes,
        ..DocumentLimits::default()
    }
}

fn refusal_within(source: &str, limits: &DocumentLimits) -> String {
    match parse_within(source, limits) {
        Err(DomainError::ParseFailed { reason, .. }) => reason,
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn the_growth_lowered_refuses_a_document_the_default_parses() {
    let source = referring(10);
    assert!(parse(&source).is_ok());

    let reason = refusal_within(&source, &growth_of_at_most(1024));

    assert!(reason.contains("more than 1024 bytes longer"), "{reason}");
    assert!(
        reason.ends_with("raise the limit reference-growth"),
        "{reason}"
    );
}

#[test]
fn the_growth_raised_parses_a_document_the_default_refuses() {
    let source = referring(300);
    assert!(parse(&source).is_err());

    assert!(parse_within(&source, &growth_of_at_most(2 << 20)).is_ok());
}

#[test]
fn no_growth_at_all_may_be_asked_for() {
    assert!(parse_within("plain\n\ntext\n", &growth_of_at_most(0)).is_ok());
    assert!(parse_within(&referring(1), &growth_of_at_most(0)).is_err());
}

/// A book whose title is printed on its title page, in its contents and
/// in its header, with text the typographic replacements lengthen, and not
/// one reference.
const TITLED_WITHOUT_REFERENCES: &str = "= A Rather Long Title for a Book\n\
     :doctype: book\n:toc:\n\n== It's a chapter -- isn't it?\n\n\
     The author's words... and the reader's (C) -- all 'quoted'.\n";

#[test]
fn text_of_the_document_s_own_is_never_charged_to_its_references() {
    assert!(parse_within(TITLED_WITHOUT_REFERENCES, &growth_of_at_most(0)).is_ok());
}

#[test]
fn a_reference_is_charged_however_its_document_s_own_text_grows() {
    let value = "Lorem ipsum dolor sit amet consectetur. ".repeat(100);
    let source = format!("{TITLED_WITHOUT_REFERENCES}\n:a: {value}\n\n{{a}} {{a}}\n");

    let reason = refusal_within(&source, &growth_of_at_most(0));

    assert!(reason.contains("more than 0 bytes longer"), "{reason}");
    assert!(parse_within(&source, &growth_of_at_most(8 << 10)).is_ok());
}

#[test]
fn the_estimate_lowered_refuses_a_document_the_default_parses() {
    let source = referring(10);
    assert!(parse(&source).is_ok());

    let reason = refusal_within(&source, &estimate_of_at_most(16 << 10));

    assert!(
        reason.contains("could stand for more than 16384 bytes"),
        "{reason}"
    );
    assert!(
        reason.ends_with("raise the limit reference-estimate"),
        "{reason}"
    );
}

#[test]
fn the_estimate_raised_parses_a_document_the_default_refuses() {
    // The references are not replaced, but the estimate cannot know that.
    let value = "Lorem ipsum dolor sit amet consectetur. ".repeat(100);
    let source = format!(
        "= T\n:a: {value}\n\n[subs=none]\n{}\n\nend\n",
        "{a}".repeat(4_200)
    );
    assert!(refusal_of(&source).contains("16 MiB"));

    assert!(parse_within(&source, &estimate_of_at_most(32 << 20)).is_ok());
}

#[test]
fn a_document_cannot_raise_a_limit() {
    let value = "Lorem ipsum dolor sit amet consectetur. ".repeat(100);
    let mut source = format!(
        "= T\n:a: {value}\n:reference-growth: 4MiB\n:limit-reference-growth: 4MiB\n\
         :adocpdf-limits: reference-growth=4MiB\n:reference-estimate: 64MiB\n\n"
    );
    for _ in 0..26 {
        source.push_str(&"{a}".repeat(20));
        source.push_str("\n\n");
    }

    let reason = refusal_of(&source);

    assert!(reason.contains("more than 1 MiB longer"), "{reason}");
}
