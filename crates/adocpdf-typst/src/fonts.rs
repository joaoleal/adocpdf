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

use adocpdf_core::fonts::FontCatalog;
use adocpdf_core::style::FontStyle;
use adocpdf_core::typography::FontFamily;
use typst::foundations::Bytes;
use typst::layout::Abs;
use typst::text::{
    Font, FontBook, FontInfo, FontInstance, FontStretch, FontStyle as Slant, FontVariant,
    FontVariations, FontWeight,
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
#[derive(Debug, Clone)]
pub struct Fonts {
    book: FontBook,
    loaded: Vec<Font>,
    /// What each font is asked for by, in the same order.
    names: Vec<(FontFamily, FontStyle)>,
    /// The faces whose files are not fonts, with the file of each.
    unreadable: Vec<(FontFamily, FontStyle, String)>,
}

impl Fonts {
    /// Loads the fonts of `catalog`, each under the name the catalog has for
    /// it, whatever the file calls itself, and the last resort after them.
    ///
    /// A file that is not a font is set aside and remembered: the reference
    /// refuses one only when text is set in it, and so does the renderer.
    #[must_use]
    pub fn load(catalog: &FontCatalog) -> Self {
        let mut fonts = Self {
            book: FontBook::new(),
            loaded: Vec::new(),
            names: Vec::new(),
            unreadable: Vec::new(),
        };
        for (family, style, face) in catalog.faces() {
            let bytes = Bytes::new(face.data.clone());
            match Font::new(bytes, 0) {
                Some(font) => fonts.add(font, family.clone(), style),
                None => fonts
                    .unreadable
                    .push((family.clone(), style, face.file.clone())),
            }
        }
        if let Some((font, family)) = last_resort()
            && !catalog.has_family(&family)
        {
            fonts.add(font, family, FontStyle::Normal);
        }
        fonts
    }

    /// The file of the face for `family` in `style`, where it is not a font.
    #[must_use]
    pub fn unreadable(&self, family: &FontFamily, style: FontStyle) -> Option<&str> {
        self.unreadable
            .iter()
            .find(|(one, other, _)| one == family && *other == style)
            .map(|(.., file)| file.as_str())
    }

    fn add(&mut self, font: Font, family: FontFamily, style: FontStyle) {
        self.book.push(FontInfo {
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
        });
        self.loaded.push(font);
        self.names.push((family, style));
    }

    /// Metadata about every available font.
    #[must_use]
    pub fn book(&self) -> &FontBook {
        &self.book
    }

    /// The font at `index`, if there is one.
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
        self.names.iter().any(|(name, _)| name == family)
    }

    /// How far the letters of `family` in `style` reach. One nothing provides
    /// reaches as far as the last resort does, which is what would be drawn.
    #[must_use]
    pub fn reach(&self, family: &FontFamily, style: FontStyle) -> Reach {
        let font = self.find(family, style).or_else(|| self.loaded.last());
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
        let font = self.find(family, style).or_else(|| self.loaded.last());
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

    fn find(&self, family: &FontFamily, style: FontStyle) -> Option<&Font> {
        let index = self
            .names
            .iter()
            .position(|(name, face)| name == family && *face == style)?;
        self.loaded.get(index)
    }

    /// How many fonts there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.loaded.len()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.loaded.is_empty()
    }
}

/// The face behind every other, and its name.
fn last_resort() -> Option<(Font, FontFamily)> {
    let font = Font::new(Bytes::new(LAST_RESORT), 0)?;
    let family = FontFamily::new(LAST_RESORT_FAMILY).ok()?;
    Some((font, family))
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

    #[test]
    fn the_last_resort_is_there_without_a_catalog() {
        let fonts = Fonts::load(&FontCatalog::new());

        assert_eq!(fonts.len(), 1);
        assert!(fonts.provides(&family(LAST_RESORT_FAMILY), FontStyle::Normal));
        assert!(!fonts.is_empty() && fonts.font(1).is_none());
    }

    #[test]
    fn a_font_is_known_by_the_name_the_catalog_gives_it() {
        let catalog =
            FontCatalog::new().with_face(family("Brand"), FontStyle::BoldItalic, face(LAST_RESORT));
        let fonts = Fonts::load(&catalog);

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

        assert_eq!(Fonts::load(&catalog).len(), 1);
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

    #[test]
    fn a_face_reaches_above_and_below_its_baseline() {
        let fonts = Fonts::load(&FontCatalog::new());
        let reach = fonts.reach(&family(LAST_RESORT_FAMILY), FontStyle::Normal);

        assert!(reach.ascent > 0.7 && reach.ascent < 1.1, "{reach:?}");
        assert!(reach.descent > 0.2 && reach.descent < 0.3, "{reach:?}");
        assert_eq!(reach, fonts.reach(&family("Nope"), FontStyle::Bold));
    }
}
