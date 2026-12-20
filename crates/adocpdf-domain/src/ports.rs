//! The traits through which the application reaches the outside world.
//!
//! Every one of these is implemented in the frameworks ring —
//! `adocpdf-asciidoc`, `adocpdf-typst` or `adocpdf-host` — and injected at a
//! composition root. The domain names the contract; it never names the
//! technology satisfying it.

use std::path::{Path, PathBuf};

use adocpdf_core::theme::ThemeSet;

use crate::document_plan::LayoutPlan;
use crate::error::{DomainError, SourceLocation};
use crate::limits::{DocumentLimits, RenderLimits, ThemeLimits};
use crate::sandbox::SandboxedPath;
use crate::supplied_fonts::SuppliedFonts;

/// A calendar date, with no time and no zone.
///
/// Rendering needs a date and nothing finer, and a date carries no ambiguity
/// about which instant it refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// The year.
    pub year: i32,
    /// The month, 1 to 12.
    pub month: u8,
    /// The day of the month, 1 to 31.
    pub day: u8,
}

impl Date {
    /// Creates a date.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidDate`] when the month is outside 1 to 12, or the day
    /// outside 1 to 31. The check is deliberately coarse: this type exists to
    /// carry a date into the renderer, not to do calendar arithmetic.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, InvalidDate> {
        if !(1..=12).contains(&month) {
            return Err(InvalidDate::Month { month });
        }
        if !(1..=31).contains(&day) {
            return Err(InvalidDate::Day { day });
        }
        Ok(Self { year, month, day })
    }
}

/// A date that cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidDate {
    /// The month was outside 1 to 12.
    #[error("month must be between 1 and 12, got {month}")]
    Month {
        /// The month that was proposed.
        month: u8,
    },
    /// The day was outside 1 to 31.
    #[error("day must be between 1 and 31, got {day}")]
    Day {
        /// The day that was proposed.
        day: u8,
    },
}

/// Supplies the date a render should use.
///
/// A port rather than a direct call to the host clock, because a render that
/// reads the wall clock cannot be reproducible. Both the layout engine and the
/// AsciiDoc parser want a date; both get it from here, so they agree.
pub trait Clock {
    /// The date to treat as today.
    fn today(&self) -> Date;
}

/// Reads and writes files inside the sandbox.
///
/// Every method takes a [`SandboxedPath`], so confinement is checked by the
/// type system rather than by remembering to call a validator.
pub trait SourceStore {
    /// Reads a source document as text.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InputNotFound`] when the file does not exist, or
    /// [`DomainError::InputUnreadable`] when it exists but cannot be read.
    fn read(&self, path: &SandboxedPath) -> Result<String, DomainError>;

    /// Reads a file as bytes, and refuses one larger than `limit` bytes before
    /// reading all of it.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InputNotFound`] when the file does not exist,
    /// [`DomainError::TooLarge`] when it is larger than `limit`, and
    /// [`DomainError::InputUnreadable`] when it cannot be read.
    fn read_bytes(&self, path: &SandboxedPath, limit: u64) -> Result<Vec<u8>, DomainError>;

    /// Writes the finished document.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::OutputUnwritable`] when the file cannot be
    /// created or written.
    fn write(&self, path: &SandboxedPath, bytes: &[u8]) -> Result<(), DomainError>;
}

/// A construct the parser understood but this renderer does not yet support.
///
/// Collected rather than treated as fatal: aborting on the first unsupported
/// construct would make the renderer useless against any real document. Every
/// one is reported so the omission is never silent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedConstruct {
    /// What was skipped, named the way an author would recognise it.
    pub construct: String,
    /// Where it appeared in the source.
    pub location: SourceLocation,
    /// The file it is in, where that is not the document: a theme file.
    pub file: Option<String>,
}

impl SkippedConstruct {
    /// Something the document has.
    #[must_use]
    pub const fn in_document(construct: String, location: SourceLocation) -> Self {
        Self {
            construct,
            location,
            file: None,
        }
    }
}

/// What a parse produced.
#[derive(Debug, Clone, PartialEq)]
pub struct ParseOutcome {
    /// The document, containing only supported constructs.
    pub document: adocpdf_core::document::Document,
    /// What the header asks of the theme.
    pub theme: ThemeRequest,
    /// Everything left out, in source order.
    pub skipped: Vec<SkippedConstruct>,
}

/// The value a document gave an attribute, as it wrote it.
///
/// What it means is for the theme repository to say: a page size has the same
/// names in a theme file as in a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asked {
    /// The value.
    pub value: String,
    /// Where the document gave it.
    pub location: SourceLocation,
}

/// What a document's header asks of its theme.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ThemeRequest {
    /// The size of its pages.
    pub page_size: Option<Asked>,
    /// Which way up they are.
    pub page_layout: Option<Asked>,
    /// The margins around the text.
    pub page_margin: Option<Asked>,
    /// How the lines of body text sit.
    pub text_alignment: Option<Asked>,
    /// Its theme, by name or as a file.
    pub theme: Option<Asked>,
    /// Where its themes are looked for.
    pub themes_dir: Option<Asked>,
    /// Where the fonts of its theme are looked for.
    pub fonts_dir: Option<Asked>,
    /// What it is for: `screen`, `print` or `prepress`.
    pub media: Option<Asked>,
    /// The language it is written in, `lang`: the one its theme divides
    /// words in where the theme says only that they are divided.
    pub language: Option<Asked>,
    /// The theme the command line names. It wins over the document's. A file
    /// it names is in the document's themes directory where there is one,
    /// and otherwise where the program runs, not beside the document.
    pub command_line: Option<String>,
    /// The directory of the document, as written: what `{docdir}` stands for,
    /// and where a file the document names is looked for.
    pub document_dir: PathBuf,
    /// The themes its sections name, each once, in the order they are named.
    pub sections: Vec<String>,
    /// The stand-in faces the host handed in, for a build that leaves them
    /// out.
    pub supplied: SuppliedFonts,
}

/// What loading the themes produced.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LoadedThemes {
    /// The themes, with the fonts they use.
    pub themes: ThemeSet,
    /// What the document asked for that means nothing.
    pub skipped: Vec<SkippedConstruct>,
}

/// Reads the files a theme names: other themes, and fonts.
///
/// The repository of themes never opens a file itself. What it is handed
/// decides what it may read, so that a theme is confined as a document is.
pub trait ThemeFiles {
    /// Reads the file at `path`, written as on a command line: a relative
    /// path is relative to where the program runs.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InputNotFound`] where there is no such file,
    /// [`DomainError::PathOutsideRoot`] where it is outside the project root,
    /// [`DomainError::TooLarge`] where it is larger than `limit` bytes, and
    /// [`DomainError::InputUnreadable`] where it cannot be read.
    fn read(&self, path: &Path, limit: u64) -> Result<Vec<u8>, DomainError>;
}

/// No files at all, where there is nothing to read them from: what ships is
/// all there is.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoThemeFiles;

impl ThemeFiles for NoThemeFiles {
    fn read(&self, path: &Path, _limit: u64) -> Result<Vec<u8>, DomainError> {
        Err(DomainError::InputNotFound {
            path: path.display().to_string(),
        })
    }
}

/// Turns AsciiDoc source into the document model.
pub trait DocumentParser {
    /// Parses `source`.
    ///
    /// `origin` names the document for diagnostics. `today` is the date the
    /// parser should use when resolving any date-dependent attribute, so that
    /// parsing is reproducible. `limits` bound what the document may cost.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::ParseFailed`] when the source is not valid
    /// AsciiDoc, or [`DomainError::ReferenceOutsideRoot`] when the document
    /// refers to a file outside the project root.
    fn parse(
        &self,
        source: &str,
        origin: &str,
        today: Date,
        limits: &DocumentLimits,
    ) -> Result<ParseOutcome, DomainError>;
}

/// Supplies the themes a document may use.
pub trait ThemeRepository {
    /// Loads the available themes, the document's own as `request` asks for it,
    /// reading what files it needs from `files`, within `limits`.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidTheme`] when a theme's settings are not
    /// usable, and the errors of [`ThemeFiles::read`] that stop a render: a
    /// file outside the project root, or a font that cannot be read.
    fn load(
        &self,
        request: &ThemeRequest,
        files: &dyn ThemeFiles,
        limits: &ThemeLimits,
    ) -> Result<LoadedThemes, DomainError>;
}

/// What laying a document out produced.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Rendered {
    /// The PDF.
    pub pdf: Vec<u8>,
    /// The characters no typeface could print, once each, in order of their
    /// code points.
    pub missing: Vec<char>,
}

/// Lays a planned document out and produces PDF bytes.
///
/// The renderer receives a [`LayoutPlan`] rather than a document and a theme
/// set: deciding which theme applies where is a business rule, already settled
/// before this port is called. What is left here is typesetting.
pub trait DocumentRenderer {
    /// Renders the plan to PDF bytes, within `limits`.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::LayoutFailed`] when the document cannot be laid
    /// out.
    fn render(
        &self,
        plan: &LayoutPlan,
        origin: &str,
        today: Date,
        limits: &RenderLimits,
    ) -> Result<Rendered, DomainError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ordinary_date_is_accepted() {
        let date = Date::new(2026, 8, 16).unwrap();

        assert_eq!((date.year, date.month, date.day), (2026, 8, 16));
    }

    #[test]
    fn a_month_outside_the_year_is_rejected() {
        assert_eq!(Date::new(2026, 0, 1), Err(InvalidDate::Month { month: 0 }));
        assert_eq!(
            Date::new(2026, 13, 1),
            Err(InvalidDate::Month { month: 13 })
        );
    }

    #[test]
    fn a_day_outside_the_month_is_rejected() {
        assert_eq!(Date::new(2026, 1, 0), Err(InvalidDate::Day { day: 0 }));
        assert_eq!(Date::new(2026, 1, 32), Err(InvalidDate::Day { day: 32 }));
    }

    #[test]
    fn a_rejected_date_says_what_was_wrong() {
        assert!(
            Date::new(2026, 13, 1)
                .unwrap_err()
                .to_string()
                .contains("13")
        );
    }
}
