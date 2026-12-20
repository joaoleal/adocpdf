//! Arbitrary bytes as a font file an author's theme names.
//!
//! A font file is the largest untrusted input a render reads, and it is parsed
//! twice: once to find what it is, and once by the layout engine. Both must
//! refuse a malformed file with an error and never panic.
//!
//! The theme is fixed and names the file for every style of one family; the
//! fuzzer's bytes are the file. Nothing is laid out: what is under test is the
//! step that turns the catalog into the engine's fonts, and emission measuring
//! with them.

#![no_main]

use std::path::Path;

use adocpdf_core::fonts::FontCatalog;
use adocpdf_domain::error::DomainError;
use adocpdf_domain::limits::ThemeLimits;
use adocpdf_domain::ports::{ThemeFiles, ThemeRepository, ThemeRequest};
use adocpdf_theme::ShippedThemes;
use adocpdf_typst::fonts::Fonts;
use libfuzzer_sys::fuzz_target;

const THEME: &[u8] = b"extends: default
font:
  catalog:
    Fuzzed: fuzzed.ttf
base:
  font-family: Fuzzed
";

struct Files<'a>(&'a [u8]);

impl ThemeFiles for Files<'_> {
    fn read(&self, path: &Path, _limit: u64) -> Result<Vec<u8>, DomainError> {
        if path.extension().is_some_and(|extension| extension == "yml") {
            Ok(THEME.to_vec())
        } else {
            Ok(self.0.to_vec())
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let request = ThemeRequest {
        command_line: Some("fuzz-theme.yml".to_owned()),
        ..ThemeRequest::default()
    };
    let Ok(loaded) = ShippedThemes::new().load(&request, &Files(data), &ThemeLimits::default())
    else {
        return;
    };
    let catalog: &FontCatalog = loaded.themes.fonts();
    let fonts = Fonts::load(catalog);
    let family = adocpdf_core::typography::FontFamily::new("Fuzzed").ok();
    if let Some(family) = family {
        for style in adocpdf_core::style::FontStyle::ALL {
            let _ = fonts.reach(&family, style);
            let _ = fonts.unreadable(&family, style);
        }
    }
});
