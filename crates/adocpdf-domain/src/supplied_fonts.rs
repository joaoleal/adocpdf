//! Fonts a host hands in with a request, for a build that leaves them out.
//!
//! A build for the browser does not carry the stand-ins for Helvetica, Times
//! and Courier, which are large. The page that hosts it fetches them only when
//! a theme names one of the three, and hands them in here. Nothing else may be
//! handed in: a name outside the twelve the project publishes cannot be
//! represented.

use std::collections::BTreeMap;
use std::fmt;

/// The file names of the stand-in faces, as the project publishes them.
pub const STAND_IN_FACES: [&str; 12] = [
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

/// A name that is not one of [`STAND_IN_FACES`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownFace {
    /// The name given.
    pub name: String,
}

impl fmt::Display for UnknownFace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not a stand-in face; the faces are {}",
            self.name,
            STAND_IN_FACES.join(", ")
        )
    }
}

impl std::error::Error for UnknownFace {}

/// The stand-in faces handed in, by name.
///
/// They are kept in order of their names, never of arrival, so that the same
/// files give the same output whatever order they came in.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SuppliedFonts {
    faces: BTreeMap<&'static str, Vec<u8>>,
}

impl SuppliedFonts {
    /// None at all.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// These fonts and the face called `name`, in place of one of that name.
    ///
    /// # Errors
    ///
    /// Returns [`UnknownFace`] where `name` is not one of
    /// [`STAND_IN_FACES`].
    pub fn with(mut self, name: &str, bytes: Vec<u8>) -> Result<Self, UnknownFace> {
        let known = STAND_IN_FACES
            .iter()
            .find(|face| **face == name)
            .ok_or_else(|| UnknownFace {
                name: name.to_owned(),
            })?;
        self.faces.insert(known, bytes);
        Ok(self)
    }

    /// The bytes of the face called `name`, where it was handed in.
    #[must_use]
    pub fn face(&self, name: &str) -> Option<&[u8]> {
        self.faces.get(name).map(Vec::as_slice)
    }

    /// Whether nothing was handed in.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stand_in_face_is_accepted_by_its_name() {
        let fonts = SuppliedFonts::new()
            .with("adocpdf-sans-regular.ttf", vec![1, 2])
            .unwrap();

        assert_eq!(fonts.face("adocpdf-sans-regular.ttf"), Some(&[1, 2][..]));
        assert_eq!(fonts.face("adocpdf-sans-bold.ttf"), None);
        assert!(!fonts.is_empty());
    }

    #[test]
    fn any_other_name_is_refused() {
        let refused = SuppliedFonts::new()
            .with("../adocpdf-sans-regular.ttf", vec![1])
            .unwrap_err();

        assert_eq!(refused.name, "../adocpdf-sans-regular.ttf");
        assert!(refused.to_string().contains("is not a stand-in face"));
    }

    #[test]
    fn the_order_they_arrive_in_does_not_matter() {
        let one = SuppliedFonts::new()
            .with("adocpdf-mono-bold.ttf", vec![1])
            .and_then(|fonts| fonts.with("adocpdf-sans-bold.ttf", vec![2]))
            .unwrap();
        let other = SuppliedFonts::new()
            .with("adocpdf-sans-bold.ttf", vec![2])
            .and_then(|fonts| fonts.with("adocpdf-mono-bold.ttf", vec![1]))
            .unwrap();

        assert_eq!(one, other);
    }

    #[test]
    fn a_face_handed_in_twice_keeps_the_last() {
        let fonts = SuppliedFonts::new()
            .with("adocpdf-mono-bold.ttf", vec![1])
            .and_then(|fonts| fonts.with("adocpdf-mono-bold.ttf", vec![2]))
            .unwrap();

        assert_eq!(fonts.face("adocpdf-mono-bold.ttf"), Some(&[2][..]));
    }
}
