//! The themes and the fonts that ship with the program.
//!
//! The themes are Asciidoctor PDF's own files, byte for byte, so that a theme
//! which extends one of them, or copies a line of it, means here what it means
//! there. Two more are this project's: `wide` and `large-print`.

use adocpdf_core::fonts::FontData;

/// What stands in a catalog for the directory of the fonts that ship.
pub(crate) const FONTS_DIR: &str = "GEM_FONTS_DIR";

/// The theme files, by the name a document or another theme uses.
const THEMES: [(&str, &str); 11] = [
    ("base", include_str!("../assets/themes/base-theme.yml")),
    (
        "default",
        include_str!("../assets/themes/default-theme.yml"),
    ),
    (
        "default-for-print",
        include_str!("../assets/themes/default-for-print-theme.yml"),
    ),
    (
        "default-for-print-with-fallback-font",
        include_str!("../assets/themes/default-for-print-with-fallback-font-theme.yml"),
    ),
    (
        "default-for-print-with-font-fallbacks",
        include_str!("../assets/themes/default-for-print-with-font-fallbacks-theme.yml"),
    ),
    (
        "default-sans",
        include_str!("../assets/themes/default-sans-theme.yml"),
    ),
    (
        "default-sans-with-font-fallbacks",
        include_str!("../assets/themes/default-sans-with-font-fallbacks-theme.yml"),
    ),
    (
        "default-with-fallback-font",
        include_str!("../assets/themes/default-with-fallback-font-theme.yml"),
    ),
    (
        "default-with-font-fallbacks",
        include_str!("../assets/themes/default-with-font-fallbacks-theme.yml"),
    ),
    (
        "large-print",
        include_str!("../assets/themes/large-print-theme.yml"),
    ),
    ("wide", include_str!("../assets/themes/wide-theme.yml")),
];

/// Names each font file once, for the table below.
macro_rules! fonts {
    ($($file:literal),+ $(,)?) => {
        &[$(($file, include_bytes!(concat!("../assets/fonts/", $file)))),+]
    };
}

/// The font files, by name.
const FONTS: &[(&str, &[u8])] = fonts![
    "mplus1mn-bold-subset.ttf",
    "mplus1mn-bold_italic-subset.ttf",
    "mplus1mn-italic-subset.ttf",
    "mplus1mn-regular-subset.ttf",
    "notosans-bold-subset.ttf",
    "notosans-bold_italic-subset.ttf",
    "notosans-italic-subset.ttf",
    "notosans-regular-subset.ttf",
    "notoserif-bold-subset.ttf",
    "notoserif-bold_italic-subset.ttf",
    "notoserif-italic-subset.ttf",
    "notoserif-regular-subset.ttf",
];

/// The fonts the themes with fallbacks name, where this build has them.
#[cfg(feature = "fallback-fonts")]
const FALLBACK_FONTS: &[(&str, &[u8])] =
    fonts!["mplus1p-regular-fallback.ttf", "notoemoji-subset.ttf"];

/// Where this build leaves them out.
#[cfg(not(feature = "fallback-fonts"))]
const FALLBACK_FONTS: &[(&str, &[u8])] = &[];

/// The stand-ins for Helvetica, Times and Courier, where this build has them.
#[cfg(feature = "stand-in-fonts")]
const STAND_IN_FONTS: &[(&str, &[u8])] = fonts![
    "adocpdf-mono-bold.ttf",
    "adocpdf-mono-bold_italic.ttf",
    "adocpdf-mono-italic.ttf",
    "adocpdf-mono-regular.ttf",
    "adocpdf-sans-bold.ttf",
    "adocpdf-sans-bold_italic.ttf",
    "adocpdf-sans-italic.ttf",
    "adocpdf-sans-regular.ttf",
    "adocpdf-serif-bold.ttf",
    "adocpdf-serif-bold_italic.ttf",
    "adocpdf-serif-italic.ttf",
    "adocpdf-serif-regular.ttf",
];

/// Where this build leaves them out: the host may hand them in.
#[cfg(not(feature = "stand-in-fonts"))]
const STAND_IN_FONTS: &[(&str, &[u8])] = &[];

/// The families that stand in for the three a PDF reader has built in, by the
/// name a theme gives each, and the beginning of the names of their files.
pub(crate) const STAND_INS: [(&str, &str); 3] = [
    ("Helvetica", "adocpdf-sans"),
    ("Times-Roman", "adocpdf-serif"),
    ("Courier", "adocpdf-mono"),
];

/// What a stand-in is set in where neither the build nor the host has it: the
/// family the default theme gives the same kind of text, its name as a report
/// gives it, and the beginning and the end of the names of its files.
pub(crate) const SUBSTITUTES: [(&str, &str, &str, &str); 3] = [
    ("Helvetica", "Noto Serif", "notoserif", "-subset"),
    ("Times-Roman", "Noto Serif", "notoserif", "-subset"),
    ("Courier", "M+ 1mn", "mplus1mn", "-subset"),
];

/// The text of the theme called `name`.
pub(crate) fn theme(name: &str) -> Option<&'static str> {
    THEMES
        .iter()
        .find_map(|(shipped, text)| (*shipped == name).then_some(*text))
}

/// The bytes of the font file called `name`.
pub(crate) fn font(name: &str) -> Option<FontData> {
    FONTS
        .iter()
        .chain(FALLBACK_FONTS)
        .chain(STAND_IN_FONTS)
        .find_map(|(shipped, bytes)| (*shipped == name).then(|| FontData::new(*bytes)))
}

/// The bytes of the stand-in face called `name`, where this build ships it.
pub(crate) fn stand_in(name: &str) -> Option<FontData> {
    STAND_IN_FONTS
        .iter()
        .find_map(|(shipped, bytes)| (*shipped == name).then(|| FontData::new(*bytes)))
}

/// The name of every theme that ships.
#[cfg(test)]
pub(crate) fn theme_names() -> impl Iterator<Item = &'static str> {
    THEMES.iter().map(|(name, _)| *name)
}
