//! What the renderer produces today, pinned byte for byte.
//!
//! Each input under `tests/characterisation/inputs/`, and each document under
//! `tests/fixtures/`, is parsed, planned and emitted. The resulting Typst
//! markup and skip report are compared with a stored expected file. The corpus
//! exists so that a change meant to leave rendering alone — replacing how the
//! AsciiDoc adapter reads the parser, for one — can show that it did, rather
//! than claim it.
//!
//! On a mismatch the test writes the output beside the expected file as
//! `*.actual`, for diffing, and fails. It never writes an expected file: a
//! difference is either a defect or an intended change, and only a person can
//! say which. An intended change is accepted by replacing the expected file by
//! hand, in a commit that says why.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_domain::document_plan::plan_document;
use adocpdf_domain::ports::{Date, DocumentParser, NoThemeFiles, ThemeRepository};
use adocpdf_theme::ShippedThemes;
use adocpdf_typst::emitter::emit;
use adocpdf_typst::fonts::Fonts;

fn tests_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests")
}

/// The name of the file that holds what the markup of an empty document says.
///
/// Every document begins with it, so it is recorded once: a change to a default
/// changes this file, and the others show only what they are about.
const PREAMBLE: &str = "preamble";

/// `rendered` with the lines at the start of its markup that `preamble` begins
/// with left out, and their number in their place.
fn without_preamble(rendered: &str, preamble: &str) -> String {
    let shared = rendered
        .lines()
        .zip(preamble.lines())
        .take_while(|(line, other)| line == other)
        .count();
    let rest: String = rendered.split_inclusive('\n').skip(shared).collect();
    format!("--- {shared} lines of {PREAMBLE}.expected ---\n{rest}")
}

/// Every input, in a stable order, with the name its expected file uses.
fn inputs() -> Vec<(String, PathBuf)> {
    let mut found = Vec::new();
    for (directory, prefix) in [
        (tests_dir().join("characterisation/inputs"), ""),
        (tests_dir().join("fixtures"), "fixture-"),
    ] {
        for entry in fs::read_dir(&directory).expect("the corpus directory exists") {
            let path = entry.expect("a readable directory entry").path();
            if path
                .extension()
                .is_some_and(|extension| extension == "adoc")
            {
                let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
                found.push((format!("{prefix}{stem}"), path));
            }
        }
    }
    found.sort();
    found
}

/// Everything the renderer decided about one document, as text.
fn render(source: &str, origin: &str) -> String {
    let today = Date::new(2026, 8, 20).expect("a real date");
    let mut out = String::new();

    let outcome = match AsciidocParser.parse(
        source,
        origin,
        today,
        &adocpdf_domain::limits::DocumentLimits::default(),
    ) {
        Ok(outcome) => outcome,
        Err(error) => {
            let _ = writeln!(out, "--- parse error ---\n{error}");
            return out;
        }
    };

    // The themes the binary ships, so a document naming one plans as it would
    // for a user rather than failing on an unknown theme. A section theme is
    // loaded only where it is asked for, as the render asks for those its
    // sections name.
    let mut request = outcome.theme.clone();
    request.sections = vec!["wide".to_owned(), "large-print".to_owned()];
    let themes = ShippedThemes::new()
        .load(
            &request,
            &NoThemeFiles,
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .expect("the built-in themes load")
        .themes;
    match plan_document(&outcome.document, &themes) {
        Ok(plan) => {
            out.push_str("--- markup ---\n");
            let fonts = Fonts::load(plan.fonts());
            out.push_str(&emit(&plan, &fonts).markup);
        }
        Err(error) => {
            let _ = writeln!(out, "--- plan error ---\n{error}");
        }
    }

    out.push_str("\n--- skipped ---\n");
    for skipped in &outcome.skipped {
        let _ = writeln!(
            out,
            "{} at {}:{}",
            skipped.construct, skipped.location.line, skipped.location.column
        );
    }
    out
}

#[test]
fn every_corpus_document_renders_as_recorded() {
    let expected_dir = tests_dir().join("characterisation/expected");
    let mut differing = Vec::new();

    let preamble = render("", "preamble.adoc");
    let rendered = inputs().into_iter().map(|(name, path)| {
        let source = fs::read_to_string(&path).expect("a corpus input is UTF-8 text");
        let actual = render(&source, &format!("{name}.adoc"));
        let actual = without_preamble(&actual, &preamble);
        (name, actual)
    });

    for (name, actual) in std::iter::once((PREAMBLE.to_owned(), preamble.clone())).chain(rendered) {
        let expected_path = expected_dir.join(format!("{name}.expected"));
        let actual_path = expected_dir.join(format!("{name}.actual"));

        if fs::read_to_string(&expected_path).ok().as_deref() == Some(actual.as_str()) {
            // A stale `.actual` from an earlier failing run would mislead
            // whoever diffs next.
            if actual_path.exists() {
                fs::remove_file(&actual_path).expect("a stale actual file can be removed");
            }
        } else {
            fs::create_dir_all(&expected_dir).expect("the expected directory can be created");
            fs::write(&actual_path, &actual).expect("the actual output can be written");
            differing.push(name);
        }
    }

    assert!(
        differing.is_empty(),
        "these corpus documents no longer render as recorded; compare each \
         `.actual` with its `.expected` under tests/characterisation/expected: \
         {differing:?}"
    );
}

#[test]
fn the_corpus_covers_every_recorded_input() {
    // An expected file with no input is a deleted case that still looks
    // covered.
    let expected_dir = tests_dir().join("characterisation/expected");
    let names: Vec<String> = inputs().into_iter().map(|(name, _)| name).collect();

    for entry in fs::read_dir(&expected_dir).expect("the expected directory exists") {
        let path = entry.expect("a readable directory entry").path();
        if path
            .extension()
            .is_some_and(|extension| extension == "expected")
        {
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            assert!(
                stem == PREAMBLE || names.contains(&stem),
                "{stem}.expected has no input; remove it or restore the input"
            );
        }
    }
}
