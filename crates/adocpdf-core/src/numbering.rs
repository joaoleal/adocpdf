//! The numbers a section heading can carry.
//!
//! A number arrives here finished. Which sections have one, and how they are
//! counted, are rules of the language the document was written in, and are
//! settled before the model is built; what the model guarantees is that a
//! number it holds is one that can be printed.

use std::error::Error;
use std::fmt;

/// A section's place in the numbering, such as `1.2` or `A.1`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionNumber {
    letter: Option<String>,
    components: Vec<usize>,
}

impl SectionNumber {
    /// Creates a number from its components, outermost first.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidSectionNumber`] when there are no components, or when
    /// one of them is zero: sections are counted from one.
    pub fn new(components: Vec<usize>) -> Result<Self, InvalidSectionNumber> {
        if components.is_empty() {
            return Err(InvalidSectionNumber::Empty);
        }
        if components.contains(&0) {
            return Err(InvalidSectionNumber::Zero);
        }
        Ok(Self {
            letter: None,
            components,
        })
    }

    /// Creates the number of a section inside the appendix lettered `letter`.
    ///
    /// The letter is whatever the document counts its appendices with, so it
    /// is text rather than a character from a known alphabet.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidSectionNumber`] when the letter is blank, or for the
    /// reasons [`SectionNumber::new`] does.
    pub fn in_appendix(
        letter: impl Into<String>,
        components: Vec<usize>,
    ) -> Result<Self, InvalidSectionNumber> {
        let letter = letter.into();
        if letter.trim().is_empty() {
            return Err(InvalidSectionNumber::BlankLetter);
        }
        Ok(Self {
            letter: Some(letter),
            ..Self::new(components)?
        })
    }

    /// The appendix letter the number begins with, if it is inside one.
    #[must_use]
    pub fn letter(&self) -> Option<&str> {
        self.letter.as_deref()
    }

    /// The components after any letter, outermost first. Never empty.
    #[must_use]
    pub fn components(&self) -> &[usize] {
        &self.components
    }
}

/// Every part is followed by a full stop, the last included: `1.2.`.
impl fmt::Display for SectionNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(letter) = &self.letter {
            write!(f, "{letter}.")?;
        }
        for component in &self.components {
            write!(f, "{component}.")?;
        }
        Ok(())
    }
}

/// Why a section number was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidSectionNumber {
    /// There was nothing to print.
    Empty,
    /// A component was zero.
    Zero,
    /// The appendix letter was blank.
    BlankLetter,
}

impl fmt::Display for InvalidSectionNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "a section number needs at least one component",
            Self::Zero => "sections are numbered from one, so no component can be zero",
            Self::BlankLetter => "an appendix letter cannot be blank",
        })
    }
}

impl Error for InvalidSectionNumber {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_prints_a_stop_after_every_component() {
        assert_eq!(SectionNumber::new(vec![1]).unwrap().to_string(), "1.");
        assert_eq!(
            SectionNumber::new(vec![1, 12, 3]).unwrap().to_string(),
            "1.12.3."
        );
    }

    #[test]
    fn a_number_inside_an_appendix_begins_with_its_letter() {
        let number = SectionNumber::in_appendix("B", vec![2, 1]).unwrap();

        assert_eq!(number.to_string(), "B.2.1.");
        assert_eq!(number.letter(), Some("B"));
        assert_eq!(number.components(), [2, 1]);
    }

    #[test]
    fn a_number_with_nothing_in_it_is_refused() {
        assert_eq!(
            SectionNumber::new(Vec::new()),
            Err(InvalidSectionNumber::Empty)
        );
        assert_eq!(
            SectionNumber::in_appendix("A", Vec::new()),
            Err(InvalidSectionNumber::Empty)
        );
    }

    #[test]
    fn a_zero_component_is_refused_wherever_it_is() {
        for components in [vec![0], vec![1, 0], vec![0, 1]] {
            assert_eq!(
                SectionNumber::new(components),
                Err(InvalidSectionNumber::Zero)
            );
        }
    }

    #[test]
    fn a_blank_appendix_letter_is_refused() {
        assert_eq!(
            SectionNumber::in_appendix(" ", vec![1]),
            Err(InvalidSectionNumber::BlankLetter)
        );
    }

    #[test]
    fn each_refusal_says_what_was_wrong() {
        for (error, word) in [
            (InvalidSectionNumber::Empty, "at least one"),
            (InvalidSectionNumber::Zero, "zero"),
            (InvalidSectionNumber::BlankLetter, "letter"),
        ] {
            assert!(error.to_string().contains(word), "got: {error}");
        }
    }
}
