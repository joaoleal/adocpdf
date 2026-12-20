//! Arbitrary bytes as an author's theme file, through the theme loader.
//!
//! A theme file is as untrusted as a document: it is read from the project,
//! often from somebody else. The claim is the same as for a document: no
//! input, however malformed, causes a panic or a hang. An error is a
//! legitimate outcome; a panic is the finding.
//!
//! The file is served from memory. It is the document's theme, and it extends
//! itself and a second copy of itself, so `extends`, variables and every key
//! are exercised with no filesystem call.

#![no_main]

use std::path::Path;

use adocpdf_domain::error::DomainError;
use adocpdf_domain::limits::ThemeLimits;
use adocpdf_domain::ports::{ThemeFiles, ThemeRepository, ThemeRequest};
use adocpdf_theme::ShippedThemes;
use libfuzzer_sys::fuzz_target;

/// Every file the theme names has the fuzzer's bytes.
struct Fuzzed<'a>(&'a [u8]);

impl ThemeFiles for Fuzzed<'_> {
    fn read(&self, path: &Path, limit: u64) -> Result<Vec<u8>, DomainError> {
        if u64::try_from(self.0.len()).unwrap_or(u64::MAX) > limit {
            return Err(DomainError::TooLarge {
                path: path.display().to_string(),
                limit,
            });
        }
        Ok(self.0.to_vec())
    }
}

fuzz_target!(|data: &[u8]| {
    let request = ThemeRequest {
        command_line: Some("fuzz-theme.yml".to_owned()),
        sections: vec!["fuzz".to_owned()],
        ..ThemeRequest::default()
    };
    let _ = ShippedThemes::new().load(&request, &Fuzzed(data), &ThemeLimits::default());
});
