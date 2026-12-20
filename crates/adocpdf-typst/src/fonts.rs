//! The fonts a render can set text in.
//!
//! They come from the theme, as bytes, and never from the host. A renderer that
//! searched the system for fonts would produce different output on different
//! machines, which the determinism requirement forbids; it would also have
//! nothing to find under WASM, where there is no font directory.
//!
//! One face is embedded here: the last resort, for characters that no font of
//! the theme has.
//!
//! # Why a missing face is refused rather than replaced
//!
//! Typst does not fake a missing face. `FontBook::select` resolves a request
//! through `find_best_variant`, which returns the closest face the book
//! actually holds — so asking for bold when only a regular face is there yields
//! the regular face, silently, and the text is simply not bold.

use std::collections::{BTreeMap, BTreeSet};

use adocpdf_core::fonts::FontCatalog;
use adocpdf_core::style::FontStyle;
use adocpdf_core::typography::FontFamily;
use adocpdf_domain::limits::raise;
use typst::foundations::{Bytes, Str, UnicodeNormalForm};
use typst::layout::Abs;
use typst::text::{
    Font, FontBook, FontInfo, FontInstance, FontStretch, FontStyle as Slant, FontVariant,
    FontVariations, FontWeight, is_default_ignorable,
};

/// The face compiled into the binary: DejaVu Sans 2.37, under the Bitstream
/// Vera licence — see `assets/fonts/LICENSE-DejaVu.txt`, which must be
/// distributed with any copy of this software.
pub(crate) const LAST_RESORT: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");

/// The name the last resort is asked for by.
pub const LAST_RESORT_FAMILY: &str = "DejaVu Sans";

/// How far the letters of a face reach, as shares of the size it is set at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reach {
    /// How far above the baseline.
    pub ascent: f64,
    /// How far below it.
    pub descent: f64,
    /// How much more room the face asks for between two lines.
    pub line_gap: f64,
}

impl Reach {
    /// How much room a line takes above its baseline: that of the letters, and
    /// what the face asks for between this line and the one above.
    #[must_use]
    pub fn above(&self) -> f64 {
        self.ascent + self.line_gap
    }
}

/// The fonts available to a render, and the index the engine looks them up by.
///
/// Each distinct file is parsed once, however many families and styles the
/// catalog gives it. The engine's book holds only the faces a document needs,
/// once it is known which: see [`Fonts::for_faces`].
#[derive(Debug, Clone)]
pub struct Fonts {
    /// Each distinct face, parsed once.
    parsed: Vec<Font>,
    /// What each family is set in, in each style, in the catalog's order and
    /// then the last resort: an index into `parsed`.
    names: Vec<(FontFamily, FontStyle, usize)>,
    /// The faces whose files are not fonts, with the file of each.
    unreadable: Vec<(FontFamily, FontStyle, String)>,
    /// The engine's book, and the font of each of its records.
    book: FontBook,
    loaded: Vec<Font>,
}

impl Fonts {
    /// Loads the fonts of `catalog`, each under the name the catalog has for
    /// it, whatever the file calls itself, and the last resort after them.
    /// The engine's book is empty until [`Fonts::for_faces`] fills it.
    ///
    /// A file that is not a font is set aside and remembered: the reference
    /// refuses one only when text is set in it, and so does the renderer.
    #[must_use]
    pub fn load(catalog: &FontCatalog) -> Self {
        let mut fonts = Self {
            parsed: Vec::new(),
            names: Vec::new(),
            unreadable: Vec::new(),
            book: FontBook::new(),
            loaded: Vec::new(),
        };
        // A file is known by where its bytes are: the theme reads each file
        // once, and the fonts that ship are in the binary.
        let mut known: BTreeMap<(usize, usize), Option<usize>> = BTreeMap::new();
        for (family, style, face) in catalog.faces() {
            let bytes: &[u8] = face.data.as_ref();
            let index = *known
                .entry((bytes.as_ptr().addr(), bytes.len()))
                .or_insert_with(|| {
                    let font = Font::new(Bytes::new(face.data.clone()), 0)?;
                    fonts.parsed.push(font);
                    Some(fonts.parsed.len() - 1)
                });
            match index {
                Some(index) => fonts.names.push((family.clone(), style, index)),
                None => fonts
                    .unreadable
                    .push((family.clone(), style, face.file.clone())),
            }
        }
        if let Some((font, family)) = last_resort()
            && !catalog.has_family(&family)
        {
            fonts.parsed.push(font);
            let index = fonts.parsed.len() - 1;
            fonts.names.push((family, FontStyle::Normal, index));
        }
        fonts
    }

    /// The fonts, with the engine's book holding every style of each family
    /// in `used`, of each of `fallbacks` and of the last resort, in the order
    /// of the catalog: the faces the engine can select, and the only ones it
    /// is told of.
    ///
    /// # Errors
    ///
    /// Returns why, where that is more than `most_faces` faces: the limit
    /// `font-faces`. Each record holds what its face covers, which for a face
    /// of many characters is about a hundred kilobytes, however many records
    /// share it. The themes are held to the same limit when they are loaded,
    /// so this is a backstop.
    pub fn for_faces(
        mut self,
        used: &BTreeSet<(FontFamily, FontStyle)>,
        fallbacks: &[FontFamily],
        most_faces: usize,
    ) -> Result<Self, String> {
        let needed: BTreeSet<&FontFamily> = used
            .iter()
            .map(|(family, _)| family)
            .chain(fallbacks)
            .collect();
        let mut book = FontBook::new();
        let mut loaded = Vec::new();
        // The last resort is not one the document asked for, so it is not
        // counted, wherever it falls in the order.
        let mut counted = 0_usize;
        for (family, style, index) in &self.names {
            let last = family.as_str() == LAST_RESORT_FAMILY;
            if !(last || needed.contains(family)) {
                continue;
            }
            if !last {
                if counted >= most_faces {
                    return Err(format!(
                        "the document sets text in, or falls back on, more than {most_faces} \
                         faces; {}",
                        raise("font-faces")
                    ));
                }
                counted += 1;
            }
            let Some(font) = self.parsed.get(*index) else {
                continue;
            };
            book.push(info(font, family, *style));
            loaded.push(font.clone());
        }
        self.book = book;
        self.loaded = loaded;
        Ok(self)
    }

    /// The file of the face for `family` in `style`, where it is not a font.
    #[must_use]
    pub fn unreadable(&self, family: &FontFamily, style: FontStyle) -> Option<&str> {
        self.unreadable
            .iter()
            .find(|(one, other, _)| one == family && *other == style)
            .map(|(.., file)| file.as_str())
    }

    /// Metadata about every font the engine is told of.
    #[must_use]
    pub fn book(&self) -> &FontBook {
        &self.book
    }

    /// The font at `index` of the book, if there is one.
    ///
    /// Returns `None` for an out-of-range index rather than panicking: the
    /// engine may ask with an index from a different font book during
    /// incremental compilation, and that is not an error.
    #[must_use]
    pub fn font(&self, index: usize) -> Option<Font> {
        self.loaded.get(index).cloned()
    }

    /// Whether there is a face for `family` in `style`.
    #[must_use]
    pub fn provides(&self, family: &FontFamily, style: FontStyle) -> bool {
        self.find(family, style).is_some()
    }

    /// Whether there is any face for `family`.
    #[must_use]
    pub fn provides_family(&self, family: &FontFamily) -> bool {
        self.names.iter().any(|(name, ..)| name == family)
    }

    /// How far the letters of `family` in `style` reach. One nothing provides
    /// reaches as far as the last face loaded does, which is what would be
    /// drawn.
    #[must_use]
    pub fn reach(&self, family: &FontFamily, style: FontStyle) -> Reach {
        let font = self.find(family, style).or_else(|| self.last());
        font.map_or(
            Reach {
                ascent: 1.0,
                descent: 0.0,
                line_gap: 0.0,
            },
            reach_of,
        )
    }

    /// How wide `letter` is in `family` and `style`, as a share of the size.
    /// One the face lacks has no width.
    #[must_use]
    pub fn width(&self, letter: char, family: &FontFamily, style: FontStyle) -> f64 {
        let font = self.find(family, style).or_else(|| self.last());
        font.and_then(|font| {
            let font = drawn(font);
            let face = font.ttf();
            let advance = face.glyph_hor_advance(face.glyph_index(letter)?)?;
            Some(thousandths(
                f64::from(advance) / f64::from(face.units_per_em()),
            ))
        })
        .unwrap_or_default()
    }

    /// How wide `cluster`, one grapheme cluster, is drawn in `family` and
    /// `style`, as a share of the size.
    ///
    /// The engine sets it in the first of `family`, `fallbacks` and the last
    /// resort to have every character of it, and where none has, draws a box,
    /// the .notdef of `family`'s face, for each of its characters. A word of
    /// such characters is as wide as those boxes, and is divided where they
    /// reach the margin.
    #[must_use]
    pub fn cluster_width(
        &self,
        cluster: &str,
        family: &FontFamily,
        fallbacks: &[FontFamily],
        style: FontStyle,
    ) -> f64 {
        let nearest = |family| {
            self.find(family, style)
                .or_else(|| self.nearest(family, style))
        };
        let first = nearest(family).or_else(|| self.last());
        let behind = fallbacks.iter().filter_map(nearest);
        first
            .into_iter()
            .chain(behind)
            .chain(self.last())
            .find_map(|font| {
                // The shaper composes a letter and a mark the font has only
                // as one, as `é` from `e` and U+0301.
                advances(font, cluster).or_else(|| {
                    let composed = Str::from(cluster).normalize(UnicodeNormalForm::Nfc);
                    advances(font, composed.as_str())
                })
            })
            .or_else(|| {
                let boxed = drawn(first?).x_advance(0)?.get();
                let count = u32::try_from(cluster.chars().count()).ok()?;
                Some(thousandths(boxed) * f64::from(count))
            })
            .unwrap_or_default()
    }

    /// The face of `family` nearest to `style`, as the engine chooses one
    /// where the family has none in it: the same slant first, then the same
    /// weight.
    fn nearest(&self, family: &FontFamily, style: FontStyle) -> Option<&Font> {
        let (.., index) = self
            .names
            .iter()
            .filter(|(name, ..)| name == family)
            .min_by_key(|(_, face, _)| {
                (
                    face.is_italic() != style.is_italic(),
                    face.is_bold() != style.is_bold(),
                )
            })?;
        self.parsed.get(*index)
    }

    fn find(&self, family: &FontFamily, style: FontStyle) -> Option<&Font> {
        let (.., index) = self
            .names
            .iter()
            .find(|(name, face, _)| name == family && *face == style)?;
        self.parsed.get(*index)
    }

    /// The face loaded last: the last resort, unless the catalog has a family
    /// of its name.
    fn last(&self) -> Option<&Font> {
        let (.., index) = self.names.last()?;
        self.parsed.get(*index)
    }

    /// How many fonts the engine is told of.
    #[must_use]
    pub fn len(&self) -> usize {
        self.loaded.len()
    }

    /// Whether it is told of none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.loaded.is_empty()
    }

    /// How many distinct files were parsed.
    #[must_use]
    pub fn parsed(&self) -> usize {
        self.parsed.len()
    }
}

/// What the engine's book says of `font`, as `family` in `style`.
fn info(font: &Font, family: &FontFamily, style: FontStyle) -> FontInfo {
    FontInfo {
        family: family.as_str().to_owned(),
        variant: FontVariant {
            style: if style.is_italic() {
                Slant::Italic
            } else {
                Slant::Normal
            },
            weight: if style.is_bold() {
                FontWeight::BOLD
            } else {
                FontWeight::REGULAR
            },
            stretch: FontStretch::NORMAL,
        },
        ..font.info().clone()
    }
}

/// The face behind every other, and its name.
fn last_resort() -> Option<(Font, FontFamily)> {
    let font = Font::new(Bytes::new(LAST_RESORT), 0)?;
    let family = FontFamily::new(LAST_RESORT_FAMILY).ok()?;
    Some((font, family))
}

/// How wide `cluster` is in `font`, as a share of the size, where `font` has
/// every character of it. A character the shaper hides, a joiner, a
/// variation selector or any other that Unicode says may be ignored, has no
/// width, whether the font has it or not.
fn advances(font: &Font, cluster: &str) -> Option<f64> {
    let font = drawn(font);
    let face = font.ttf();
    let units = f64::from(face.units_per_em());
    cluster
        .chars()
        .map(|letter| {
            if is_default_ignorable(letter) {
                return Some(0.0);
            }
            let glyph = face.glyph_index(letter)?;
            Some(thousandths(
                f64::from(face.glyph_hor_advance(glyph)?) / units,
            ))
        })
        .sum()
}

/// `font` as it is drawn. The size matters only to a font that changes its
/// letters with it, and none does that by how far they reach.
fn drawn(font: &Font) -> FontInstance {
    font.clone().instantiate(
        font.info().variant,
        Abs::pt(1.0),
        &FontVariations::default(),
    )
}

fn reach_of(font: &Font) -> Reach {
    let font = drawn(font);
    let metrics = font.metrics();
    let face = font.ttf();
    let units = f64::from(face.units_per_em());
    let line_gap = face
        .typographic_line_gap()
        .filter(|gap| *gap != 0)
        .unwrap_or_else(|| face.line_gap());
    Reach {
        ascent: thousandths(metrics.ascender.get()),
        descent: thousandths(-metrics.descender.get()),
        line_gap: thousandths(f64::from(line_gap) / units),
    }
}

/// A share of the size in whole thousandths, the unit Asciidoctor PDF measures
/// a font in. It drops what is left: with that kept, each line of body text
/// would be a fiftieth of a point taller, and a full page half a point.
fn thousandths(share: f64) -> f64 {
    // What a division leaves behind the last digit is not part of the share.
    const DUST: f64 = 1e-6;
    share.mul_add(1000.0, DUST).floor() / 1000.0
}

#[cfg(test)]
mod tests {
    use adocpdf_core::fonts::{FontData, FontFace};
    use adocpdf_domain::limits::RenderLimits;

    use super::*;

    fn family(name: &str) -> FontFamily {
        FontFamily::new(name).unwrap()
    }

    fn face(bytes: &'static [u8]) -> FontFace {
        FontFace {
            file: "some.ttf".to_owned(),
            data: FontData::new(bytes),
        }
    }

    /// The fonts of `catalog`, with every family of it in the book.
    fn booked(catalog: &FontCatalog) -> Fonts {
        let used = catalog
            .faces()
            .map(|(family, style, _)| (family.clone(), style))
            .collect();
        Fonts::load(catalog)
            .for_faces(&used, &[], RenderLimits::default().faces)
            .unwrap()
    }

    #[test]
    fn the_last_resort_is_there_without_a_catalog() {
        let fonts = booked(&FontCatalog::new());

        assert_eq!(fonts.len(), 1);
        assert!(fonts.provides(&family(LAST_RESORT_FAMILY), FontStyle::Normal));
        assert!(!fonts.is_empty() && fonts.font(1).is_none());
    }

    #[test]
    fn a_font_is_known_by_the_name_the_catalog_gives_it() {
        let catalog =
            FontCatalog::new().with_face(family("Brand"), FontStyle::BoldItalic, face(LAST_RESORT));
        let fonts = booked(&catalog);

        assert!(fonts.provides(&family("Brand"), FontStyle::BoldItalic));
        assert!(!fonts.provides(&family("Brand"), FontStyle::Bold));
        let variant = FontVariant {
            style: Slant::Italic,
            weight: FontWeight::BOLD,
            stretch: FontStretch::NORMAL,
        };
        assert_eq!(fonts.book().select("brand", variant), Some(0));
    }

    #[test]
    fn a_catalog_can_have_a_family_by_the_name_of_the_last_resort() {
        let catalog = FontCatalog::new().with_face(
            family(LAST_RESORT_FAMILY),
            FontStyle::Normal,
            face(LAST_RESORT),
        );

        assert_eq!(booked(&catalog).len(), 1);
    }

    #[test]
    fn a_file_that_is_no_font_is_set_aside_and_named() {
        let catalog = FontCatalog::new()
            .with_face(
                family("Brand"),
                FontStyle::Normal,
                face(b"not a font at all"),
            )
            .with_face(family("Brand"), FontStyle::Bold, face(LAST_RESORT));

        let fonts = Fonts::load(&catalog);

        assert_eq!(
            fonts.unreadable(&family("Brand"), FontStyle::Normal),
            Some("some.ttf")
        );
        assert_eq!(fonts.unreadable(&family("Brand"), FontStyle::Bold), None);
        assert!(!fonts.provides(&family("Brand"), FontStyle::Normal));
        assert!(fonts.provides(&family("Brand"), FontStyle::Bold));
    }

    /// A catalog of `families` families, each in four styles of one file.
    fn of_one_file(families: usize) -> FontCatalog {
        let mut catalog = FontCatalog::new();
        for number in 0..families {
            for style in FontStyle::ALL {
                catalog =
                    catalog.with_face(family(&format!("F{number}")), style, face(LAST_RESORT));
            }
        }
        catalog
    }

    #[test]
    fn one_file_named_by_many_families_is_parsed_once() {
        let fonts = Fonts::load(&of_one_file(1_000));

        assert_eq!(fonts.parsed(), 1 + 1, "the file, and the last resort");
        assert!(fonts.provides(&family("F999"), FontStyle::Bold));
    }

    #[test]
    fn the_book_holds_the_families_used_and_fallen_back_on() {
        let used = BTreeSet::from([(family("F7"), FontStyle::Bold)]);

        let fonts = Fonts::load(&of_one_file(1_000))
            .for_faces(&used, &[family("F9")], RenderLimits::default().faces)
            .unwrap();

        assert_eq!(
            fonts.len(),
            4 + 4 + 1,
            "two families in four styles, and the last resort"
        );
        assert_eq!(fonts.book().families().count(), 3);
    }

    #[test]
    fn a_document_that_needs_more_than_256_faces_is_refused() {
        let used = (0..65)
            .map(|number| (family(&format!("F{number}")), FontStyle::Normal))
            .collect();

        let refused = Fonts::load(&of_one_file(65))
            .for_faces(&used, &[], RenderLimits::default().faces)
            .unwrap_err();

        assert!(refused.contains("more than 256 faces"), "{refused}");
        assert!(refused.ends_with("raise the limit font-faces"), "{refused}");
        let fewer = (0..64)
            .map(|number| (family(&format!("F{number}")), FontStyle::Normal))
            .collect();
        assert_eq!(
            Fonts::load(&of_one_file(64))
                .for_faces(&fewer, &[], RenderLimits::default().faces)
                .map(|fonts| fonts.len()),
            Ok(257),
            "64 families in four styles, and the last resort"
        );
    }

    #[test]
    fn the_faces_a_document_may_need_are_the_limit_it_is_given() {
        // Three families in four styles each: twelve faces.
        let used = (0..3)
            .map(|number| (family(&format!("F{number}")), FontStyle::Normal))
            .collect();

        let refused = Fonts::load(&of_one_file(3))
            .for_faces(&used, &[], 11)
            .unwrap_err();
        let allowed = Fonts::load(&of_one_file(3)).for_faces(&used, &[], 12);

        assert!(refused.contains("more than 11 faces"), "{refused}");
        assert_eq!(
            allowed.map(|fonts| fonts.len()),
            Ok(13),
            "the twelve, and the last resort"
        );
    }

    #[test]
    fn a_face_reaches_above_and_below_its_baseline() {
        let fonts = Fonts::load(&FontCatalog::new());
        let reach = fonts.reach(&family(LAST_RESORT_FAMILY), FontStyle::Normal);

        assert!(reach.ascent > 0.7 && reach.ascent < 1.1, "{reach:?}");
        assert!(reach.descent > 0.2 && reach.descent < 0.3, "{reach:?}");
        assert_eq!(reach, fonts.reach(&family("Nope"), FontStyle::Bold));
    }
}
