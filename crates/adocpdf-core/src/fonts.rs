//! The fonts a theme brings with it.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use crate::style::FontStyle;
use crate::typography::FontFamily;

/// The content of a font file.
///
/// Shared rather than copied: the same file can be several styles of a family,
/// and a font is large.
#[derive(Clone, PartialEq, Eq)]
pub struct FontData(Arc<Cow<'static, [u8]>>);

impl FontData {
    /// Takes the content of a font file, from the program or read by it.
    #[must_use]
    pub fn new(bytes: impl Into<Cow<'static, [u8]>>) -> Self {
        Self(Arc::new(bytes.into()))
    }
}

impl AsRef<[u8]> for FontData {
    fn as_ref(&self) -> &[u8] {
        self.0.as_ref()
    }
}

impl fmt::Debug for FontData {
    /// Says how large the file is: its bytes would bury whatever the reader
    /// was looking for.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FontData({} bytes)", self.0.len())
    }
}

/// One face of a family: the file it is in, and what is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontFace {
    /// The file, as the theme names it.
    pub file: String,
    /// What is in it.
    pub data: FontData,
}

/// The families a theme can set text in.
///
/// A family is known by the name given here, whatever its files call
/// themselves.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FontCatalog {
    families: BTreeMap<FontFamily, BTreeMap<FontStyle, FontFace>>,
    fallbacks: Vec<FontFamily>,
    /// Where a theme names a family the catalog does not have: the theme stops
    /// only if text is set in it, as the reference does, and then says where.
    named: BTreeMap<FontFamily, String>,
}

impl FontCatalog {
    /// A catalog with nothing in it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Gives `family` a face for `style`, in place of one it may have.
    #[must_use]
    pub fn with_face(mut self, family: FontFamily, style: FontStyle, face: FontFace) -> Self {
        self.families.entry(family).or_default().insert(style, face);
        self
    }

    /// Names the families to look in, in order, for a character that the one
    /// in use lacks.
    #[must_use]
    pub fn with_fallbacks(mut self, fallbacks: Vec<FontFamily>) -> Self {
        self.fallbacks = fallbacks;
        self
    }

    /// Every face, with its family and style, in a stable order.
    pub fn faces(&self) -> impl Iterator<Item = (&FontFamily, FontStyle, &FontFace)> {
        self.families.iter().flat_map(|(family, faces)| {
            faces
                .iter()
                .map(move |(style, face)| (family, *style, face))
        })
    }

    /// Whether the catalog has `family`, in any style.
    #[must_use]
    pub fn has_family(&self, family: &FontFamily) -> bool {
        self.families.contains_key(family)
    }

    /// The face `family` has for `style`.
    #[must_use]
    pub fn face(&self, family: &FontFamily, style: FontStyle) -> Option<&FontFace> {
        self.families.get(family)?.get(&style)
    }

    /// The families to look in for a character that the one in use lacks.
    #[must_use]
    pub fn fallbacks(&self) -> &[FontFamily] {
        &self.fallbacks
    }

    /// Records `place` as where a theme names `family`, unless a place is
    /// already recorded for it.
    #[must_use]
    pub fn with_place_named(mut self, family: FontFamily, place: String) -> Self {
        self.named.entry(family).or_insert(place);
        self
    }

    /// Where a theme names `family`, as recorded.
    #[must_use]
    pub fn place_named(&self, family: &FontFamily) -> Option<&str> {
        self.named.get(family).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family(name: &str) -> FontFamily {
        FontFamily::new(name).unwrap()
    }

    fn face(file: &str) -> FontFace {
        FontFace {
            file: file.to_owned(),
            data: FontData::new(file.as_bytes().to_vec()),
        }
    }

    #[test]
    fn the_first_place_a_family_is_named_is_kept() {
        let catalog = FontCatalog::new()
            .with_place_named(
                family("Nope"),
                "base_font_family at a.yml line 3".to_owned(),
            )
            .with_place_named(
                family("Nope"),
                "code_font_family at a.yml line 9".to_owned(),
            );

        assert_eq!(
            catalog.place_named(&family("Nope")),
            Some("base_font_family at a.yml line 3")
        );
        assert_eq!(catalog.place_named(&family("Other")), None);
    }

    #[test]
    fn a_face_is_found_by_family_and_style() {
        let catalog = FontCatalog::new()
            .with_face(family("Brand"), FontStyle::Normal, face("a.ttf"))
            .with_face(family("Brand"), FontStyle::Bold, face("b.ttf"));

        let found = catalog.face(&family("Brand"), FontStyle::Bold);

        assert_eq!(found.map(|face| face.file.as_str()), Some("b.ttf"));
        assert!(catalog.has_family(&family("Brand")));
        assert_eq!(catalog.face(&family("Brand"), FontStyle::Italic), None);
        assert_eq!(catalog.face(&family("Other"), FontStyle::Normal), None);
        assert!(!catalog.has_family(&family("Other")));
    }

    #[test]
    fn faces_come_in_the_same_order_whatever_order_they_were_added_in() {
        let one = FontCatalog::new()
            .with_face(family("B"), FontStyle::Normal, face("b"))
            .with_face(family("A"), FontStyle::Bold, face("a"));
        let other = FontCatalog::new()
            .with_face(family("A"), FontStyle::Bold, face("a"))
            .with_face(family("B"), FontStyle::Normal, face("b"));

        let files = |catalog: &FontCatalog| -> Vec<String> {
            catalog
                .faces()
                .map(|(_, _, face)| face.file.clone())
                .collect()
        };

        assert_eq!(files(&one), ["a", "b"]);
        assert_eq!(one, other);
    }

    #[test]
    fn a_catalog_keeps_the_order_of_its_fallbacks() {
        let catalog = FontCatalog::new().with_fallbacks(vec![family("Z"), family("A")]);

        assert_eq!(catalog.fallbacks(), [family("Z"), family("A")]);
    }

    #[test]
    fn a_font_is_described_by_its_size() {
        assert_eq!(
            format!("{:?}", FontData::new(vec![0; 12])),
            "FontData(12 bytes)"
        );
    }
}
