//! Termination, checked against every input that was ever measured.
//!
//! `asciidoc-parser` 0.29 did not return on two families of input: a vertical
//! tab or form feed, and a carriage return followed by whitespace other than a
//! line feed. Both were found by probing the real parser rather than by reading
//! it, and both were refused at the parse boundary. 0.31.3 returns on all of
//! them, so the refusals were withdrawn, and the measurements are kept here as
//! sweeps that assert each input now renders.
//!
//! The widest sweep is the specification's own: every string of up to four
//! characters over carriage return, line feed, tab, space, vertical tab, form
//! feed and a letter — 2,801 inputs, the empty one included. Each runs under a
//! time bound, so a hang names the input it hung on rather than stalling the
//! suite until CI kills it.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_domain::ports::{Date, DocumentParser};

/// The bound for one input, the same one `hang_regressions.rs` uses.
///
/// Generous on purpose: each input either returns in milliseconds or does not
/// return at all.
const BUDGET: Duration = Duration::from_secs(20);

fn renders(source: &str) -> bool {
    AsciidocParser::new()
        .parse(
            source,
            "sweep.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .is_ok()
}

/// Every string over `alphabet` of length `shortest` to `longest`, inclusive.
fn every_string(alphabet: &[char], shortest: usize, longest: usize) -> Vec<String> {
    let mut strings = Vec::new();
    for length in shortest..=longest {
        let mut indices = vec![0_usize; length];
        loop {
            strings.push(indices.iter().map(|&i| alphabet[i]).collect());

            // Odometer over the alphabet.
            let mut position = length;
            let mut carried = true;
            while carried && position > 0 {
                position -= 1;
                indices[position] += 1;
                carried = indices[position] >= alphabet.len();
                if carried {
                    indices[position] = 0;
                }
            }
            if carried {
                break;
            }
        }
    }
    strings
}

/// The pattern every hang in the carriage-return family held under 0.29.
fn holds_the_pattern(source: &str) -> bool {
    let characters: Vec<char> = source.chars().collect();
    characters
        .windows(2)
        .any(|pair| pair[0] == '\r' && pair[1].is_whitespace() && pair[1] != '\n')
}

/// Parses each input on a worker thread, and fails naming the first input that
/// does not return within [`BUDGET`] or does not render.
///
/// One worker parses every input in turn and reports each as it finishes; the
/// bound applies to the wait for each report, so it is a per-input bound while
/// the sweep as a whole takes only as long as the parsing does. A stuck worker
/// is leaked: safe Rust cannot kill a thread, and the test is about to fail.
fn every_input_returns_and_renders(inputs: &[String]) {
    let (report, reports) = mpsc::channel();
    let expected = inputs.len();

    let worker_inputs = inputs.to_vec();
    thread::spawn(move || {
        for (index, source) in worker_inputs.iter().enumerate() {
            let rendered = renders(source);
            if report.send((index, rendered)).is_err() {
                return;
            }
        }
    });

    for (index, source) in inputs.iter().enumerate() {
        let Ok((reported, rendered)) = reports.recv_timeout(BUDGET) else {
            panic!("{source:?} did not return within {BUDGET:?}");
        };
        assert_eq!(reported, index, "reports arrive in order");
        assert!(rendered, "{source:?} returned but did not render");
    }

    assert_eq!(
        reports.recv_timeout(BUDGET).ok(),
        None,
        "the worker reported more than the {expected} inputs it was given"
    );
}

#[test]
fn every_short_document_over_the_troublesome_characters_returns() {
    let alphabet = ['\r', '\n', '\t', ' ', '\u{b}', '\u{c}', 'a'];
    let inputs = every_string(&alphabet, 0, 4);

    assert_eq!(
        inputs.len(),
        2801,
        "the sweep covers 7^0 + 7^1 + 7^2 + 7^3 + 7^4 inputs"
    );

    every_input_returns_and_renders(&inputs);
}

#[test]
fn every_input_that_holds_the_carriage_return_pattern_renders() {
    // The sweep that found the carriage-return family: 138 of these 780 did
    // not return under 0.29, and every one of those held the pattern.
    let inputs = every_string(&['\r', '\n', '\t', ' ', 'a'], 1, 4);
    assert_eq!(
        inputs.len(),
        780,
        "the sweep covers 5^1 + 5^2 + 5^3 + 5^4 inputs"
    );

    let holding: Vec<String> = inputs
        .into_iter()
        .filter(|source| holds_the_pattern(source))
        .collect();
    assert!(
        holding.len() > 130,
        "the pattern should cover every one of the 138 measured hangs, got {}",
        holding.len()
    );

    every_input_returns_and_renders(&holding);
}

#[test]
fn no_input_without_the_pattern_is_refused() {
    for source in [
        "a",
        "a\nb",
        "\r",
        "\ra",
        "a\r",
        "\r\n",
        "\r\na",
        "a\r\nb\r\n",
    ] {
        assert!(
            !holds_the_pattern(source),
            "the test's own premise is wrong for {source:?}"
        );
        assert!(renders(source), "{source:?} must render");
    }
}

#[test]
fn every_input_holding_a_vertical_tab_or_form_feed_renders() {
    // The same measurement for the other family: of the inputs over
    // `{VT, LF, tab, space, 'a'}`, 226 did not return under 0.29, and every
    // one of them held the character.
    let holding: Vec<String> = every_string(&['\u{b}', '\n', '\t', ' ', 'a'], 1, 3)
        .into_iter()
        .filter(|source| source.contains('\u{b}'))
        .collect();
    assert!(
        holding.len() > 60,
        "expected many such inputs, got {}",
        holding.len()
    );

    every_input_returns_and_renders(&holding);
}

#[test]
fn the_shapes_that_defeated_the_narrower_rules_all_render() {
    // Each of these hung under 0.29, and each escaped a rule that looked
    // sufficient when it was written.
    every_input_returns_and_renders(&[
        "\u{c}".to_owned(),         // whitespace-only: the original finding
        "[;;\n\u{b}".to_owned(),    // has content: defeated the whitespace-only rule
        ";toc::  \u{c}".to_owned(), // shares its line: defeated the alone-on-a-line rule
    ]);
}

#[test]
fn a_windows_document_of_any_size_is_unaffected() {
    let mut document = String::new();
    for index in 0..200 {
        use std::fmt::Write as _;
        let _ = write!(document, "Line {index} with *bold* text.\r\n\r\n");
    }

    assert!(
        !holds_the_pattern(&document),
        "CRLF text puts a line feed after every carriage return"
    );
    assert!(renders(&document), "a Windows document must render");
}
