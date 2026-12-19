//! What one render may cost.
//!
//! The limits exist to protect a render from hostile input, so the input may
//! not raise them: they come with the request, from whoever runs the program,
//! and nothing a document or a theme says reaches them. Each defaults to the
//! value the project chose, and any whole number is allowed, zero included:
//! whoever runs the program owns the machine it runs on.

/// Every limit of a render, in the parts each port is handed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Limits {
    /// What the parser is held to.
    pub document: DocumentLimits,
    /// What loading the themes is held to.
    pub theme: ThemeLimits,
    /// What the renderer is held to.
    pub render: RenderLimits,
}

/// What reading a document may cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentLimits {
    /// How many bytes of text attribute references may add to a document:
    /// `reference-growth`.
    pub reference_growth: usize,
    /// How many bytes of text a document's references may stand for, as
    /// estimated before it is parsed: `reference-estimate`.
    pub reference_estimate: usize,
    /// How many times the conditionals of a document are settled again:
    /// `conditional-rounds`.
    pub conditional_rounds: usize,
}

impl Default for DocumentLimits {
    fn default() -> Self {
        Self {
            reference_growth: 1 << 20,
            reference_estimate: 16 << 20,
            conditional_rounds: 16,
        }
    }
}

/// What loading a render's themes may cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeLimits {
    /// How many times a render may apply a theme file: `theme-applications`.
    pub applications: usize,
    /// How many bytes of theme text a render may apply: `theme-text`.
    pub text: u64,
    /// How many bytes of text one theme file may stand for once its aliases
    /// are followed: `theme-file-text`.
    pub file_text: usize,
    /// How many values a render may apply: `theme-values`.
    pub values: usize,
    /// How many terms a render may work out: `theme-terms`.
    pub terms: usize,
    /// How many bytes of keys and values a render may store: `theme-stored`.
    pub stored: usize,
    /// How many families the font catalogs of a render may name:
    /// `font-families`.
    pub families: usize,
    /// How many font files the catalogs of a render may name: `font-files`.
    pub files: usize,
    /// How many faces the themes of a render may need: `font-faces`.
    pub faces: usize,
    /// How many families a theme may fall back on: `font-fallbacks`.
    pub fallbacks: usize,
    /// How many bytes one theme file may be: `theme-file-size`.
    pub file_size: u64,
    /// How many files one theme may be made of: `theme-files`.
    pub files_per_theme: usize,
    /// How deep one theme file may nest: `theme-depth`.
    pub depth: usize,
    /// How many parts one theme file may have: `theme-events`.
    pub events: usize,
    /// How long an expression a theme works out may be: `theme-expression`.
    pub expression: usize,
    /// How many bytes one font file may be: `font-file-size`.
    pub font_file_size: u64,
    /// How many bytes all the fonts of a render may be: `font-total-size`.
    pub font_total_size: u64,
    /// How many characters the leader of a contents entry may have:
    /// `toc-leader`.
    pub leader: usize,
}

impl Default for ThemeLimits {
    fn default() -> Self {
        Self {
            applications: 256,
            text: 8 << 20,
            file_text: 4 << 20,
            values: 200_000,
            terms: 200_000,
            stored: 16 << 20,
            families: 1_024,
            files: 256,
            faces: 256,
            fallbacks: 16,
            file_size: 1 << 20,
            files_per_theme: 32,
            depth: 64,
            events: 100_000,
            expression: 1_000,
            font_file_size: 32 << 20,
            font_total_size: 128 << 20,
            leader: 100,
        }
    }
}

/// What laying a document out may cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RenderLimits {
    /// How many faces the engine may be given: `font-faces`. The themes are
    /// held to it when they are loaded; this is the renderer's backstop.
    pub faces: usize,
}

impl Default for RenderLimits {
    fn default() -> Self {
        Self { faces: 256 }
    }
}

/// The words a refusal or a report ends with, naming the limit called `name`.
///
/// Each delivery mechanism says how to raise it in its own words: the
/// command line puts its option in the place of these.
#[must_use]
pub fn raise(name: &str) -> String {
    format!("{RAISE}{name}")
}

/// What [`raise`] begins with.
pub const RAISE: &str = "raise the limit ";

/// A size as a message gives it: in mebibytes where it is a whole number of
/// them, and in bytes otherwise, so that `--limit X=1024` is said back as
/// it was given rather than rounded.
#[must_use]
pub fn size(bytes: u64) -> String {
    const MIB: u64 = 1 << 20;
    if bytes >= MIB && bytes.is_multiple_of(MIB) {
        format!("{} MiB", bytes / MIB)
    } else {
        format!("{bytes} bytes")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_is_said_in_mebibytes_only_when_it_is_whole_ones() {
        assert_eq!(size(16 << 20), "16 MiB");
        assert_eq!(size(1 << 20), "1 MiB");
        assert_eq!(size(1024), "1024 bytes");
        assert_eq!(size((1 << 20) + 1), "1048577 bytes");
        assert_eq!(size(0), "0 bytes");
    }

    #[test]
    fn the_defaults_are_the_values_the_project_chose() {
        let limits = Limits::default();

        assert_eq!(limits.document.reference_growth, 1_048_576);
        assert_eq!(limits.theme.faces, limits.render.faces);
        assert_eq!(limits.theme.font_total_size, 134_217_728);
        assert_eq!(limits.theme.leader, 100);
    }

    #[test]
    fn a_limit_is_named_for_whoever_raises_it() {
        assert_eq!(
            raise("reference-growth"),
            "raise the limit reference-growth"
        );
    }
}
