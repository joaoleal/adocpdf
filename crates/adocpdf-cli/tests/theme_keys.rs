//! What `docs/theming.md` says of each key is true.
//!
//! Every key the page calls honoured is set, in a theme that extends the
//! default, to values of the kind its name asks for, and the documents of the
//! reference corpus are laid out under it. One of them has to come out
//! different from what the default makes of it, or the claim is false.
//!
//! The documents are compared as the engine's markup, which is everything the
//! engine is told: a key that changes nothing there changes nothing on a page.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fs;
use std::path::{Path, PathBuf};

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::Document;
use adocpdf_core::theme::ThemeSet;
use adocpdf_domain::document_plan::plan_document;
use adocpdf_domain::error::DomainError;
use adocpdf_domain::ports::{
    Date, DocumentParser, NoThemeFiles, ThemeFiles, ThemeRepository, ThemeRequest,
};
use adocpdf_theme::ShippedThemes;
use adocpdf_typst::emitter::emit;
use adocpdf_typst::fonts::Fonts;

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The keys the page says are honoured.
fn honoured() -> Vec<String> {
    let page = fs::read_to_string(workspace().join("docs/theming.md")).expect("the page exists");
    page.lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("| `")?;
            let (key, rest) = rest.split_once("` |")?;
            rest.trim_start()
                .starts_with("honoured")
                .then(|| key.to_owned())
        })
        .collect()
}

/// The documents of the reference corpus, and those beside this file that
/// have what the corpus lacks, parsed.
fn documents() -> Vec<(String, Document)> {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut paths: Vec<PathBuf> = ["theme_keys", "reference"]
        .into_iter()
        .flat_map(|dir| fs::read_dir(tests.join(dir)).unwrap())
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "adoc")
        })
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let source = fs::read_to_string(&path).unwrap();
            let outcome = AsciidocParser
                .parse(
                    &source,
                    "corpus.adoc",
                    today(),
                    &adocpdf_domain::limits::DocumentLimits::default(),
                )
                .unwrap();
            (path.display().to_string(), outcome.document)
        })
        .collect()
}

fn today() -> Date {
    Date::new(2026, 8, 16).unwrap()
}

/// What the engine is told of `document` under `themes`, or nothing where it
/// cannot be planned.
fn markup(document: &Document, themes: &ThemeSet) -> Option<String> {
    let plan = plan_document(document, themes).ok()?;
    Some(emit(&plan, &Fonts::load(plan.fonts())).markup)
}

/// A theme file.
struct Theme(String);

impl ThemeFiles for Theme {
    fn read(&self, _path: &Path, _limit: u64) -> Result<Vec<u8>, DomainError> {
        Ok(self.0.clone().into_bytes())
    }
}

/// The themes a file that extends the default and sets `key` to `value`
/// makes, where it loads.
fn themes_with(key: &str, value: &str) -> Option<ThemeSet> {
    let request = ThemeRequest {
        command_line: Some("changed-theme.yml".to_owned()),
        ..ThemeRequest::default()
    };
    let file = Theme(format!("extends: default\n{key}: {value}\n"));
    Some(
        ShippedThemes::new()
            .load(
                &request,
                &file,
                &adocpdf_domain::limits::ThemeLimits::default(),
            )
            .ok()?
            .themes,
    )
}

/// Values of the kind a key's name asks for, the likeliest first.
fn values_for(key: &str) -> Vec<&'static str> {
    let ends = |suffix: &str| key.ends_with(suffix);
    if key == "page_size" {
        vec!["A5", "Letter"]
    } else if key == "page_layout" {
        vec!["landscape"]
    } else if ends("color") {
        vec!["'FF0000'", "'00FF00'"]
    } else if ends("font_family") {
        vec!["Courier", "Helvetica"]
    } else if ends("font_style") {
        vec!["bold_italic", "normal", "italic"]
    } else if ends("text_transform") {
        vec!["uppercase", "lowercase", "none"]
    } else if ends("align") {
        vec!["right", "center", "left", "justify"]
    } else if ends("_style") {
        vec!["dashed", "double", "dotted", "solid"]
    } else if ends("text_decoration") {
        vec!["underline", "line-through", "none"]
    } else if ends("content") {
        vec!["'X'", "'%'"]
    } else if ends("levels") {
        vec!["all", "none", "'1'"]
    } else if ends("display") {
        vec!["none", "auto"]
    } else {
        vec![
            "37",
            "0.25",
            "[37, 41]",
            "[3, 5, 7, 11]",
            "'0.37in'",
            "true",
            "false",
            "none",
            "auto",
            "0",
            "'X'",
            "bold",
            "right",
            "dashed",
        ]
    }
}

#[test]
fn every_key_called_honoured_changes_what_is_set() {
    let keys = honoured();
    assert!(
        keys.len() > 100,
        "only {} keys are called honoured",
        keys.len()
    );
    let documents = documents();
    let defaults = ShippedThemes::new()
        .load(
            &ThemeRequest::default(),
            &NoThemeFiles,
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .unwrap()
        .themes;
    let before: Vec<Option<String>> = documents
        .iter()
        .map(|(_, document)| markup(document, &defaults))
        .collect();

    let unchanged: Vec<&String> = keys
        .iter()
        .filter(|key| {
            !values_for(key).into_iter().any(|value| {
                let Some(themes) = themes_with(key, value) else {
                    return false;
                };
                documents
                    .iter()
                    .zip(&before)
                    .any(|((_, document), before)| markup(document, &themes) != *before)
            })
        })
        .collect();

    assert!(
        unchanged.is_empty(),
        "these keys are called honoured and change nothing: {unchanged:#?}"
    );
}
