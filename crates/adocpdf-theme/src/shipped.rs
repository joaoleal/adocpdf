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
        .find_map(|(shipped, bytes)| (*shipped == name).then(|| FontData::new(*bytes)))
}

/// The name of every theme that ships.
#[cfg(test)]
pub(crate) fn theme_names() -> impl Iterator<Item = &'static str> {
    THEMES.iter().map(|(name, _)| *name)
}
