//! The fonts that ship with adocpdf and with Asciidoctor PDF alike, measured
//! as Prawn measures them.
//!
//! Prawn takes each glyph's advance cut down to a whole thousandth of an em,
//! and a line breaks where the reference breaks it only if each advance here
//! is that same number. `scripts/fonts/rescale-like-prawn.py` draws the
//! fonts on a grid that holds thousandths exactly, and
//! `scripts/fonts/prawn-metrics.sh` wrote what Prawn's own code makes of the
//! originals to `crates/adocpdf-theme/reference/prawn-metrics/`, which the
//! fonts are held to here.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use typst::foundations::Bytes;
use typst::layout::Abs;
use typst::text::{Font, FontInstance, FontVariant, FontVariations};

/// The theme crate, where the fonts and Prawn's metrics live.
fn theme_crate() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../adocpdf-theme")
}

/// What Prawn makes of one font, as `prawn-metrics.rb` wrote it.
#[derive(Default)]
struct Prawns {
    /// The original font's units per em.
    units: f64,
    /// Ascender, descender and line gap, in thousandths.
    reach: [i32; 3],
    /// Each code point's width, in thousandths.
    widths: Vec<(char, i32)>,
    /// Each pair Prawn kerns, in the original font's units.
    pairs: Vec<(char, char, i32)>,
}

fn character(code: &str) -> char {
    char::from_u32(code.parse().expect("a code point")).expect("a character")
}

/// The pairs of a `kern` line: `kern LEFT RIGHT:K RIGHT:K …`, after any
/// fields `skip` names.
fn pairs_of(fields: &[&str]) -> Vec<(char, char, i32)> {
    let left = character(fields[0]);
    fields[1..]
        .iter()
        .map(|pair| {
            let (right, amount) = pair.split_once(':').expect("RIGHT:K");
            (left, character(right), amount.parse().expect("an amount"))
        })
        .collect()
}

fn prawns() -> BTreeMap<String, Prawns> {
    let dir = theme_crate().join("reference/prawn-metrics");
    let mut all = BTreeMap::new();
    for entry in std::fs::read_dir(&dir).expect("Prawn's metrics are readable") {
        let path = entry.expect("an entry").path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let Some(stem) = name.strip_suffix(".txt") else {
            continue;
        };
        if stem.ends_with(".unread") {
            continue;
        }
        let mut prawns = Prawns::default();
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            let fields: Vec<&str> = line.split(' ').collect();
            match fields[0] {
                "units_per_em" => prawns.units = fields[1].parse().unwrap(),
                "ascender" => prawns.reach[0] = fields[1].parse().unwrap(),
                "descender" => prawns.reach[1] = fields[1].parse().unwrap(),
                "line_gap" => prawns.reach[2] = fields[1].parse().unwrap(),
                "width" => prawns
                    .widths
                    .push((character(fields[1]), fields[2].parse().unwrap())),
                "kern" => prawns.pairs.extend(pairs_of(&fields[1..])),
                other => panic!("{name}: unknown line {other:?}"),
            }
        }
        all.insert(stem.to_owned(), prawns);
    }
    all
}

/// The pairs of each subtable after the first, which Prawn does not read,
/// in the original font's units, by subtable.
fn unread(stem: &str) -> Vec<(usize, char, char, i32)> {
    let path = theme_crate().join(format!("reference/prawn-metrics/{stem}.unread.txt"));
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .flat_map(|line| {
            let fields: Vec<&str> = line.split(' ').collect();
            assert_eq!(fields[0], "kern", "{line}");
            let table: usize = fields[1].parse().unwrap();
            pairs_of(&fields[2..])
                .into_iter()
                .map(move |(left, right, amount)| (table, left, right, amount))
        })
        .collect()
}

fn font(stem: &str) -> FontInstance {
    let bytes = std::fs::read(theme_crate().join(format!("assets/fonts/{stem}.ttf")))
        .expect("the shipped font is readable");
    Font::new(Bytes::new(bytes), 0)
        .expect("the shipped font is a font")
        .instantiate(
            FontVariant::default(),
            Abs::pt(10.0),
            &FontVariations::default(),
        )
}

/// How far `amount` units of a font of `units` per em is, in thousandths.
fn thousandths(amount: i32, units: f64) -> f64 {
    f64::from(amount) * 1000.0 / units
}

/// How finely a kerning pair can be held: half a unit of the grid the font
/// is drawn on, in thousandths.
fn grain(units: f64) -> f64 {
    500.0 / units
}

#[test]
fn prawns_metrics_cover_every_shipped_face_asciidoctor_pdf_ships() {
    let names: Vec<String> = prawns().into_keys().collect();
    assert_eq!(names.len(), 14, "{names:?}");
    for name in &names {
        font(name);
    }
}

#[test]
fn every_advance_of_a_shipped_face_is_prawns() {
    for (stem, prawns) in prawns() {
        let font = font(&stem);
        let face = font.ttf();
        let units = f64::from(face.units_per_em());
        let wrong: Vec<String> = prawns
            .widths
            .iter()
            .filter_map(|&(letter, width)| {
                let glyph = face.glyph_index(letter)?;
                let advance = face.glyph_hor_advance(glyph).expect("an advance");
                // Exactly: the advance is `width` thousandths of the em.
                (i64::from(advance) * 1000 != i64::from(width) * i64::from(face.units_per_em()))
                    .then(|| {
                        let ours = thousandths(i32::from(advance), units);
                        format!("{letter:?} {ours} for {width}")
                    })
            })
            .collect();
        assert!(
            wrong.is_empty(),
            "{stem}: {} of {} advances are not Prawn's: {:?}",
            wrong.len(),
            prawns.widths.len(),
            &wrong[..wrong.len().min(8)]
        );
        let missing = prawns
            .widths
            .iter()
            .filter(|(letter, _)| face.glyph_index(*letter).is_none())
            .count();
        assert_eq!(missing, 0, "{stem}: characters Prawn measures are gone");
    }
}

#[test]
fn each_shipped_face_reaches_as_far_as_prawn_says() {
    for (stem, prawns) in prawns() {
        let font = font(&stem);
        let face = font.ttf();
        let units = i64::from(face.units_per_em());
        let [ascender, descender, gap] = prawns.reach;
        // Exactly: `value` units are `prawn` thousandths of the em.
        let holds = |value: i16, prawn: i32, what: &str| {
            assert_eq!(
                i64::from(value) * 1000,
                i64::from(prawn) * units,
                "{stem}: {what} is {value} of {units} units, and Prawn says {prawn}"
            );
        };
        holds(face.ascender(), ascender, "ascender");
        holds(face.descender(), descender, "descender");
        let typographic = face
            .typographic_line_gap()
            .filter(|gap| *gap != 0)
            .unwrap_or_else(|| face.line_gap());
        holds(typographic, gap, "line gap");
        if let Some(typo) = face.typographic_ascender() {
            holds(typo, ascender, "typographic ascender");
        }
        if let Some(typo) = face.typographic_descender() {
            holds(typo, descender, "typographic descender");
        }
    }
}

/// The kerning of the pair in the font's `table`-th `kern` subtable,
/// counting from 1, in thousandths.
fn kerning(font: &FontInstance, table: usize, left: char, right: char) -> Option<f64> {
    let face = font.ttf();
    let units = f64::from(face.units_per_em());
    let subtable = face.tables().kern?.subtables.into_iter().nth(table - 1)?;
    let amount = subtable.glyphs_kerning(face.glyph_index(left)?, face.glyph_index(right)?)?;
    Some(thousandths(i32::from(amount), units))
}

#[test]
fn every_pair_the_reference_kerns_is_kerned_as_prawn_kerns_it() {
    for (stem, prawns) in prawns() {
        let font = font(&stem);
        let units = f64::from(font.ttf().units_per_em());
        let wrong: Vec<String> = prawns
            .pairs
            .iter()
            .filter_map(|&(left, right, amount)| {
                let theirs = thousandths(amount, prawns.units);
                let ours = kerning(&font, 1, left, right).unwrap_or(0.0);
                ((ours - theirs).abs() > grain(units))
                    .then(|| format!("{left:?}{right:?} {ours} for {theirs}"))
            })
            .collect();
        assert!(
            wrong.is_empty(),
            "{stem}: {} of {} pairs are not kerned as Prawn kerns them: {:?}",
            wrong.len(),
            prawns.pairs.len(),
            &wrong[..wrong.len().min(8)]
        );
    }
}

#[test]
fn every_pair_the_reference_does_not_read_is_kerned_by_the_fonts_amount() {
    let mut counted = 0;
    for (stem, prawns) in prawns() {
        let font = font(&stem);
        let units = f64::from(font.ttf().units_per_em());
        for (table, left, right, amount) in unread(&stem) {
            let theirs = thousandths(amount, prawns.units);
            let ours = kerning(&font, table, left, right)
                .unwrap_or_else(|| panic!("{stem}: {left:?}{right:?} is not kerned"));
            assert!(
                (ours - theirs).abs() <= grain(units),
                "{stem}: {left:?}{right:?} is kerned {ours}, and the font says {theirs}"
            );
            counted += 1;
        }
    }
    // Noto Serif's and Noto Sans's second subtables, in every style.
    assert!(counted > 40_000, "{counted}");
}

/// Prawn's width of `letter` in Noto Serif Regular, in thousandths.
fn noto_serif_width(letter: char) -> f64 {
    prawns()["notoserif-regular-subset"]
        .widths
        .iter()
        .find_map(|&(other, width)| (other == letter).then_some(f64::from(width)))
        .expect("Prawn measures the letter")
}

/// How far `pair` advances as a whole when set in a paragraph under the
/// default theme, at its body size of 10.5 points, in thousandths. The
/// shaper splits a pair's kerning between its two glyphs, so the two are
/// measured together.
fn shaped(pair: &str) -> f64 {
    let advances: Vec<(String, f64)> = layout::render(&format!("+++{pair}+++\n"))
        .iter()
        .flat_map(|page| &page.runs)
        .flat_map(|run| run.advances.clone())
        .collect();
    let glyphs: String = advances.iter().map(|(glyph, _)| glyph.as_str()).collect();
    assert_eq!(glyphs, pair, "{advances:?}");
    advances
        .iter()
        .map(|(_, advance)| advance / 10.5 * 1000.0)
        .sum()
}

/// Half a unit of the grid Noto is drawn on, in thousandths: as near as a
/// kerning pair of 2,048 units per em can be held.
const NOTO_GRAIN: f64 = 500.0 / 16_000.0;

/// Whether `pair` is set exactly as wide as Prawn's widths of its two
/// characters and `kern` units of 2,048 say, to [`NOTO_GRAIN`].
fn kerned_by(pair: &str, kern: i32) {
    let letters: Vec<char> = pair.chars().collect();
    let expected =
        noto_serif_width(letters[0]) + noto_serif_width(letters[1]) + thousandths(kern, 2048.0);
    let ours = shaped(pair);
    assert!(
        (ours - expected).abs() <= NOTO_GRAIN,
        "{pair:?} is {ours} wide, for {expected}"
    );
}

#[test]
fn a_curly_apostrophe_before_s_is_kerned_by_the_fonts_amount() {
    // The reference reads only the first of Noto's two `kern` subtables,
    // and this pair is in the second; see "A pair the reference does not
    // kern" in docs/asciidoctor-pdf-differences.md.
    kerned_by("\u{2019}s", -102);
}

#[test]
fn a_vietnamese_pair_of_the_second_subtable_is_kerned() {
    kerned_by("\u{1ea0}T", -123);
}

#[test]
fn a_pair_the_reference_kerns_is_kerned_by_prawns_amount_once_shaped() {
    // `A` before `V` is in the first subtable, which the reference reads.
    let amount = prawns()["notoserif-regular-subset"]
        .pairs
        .iter()
        .find_map(|&(left, right, amount)| (left == 'A' && right == 'V').then_some(amount))
        .expect("Noto Serif kerns A before V");
    kerned_by("AV", amount);
}

#[test]
fn a_line_the_reference_fills_to_within_half_a_point_is_one_line() {
    // Asciidoctor PDF sets this in 498.79 of the 498.80 points there are.
    let source = format!(
        "{}pages 1990\u{2013}2000 and before\u{2013}after end\n",
        "x ".repeat(35)
    );
    let lines = layout::render(&source)[0].line_texts();
    assert_eq!(lines.len(), 1, "{lines:?}");
}
