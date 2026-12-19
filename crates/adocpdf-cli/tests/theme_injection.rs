//! The injection rule for a theme's text, with the engine as its oracle.
//!
//! A theme file is as untrusted as a document. Every key whose text reaches the
//! page is set here to text full of the engine's own syntax, and the page has
//! to show that text, character for character, and nothing else happen. A key
//! whose text names something, a typeface, has to be refused as a name or
//! used as one, and never reach an instruction.
//!
//! A full layout per case makes this slow, so the count is low, as in
//! `adocpdf-typst/tests/injection.rs`.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use std::path::Path;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::theme::ThemeSet;
use adocpdf_domain::document_plan::plan_document;
use adocpdf_domain::error::DomainError;
use adocpdf_domain::ports::{
    Date, DocumentParser, DocumentRenderer, ThemeFiles, ThemeRepository, ThemeRequest,
};
use adocpdf_theme::ShippedThemes;
use adocpdf_typst::renderer::TypstRenderer;
use proptest::prelude::*;

/// Every key of a theme whose text is set on the page as it is written.
const TEXT_KEYS: [&str; 1] = ["toc_dot_leader_content"];

/// Every key of a theme whose text names a typeface.
const NAME_KEYS: [&str; 2] = ["base_font_family", "heading_font_family"];

/// The one theme file there is.
struct Theme(String);

impl ThemeFiles for Theme {
    fn read(&self, _path: &Path, _limit: u64) -> Result<Vec<u8>, DomainError> {
        Ok(self.0.clone().into_bytes())
    }
}

/// The themes a file that extends the default and sets `key` to `text` makes.
fn themes(key: &str, text: &str) -> ThemeSet {
    // Single quotes take everything but a single quote as it is.
    let quoted = text.replace('\'', "''");
    let request = ThemeRequest {
        command_line: Some("hostile-theme.yml".to_owned()),
        ..ThemeRequest::default()
    };
    ShippedThemes::new()
        .load(
            &request,
            &Theme(format!("extends: default\n{key}: '{quoted}'\n")),
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .expect("a theme with one odd value still loads")
        .themes
}

/// Short text made of what the engine's markup gives meaning to, and letters.
fn hostile() -> impl Strategy<Value = String> {
    "[#\\[\\]{}()\"\\\\$*_=<>@/:;`~'a-z]{1,3}"
}

const DOCUMENT: &str = "= Title\n:toc:\n\n== One\n\nText.\n\n== Two\n\nMore.\n";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn a_theme_s_text_prints_as_itself(text in hostile()) {
        for key in TEXT_KEYS {
            let pages = layout::render_with(DOCUMENT, &themes(key, &text));

            let printed: String = pages.iter().map(layout::Page::text).collect();
            prop_assert!(printed.contains(&text), "{key}: {text:?} not in {printed:?}");
            prop_assert!(printed.contains("Text.") && printed.contains("More."));
        }
    }

    #[test]
    fn a_theme_s_name_is_refused_or_used_as_a_name(text in hostile()) {
        for key in NAME_KEYS {
            let themes = themes(key, &text);

            match rendered(&themes) {
                Ok(pdf) => prop_assert!(pdf.starts_with(b"%PDF")),
                Err(DomainError::LayoutFailed { reason, .. }) => {
                    prop_assert!(reason.contains("which no font provides"), "{key}: {reason}");
                }
                Err(other) => prop_assert!(false, "{key}: {other}"),
            }
        }
    }
}

/// The document rendered under `themes`, or why it could not be.
fn rendered(themes: &ThemeSet) -> Result<Vec<u8>, DomainError> {
    let today = Date::new(2026, 8, 16).unwrap();
    let outcome = AsciidocParser.parse(
        DOCUMENT,
        "hostile.adoc",
        today,
        &adocpdf_domain::limits::DocumentLimits::default(),
    )?;
    let plan = plan_document(&outcome.document, themes)?;
    Ok(TypstRenderer::new()
        .render(
            &plan,
            "hostile.adoc",
            today,
            &adocpdf_domain::limits::RenderLimits::default(),
        )?
        .pdf)
}
