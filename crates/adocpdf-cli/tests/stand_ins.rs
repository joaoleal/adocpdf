//! The stand-ins for the twelve fonts every PDF reader has.
//!
//! Asciidoctor PDF sets Helvetica, Times and Courier with Adobe's metrics and
//! embeds nothing; adocpdf embeds a cut of Liberation in their place. A line
//! breaks where the reference breaks it only if each character is exactly as
//! wide as Adobe says, so the widths are held to the table
//! `scripts/fonts/cut-stand-ins.py` wrote from Adobe's AFM files.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use typst::foundations::Bytes;
use typst::layout::Abs;
use typst::text::{Font, FontInstance, FontVariant, FontVariations};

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
                (ours - adobe).abs() <= 0.5,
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
