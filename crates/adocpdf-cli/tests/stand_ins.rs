//! The stand-ins for the twelve fonts every PDF reader has.
//!
//! Asciidoctor PDF sets Helvetica, Times and Courier with Adobe's metrics and
//! embeds nothing; adocpdf embeds whole Liberation fonts with Adobe's numbers
//! in their place. A line breaks where the reference breaks it only if each
//! character is exactly as wide as Adobe says, so the widths are held to the
//! table `scripts/fonts/cut-stand-ins.py` wrote from Adobe's AFM files: in
//! the font, and as the shaper places each character, since the stand-ins
//! keep the features that compose accents.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use adocpdf_core::fonts::{FontData, FontFace};
use adocpdf_core::presentation::Alignment;
use adocpdf_core::style::FontStyle;
use adocpdf_core::theme::{Theme, ThemeSet};
use adocpdf_core::typography::FontFamily;

use typst::foundations::Bytes;
use typst::layout::Abs;
use typst::text::{Font, FontInstance, FontVariant, FontVariations};

/// What arithmetic in floating point leaves of an exact width, in
/// thousandths of an em.
const EXACT: f64 = 1e-6;

/// The theme crate, where the fonts and the table live.
fn theme_crate() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../adocpdf-theme")
}

/// Adobe's width of each character, in thousandths of an em, by font file.
/// A line of the table is a file, a code point in decimal, and a width.
fn adobe_widths() -> BTreeMap<String, Vec<(char, f64)>> {
    let table = std::fs::read_to_string(theme_crate().join("reference/stand-in-widths.txt"))
        .expect("the widths table is readable");
    let mut widths: BTreeMap<String, Vec<(char, f64)>> = BTreeMap::new();
    for line in table.lines() {
        let fields: Vec<&str> = line.split(' ').collect();
        let [file, code, width] = fields[..] else {
            panic!("a line of the widths table has three fields: {line:?}");
        };
        let letter = char::from_u32(code.parse().expect("a code point")).expect("a character");
        widths
            .entry(file.to_owned())
            .or_default()
            .push((letter, width.parse().expect("a width")));
    }
    widths
}

fn instance(file: &str) -> FontInstance {
    let bytes = std::fs::read(theme_crate().join("assets/fonts").join(file))
        .expect("the stand-in is readable");
    Font::new(Bytes::new(bytes), 0)
        .expect("the stand-in is a font")
        .instantiate(
            FontVariant::default(),
            Abs::pt(10.0),
            &FontVariations::default(),
        )
}

/// Every character of Windows-1252 that is not a control.
fn windows_1252() -> Vec<char> {
    let high = "€‚ƒ„…†‡ˆ‰Š‹ŒŽ‘’“”•–—˜™š›œžŸ";
    (' '..='~')
        .chain(high.chars())
        .chain('\u{a0}'..='ÿ')
        .collect()
}

#[test]
fn the_table_covers_every_stand_in_and_every_character_adobe_measures() {
    let widths = adobe_widths();
    assert_eq!(widths.len(), 12, "{:?}", widths.keys());
    for (file, letters) in &widths {
        // Adobe gives no width to the no-break space or the soft hyphen.
        assert_eq!(letters.len(), windows_1252().len() - 2, "{file}");
    }
}

#[test]
fn each_stand_in_sets_every_character_of_windows_1252() {
    for file in adobe_widths().keys() {
        let font = instance(file);
        let missing: Vec<char> = windows_1252()
            .into_iter()
            .filter(|&letter| font.ttf().glyph_index(letter).is_none())
            .collect();
        assert!(missing.is_empty(), "{file} lacks {missing:?}");
    }
}

#[test]
fn each_character_is_exactly_as_wide_as_adobe_says() {
    for (file, letters) in adobe_widths() {
        let font = instance(&file);
        for (letter, adobe) in letters {
            let glyph = font
                .ttf()
                .glyph_index(letter)
                .expect("the character is set")
                .0;
            let ours = font.x_advance(glyph).expect("the glyph has a width").get() * 1000.0;
            assert!(
                (ours - adobe).abs() <= EXACT,
                "{file}: {letter:?} is {ours} wide, and Adobe says {adobe}"
            );
        }
    }
}

#[test]
fn no_stand_in_bears_a_name_its_licence_reserves() {
    for file in adobe_widths().keys() {
        let font = instance(file);
        for name in font.ttf().names() {
            let Some(text) = name.to_string() else {
                continue;
            };
            for reserved in ["Liberation", "Arimo", "Tinos", "Cousine"] {
                assert!(
                    !text.contains(reserved),
                    "{file}: name {} is {text:?}",
                    name.name_id
                );
            }
        }
    }
}

/// The default theme with its body text in `family`, ragged on the right so
/// that no space is stretched.
fn body_in(family: &str) -> ThemeSet {
    let themes = layout::built_in_themes();
    let default = themes.default_theme();
    let mut typography = default.typography().clone();
    typography.text.family = FontFamily::new(family).expect("a family name");
    typography.alignment = Alignment::Left;
    let theme = Theme::new(*default.geometry(), typography).with_look(default.look().clone());
    // The catalog of a render holds the stand-ins its themes name; this one
    // is given all three, as files.
    let mut fonts = themes.fonts().clone();
    for (name, file) in [
        ("Helvetica", "adocpdf-sans"),
        ("Times-Roman", "adocpdf-serif"),
        ("Courier", "adocpdf-mono"),
    ] {
        for (style, word) in [
            (FontStyle::Normal, "regular"),
            (FontStyle::Bold, "bold"),
            (FontStyle::Italic, "italic"),
            (FontStyle::BoldItalic, "bold_italic"),
        ] {
            let file = format!("{file}-{word}.ttf");
            let bytes = std::fs::read(theme_crate().join("assets/fonts").join(&file))
                .expect("the stand-in is readable");
            fonts = fonts.with_face(
                FontFamily::new(name).expect("a family name"),
                style,
                FontFace {
                    file,
                    data: FontData::new(bytes),
                },
            );
        }
    }
    ThemeSet::new(theme).with_fonts(fonts)
}

#[test]
fn each_character_is_as_wide_as_adobe_says_once_shaped() {
    let widths = adobe_widths();
    // Every character on its own between spaces, which Adobe kerns with
    // nothing, so that what is measured is the character's own advance.
    for (family, file) in [
        ("Helvetica", "adocpdf-sans"),
        ("Times-Roman", "adocpdf-serif"),
        ("Courier", "adocpdf-mono"),
    ] {
        let letters = &widths[&format!("{file}-regular.ttf")];
        let words: Vec<String> = letters
            .iter()
            .map(|(letter, _)| letter.to_string())
            .collect();
        let text = words.join(" ");
        let source = ["", "**", "__", "**__"]
            .iter()
            .map(|mark| {
                let close: String = mark.chars().rev().collect();
                format!("{mark}+++{text}+++{close}")
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let pages = layout::render_with(&source, &body_in(family));
        let mut seen: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        for run in pages.iter().flat_map(|page| &page.runs) {
            let style = match (run.weight >= 600, run.face.contains("Italic")) {
                (false, false) => "regular",
                (true, false) => "bold",
                (false, true) => "italic",
                (true, true) => "bold_italic",
            };
            for (glyph, advance) in &run.advances {
                if glyph.trim().is_empty() {
                    continue;
                }
                seen.entry(format!("{file}-{style}.ttf/{glyph}"))
                    .or_default()
                    .push(*advance);
            }
        }
        for style in ["regular", "bold", "italic", "bold_italic"] {
            let face = format!("{file}-{style}.ttf");
            // The space separates the characters, and is stretched or not as
            // the line asks: its width is the font's, checked above.
            for (letter, adobe) in widths[&face].iter().filter(|(letter, _)| *letter != ' ') {
                let advances = seen
                    .get(&format!("{face}/{letter}"))
                    .unwrap_or_else(|| panic!("{face}: {letter:?} was not set on its own"));
                for advance in advances {
                    // The body is set at 10.5 points.
                    let ours = advance / 10.5 * 1000.0;
                    assert!(
                        (ours - adobe).abs() <= EXACT,
                        "{face}: {letter:?} is shaped {ours} wide, and Adobe says {adobe}"
                    );
                }
            }
        }
    }
}

/// How far each glyph of `word`, set alone in `family`'s regular face,
/// advances, in thousandths of an em.
fn shaped(word: &str, family: &str) -> Vec<(String, f64)> {
    let pages = layout::render_with(&format!("+++{word}+++"), &body_in(family));
    pages
        .iter()
        .flat_map(|page| &page.runs)
        .flat_map(|run| run.advances.clone())
        .map(|(glyph, advance)| (glyph, advance / 10.5 * 1000.0))
        .collect()
}

#[test]
fn only_adobes_pairs_are_kerned() {
    let widths = &adobe_widths()["adocpdf-sans-regular.ttf"];
    let width = |letter: char| {
        widths
            .iter()
            .find_map(|(other, width)| (*other == letter).then_some(*width))
            .expect("Adobe measures the letter")
    };
    // Liberation kerns `T` before `c`; Adobe does not.
    let unkerned = shaped("Tc", "Helvetica");
    assert_eq!(unkerned[0].0, "T", "{unkerned:?}");
    assert!((unkerned[0].1 - width('T')).abs() <= EXACT, "{unkerned:?}");
    // Adobe kerns `L` before `T` by 110 thousandths, and Liberation by
    // another amount.
    let kerned = shaped("LT", "Helvetica");
    assert_eq!(kerned[0].0, "L", "{kerned:?}");
    assert!(
        (kerned[0].1 - (width('L') - 110.0)).abs() <= EXACT,
        "{kerned:?}"
    );
}
