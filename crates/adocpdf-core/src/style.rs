//! What a theme can say about the look of text, and of what is around it.
//!
//! A theme styles by category: a heading, inline code, a caption. What a
//! category leaves out is taken from the text it stands in, so a category is a
//! [`TextChange`] and not a whole [`TextStyle`]. The two meet in
//! [`TextStyle::changed`], and nowhere else is inheritance decided.

use std::error::Error;
use std::fmt;

use crate::length::Length;
use crate::typography::FontFamily;

/// A finite distance, which may be zero or point the other way.
///
/// A [`Length`] measures something that exists: a page, a letter. This is the
/// space between two such things, and a theme may take some away.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub struct Distance(f64);

impl Distance {
    /// No distance at all.
    pub const ZERO: Self = Self(0.0);

    /// Creates a distance from a measurement in points.
    ///
    /// # Errors
    ///
    /// Returns [`NotFinite`] when the value is infinite or not a number.
    pub fn from_points(points: f64) -> Result<Self, NotFinite> {
        if points.is_finite() {
            Ok(Self(points))
        } else {
            Err(NotFinite)
        }
    }

    /// This distance in points.
    #[must_use]
    pub const fn points(self) -> f64 {
        self.0
    }
}

impl From<Length> for Distance {
    fn from(length: Length) -> Self {
        Self(length.points())
    }
}

/// A measurement that is infinite or not a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotFinite;

impl fmt::Display for NotFinite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a measurement must be a finite number")
    }
}

impl Error for NotFinite {}

/// How many times larger than something else, always more than zero.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Factor(f64);

impl Factor {
    /// As large as it is.
    pub const ONE: Self = Self(1.0);

    /// Creates a factor.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidFactor`] when the value is not finite, or is zero or
    /// negative.
    pub fn new(value: f64) -> Result<Self, InvalidFactor> {
        if value.is_finite() && value > 0.0 {
            Ok(Self(value))
        } else {
            Err(InvalidFactor)
        }
    }

    /// The factor as a number.
    #[must_use]
    pub const fn get(self) -> f64 {
        self.0
    }
}

/// A proposed factor that nothing can be multiplied by and still be there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidFactor;

impl fmt::Display for InvalidFactor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a factor must be a finite number greater than zero")
    }
}

impl Error for InvalidFactor {}

/// A colour, in one of the two ways a theme can name one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    /// Light, as a screen makes it.
    Rgb {
        /// How much red.
        red: u8,
        /// How much green.
        green: u8,
        /// How much blue.
        blue: u8,
    },
    /// Ink, as a press lays it down: cyan, magenta, yellow and black.
    Cmyk([InkShare; 4]),
}

impl Color {
    /// Black, which is what text is where a theme says nothing.
    pub const BLACK: Self = Self::rgb(0, 0, 0);

    /// A colour from its red, green and blue.
    #[must_use]
    pub const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self::Rgb { red, green, blue }
    }
}

/// How much of one ink a colour takes, in hundredths of a percent.
///
/// Kept as a whole number so that two colours can be told apart exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InkShare(u16);

impl InkShare {
    /// Creates a share from a percentage.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidInkShare`] for anything that is not from 0 to 100.
    pub fn from_percent(percent: f64) -> Result<Self, InvalidInkShare> {
        if !(0.0..=100.0).contains(&percent) {
            return Err(InvalidInkShare);
        }
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the value is from 0 to 10000, checked on the line above"
        )]
        let hundredths = (percent * 100.0).round() as u16;
        Ok(Self(hundredths))
    }

    /// The share as a percentage.
    #[must_use]
    pub fn percent(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

/// A proposed share of an ink that is less than none or more than all of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidInkShare;

impl fmt::Display for InvalidInkShare {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a share of an ink must be from 0 to 100 percent")
    }
}

impl Error for InvalidInkShare {}

/// The four faces a family can have.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum FontStyle {
    /// Upright, of ordinary weight.
    #[default]
    Normal,
    /// Upright and heavy.
    Bold,
    /// Slanted, of ordinary weight.
    Italic,
    /// Slanted and heavy.
    BoldItalic,
}

impl FontStyle {
    /// Every style, in the order a catalog lists them.
    pub const ALL: [Self; 4] = [Self::Normal, Self::Bold, Self::Italic, Self::BoldItalic];

    /// The style that is heavy, slanted, both or neither.
    #[must_use]
    pub const fn of(bold: bool, italic: bool) -> Self {
        match (bold, italic) {
            (false, false) => Self::Normal,
            (true, false) => Self::Bold,
            (false, true) => Self::Italic,
            (true, true) => Self::BoldItalic,
        }
    }

    /// Whether the style is heavy.
    #[must_use]
    pub const fn is_bold(self) -> bool {
        matches!(self, Self::Bold | Self::BoldItalic)
    }

    /// Whether the style is slanted.
    #[must_use]
    pub const fn is_italic(self) -> bool {
        matches!(self, Self::Italic | Self::BoldItalic)
    }

    /// This style with whatever `other` has besides.
    #[must_use]
    pub const fn and(self, other: Self) -> Self {
        Self::of(
            self.is_bold() || other.is_bold(),
            self.is_italic() || other.is_italic(),
        )
    }
}

impl fmt::Display for FontStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Normal => "normal",
            Self::Bold => "bold",
            Self::Italic => "italic",
            Self::BoldItalic => "bold italic",
        })
    }
}

/// A size of text, on its own or against the text around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Size {
    /// This large, wherever it is.
    Fixed(Length),
    /// So many times the size of the text around it.
    Relative(Factor),
}

/// A change made to the letters of a text before it is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LetterCase {
    /// All capitals.
    Uppercase,
    /// No capitals.
    Lowercase,
    /// A capital at the start of each word, and nowhere else in it.
    Capitalize,
    /// Small capitals in place of the letters a to z.
    SmallCaps,
}

/// What the typeface of Asciidoctor PDF's themes has for small capitals, from
/// a to z.
const SMALL_CAPITALS: [char; 26] = [
    'ᴀ', 'ʙ', 'ᴄ', 'ᴅ', 'ᴇ', 'ғ', 'ɢ', 'ʜ', 'ɪ', 'ᴊ', 'ᴋ', 'ʟ', 'ᴍ', 'ɴ', 'o', 'ᴘ', 'ǫ', 'ʀ', 's',
    'ᴛ', 'ᴜ', 'ᴠ', 'ᴡ', 'x', 'ʏ', 'ᴢ',
];

impl LetterCase {
    /// `text` in this case.
    #[must_use]
    pub fn apply(self, text: &str) -> String {
        self.apply_within(text, false)
    }

    /// `text` in this case, where its first letter may go on with a word that
    /// began in other text: only the first letter of a word is capitalised, and
    /// a word can be in two styles.
    #[must_use]
    pub fn apply_within(self, text: &str, within_a_word: bool) -> String {
        match self {
            Self::Uppercase => text.to_uppercase(),
            Self::Lowercase => text.to_lowercase(),
            Self::Capitalize => {
                let mut begins = !within_a_word;
                let mut result = String::with_capacity(text.len());
                for letter in text.chars() {
                    if begins {
                        // As Ruby's `capitalize`, which the reference uses.
                        result.extend(crate::title_case::title_case(letter));
                    } else {
                        result.extend(letter.to_lowercase());
                    }
                    begins = letter.is_whitespace();
                }
                result
            }
            Self::SmallCaps => text
                .chars()
                .map(|letter| {
                    u32::from(letter)
                        .checked_sub(u32::from('a'))
                        .and_then(|place| usize::try_from(place).ok())
                        .and_then(|place| SMALL_CAPITALS.get(place))
                        .copied()
                        .unwrap_or(letter)
                })
                .collect(),
        }
    }
}

/// Where a line is drawn against text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecorationLine {
    /// Under it.
    Underline,
    /// Through it.
    LineThrough,
}

/// A line drawn against text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Decoration {
    /// Where it is.
    pub line: DecorationLine,
    /// Its colour, or the text's where it has none of its own.
    pub color: Option<Color>,
    /// How thick it is.
    pub width: Distance,
}

/// Everything needed to set a piece of text.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyle {
    /// The family its faces come from.
    pub family: FontFamily,
    /// How large it is.
    pub size: Length,
    /// Which face of the family it is set in.
    pub style: FontStyle,
    /// Its colour.
    pub color: Color,
    /// How far apart its lines are, as a factor of its size.
    ///
    /// One sets them as close as the typeface allows, not as far apart as the
    /// size: what it adds or takes away is a share of the size, on top of the
    /// typeface's own ascent and descent.
    pub line_height: Factor,
    /// Whether pairs of letters are moved closer together.
    pub kerning: bool,
    /// What is done to its letters first.
    pub letter_case: Option<LetterCase>,
}

impl TextStyle {
    /// This style with what a category asks for in place of its own.
    #[must_use]
    pub fn changed(&self, change: &TextChange) -> Self {
        Self {
            family: change.family.as_ref().unwrap_or(&self.family).clone(),
            size: match change.size {
                None => self.size,
                Some(Size::Fixed(size)) => size,
                Some(Size::Relative(factor)) => self.size.times(factor),
            },
            style: change.style.unwrap_or(self.style),
            color: change.color.unwrap_or(self.color),
            line_height: change.line_height.unwrap_or(self.line_height),
            kerning: change.kerning.unwrap_or(self.kerning),
            letter_case: change.letter_case.unwrap_or(self.letter_case),
        }
    }

    /// The space between two lines beyond what the typeface takes up, which
    /// may be less than none.
    #[must_use]
    pub fn leading(&self) -> f64 {
        (self.line_height.get() - 1.0) * self.size.points()
    }
}

/// What a category of text has of its own. The rest is inherited.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextChange {
    /// The family.
    pub family: Option<FontFamily>,
    /// The size.
    pub size: Option<Size>,
    /// The face.
    pub style: Option<FontStyle>,
    /// The colour.
    pub color: Option<Color>,
    /// How far apart lines are.
    pub line_height: Option<Factor>,
    /// Whether pairs of letters are moved closer together.
    pub kerning: Option<bool>,
    /// What is done to the letters, where `Some(None)` undoes what the text
    /// around has done to its own.
    pub letter_case: Option<Option<LetterCase>>,
    /// A line drawn against the text.
    pub decoration: Option<Decoration>,
}

/// A distance for each side of something.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Edges {
    /// Above.
    pub top: Distance,
    /// To the right.
    pub right: Distance,
    /// Below.
    pub bottom: Distance,
    /// To the left.
    pub left: Distance,
}

/// How a rule or a border is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LineStyle {
    /// Without a gap.
    #[default]
    Solid,
    /// In dashes four times as long as it is thick.
    Dashed,
    /// In dots as long as it is thick.
    Dotted,
    /// As two thinner ones.
    Double,
}

/// A line drawn on the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RuleStyle {
    /// How thick it is.
    pub width: Distance,
    /// Its colour.
    pub color: Color,
    /// How it is drawn.
    pub style: LineStyle,
}

/// A place down a page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// This far below the margin.
    Below(Distance),
    /// This share of the area inside the margins below its top, in percent.
    PercentOfArea(Distance),
    /// This share of the whole page below the page's top, in percent.
    PercentOfPage(Distance),
}

/// How a run of text within a line is set: its style, and what is behind it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InlineLook {
    /// The style of the text.
    pub text: TextChange,
    /// Whether its face takes the place of that of the text around it, rather
    /// than being added to it: italic in bold is then italic, and not both.
    pub replaces_face: bool,
    /// What is behind it.
    pub background: Option<Color>,
    /// What is drawn around it.
    pub border: Option<InlineBorder>,
    /// How far what is behind it and around it reaches past the text, which is
    /// moved away from its neighbours by as much.
    pub offset: Distance,
    /// How round the corners are.
    pub radius: Distance,
}

/// A border around a run of text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InlineBorder {
    /// How thick it is.
    pub width: Distance,
    /// Its colour.
    pub color: Color,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_in_two_styles_has_one_capital() {
        let case = LetterCase::Capitalize;
        assert_eq!(case.apply("the engLINE runs"), "The Engline Runs");
        assert_eq!(case.apply_within("line runs", true), "line Runs");
    }

    fn base() -> TextStyle {
        TextStyle {
            family: FontFamily::new("Noto Serif").unwrap(),
            size: Length::from_points(10.0).unwrap(),
            style: FontStyle::Normal,
            color: Color::BLACK,
            line_height: Factor::new(1.2).unwrap(),
            kerning: true,
            letter_case: Some(LetterCase::Uppercase),
        }
    }

    #[test]
    fn a_change_that_says_nothing_changes_nothing() {
        assert_eq!(base().changed(&TextChange::default()), base());
    }

    #[test]
    fn each_thing_a_change_names_replaces_what_was_there() {
        let mono = FontFamily::new("M+ 1mn").unwrap();
        let changed = base().changed(&TextChange {
            family: Some(mono.clone()),
            size: Some(Size::Fixed(Length::from_points(7.0).unwrap())),
            style: Some(FontStyle::Bold),
            color: Some(Color::rgb(1, 2, 3)),
            line_height: Some(Factor::ONE),
            kerning: Some(false),
            letter_case: Some(None),
            decoration: None,
        });

        assert_eq!(
            changed,
            TextStyle {
                family: mono,
                size: Length::from_points(7.0).unwrap(),
                style: FontStyle::Bold,
                color: Color::rgb(1, 2, 3),
                line_height: Factor::ONE,
                kerning: false,
                letter_case: None,
            }
        );
    }

    #[test]
    fn a_relative_size_is_taken_from_the_text_around_it() {
        let larger = TextChange {
            size: Some(Size::Relative(Factor::new(1.2).unwrap())),
            ..TextChange::default()
        };

        let once = base().changed(&larger);
        let twice = once.changed(&larger);

        assert!((once.size.points() - 12.0).abs() < 1e-9);
        assert!((twice.size.points() - 14.4).abs() < 1e-9);
    }

    #[test]
    fn leading_is_what_the_line_height_adds_to_the_typeface() {
        let mut style = base();
        assert!((style.leading() - 2.0).abs() < 1e-9);

        style.line_height = Factor::new(0.9).unwrap();
        assert!((style.leading() + 1.0).abs() < 1e-9);
    }

    #[test]
    fn numbers_that_measure_nothing_are_refused() {
        assert_eq!(Distance::from_points(f64::NAN), Err(NotFinite));
        assert_eq!(Distance::from_points(f64::INFINITY), Err(NotFinite));
        assert!(Distance::from_points(-3.0).is_ok());
        for value in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(Factor::new(value), Err(InvalidFactor));
        }
        for value in [-0.1, 100.1, f64::NAN] {
            assert_eq!(InkShare::from_percent(value), Err(InvalidInkShare));
        }
        assert!((InkShare::from_percent(12.34).unwrap().percent() - 12.34).abs() < 1e-9);
    }

    #[test]
    fn styles_combine_and_divide() {
        for style in FontStyle::ALL {
            assert_eq!(FontStyle::of(style.is_bold(), style.is_italic()), style);
            assert_eq!(style.and(FontStyle::Normal), style);
        }
        assert_eq!(
            FontStyle::Bold.and(FontStyle::Italic),
            FontStyle::BoldItalic
        );
    }

    #[test]
    fn each_letter_case_changes_the_letters() {
        for (case, expected) in [
            (LetterCase::Uppercase, "AN \"ÉTUDE\" IN C"),
            (LetterCase::Lowercase, "an \"étude\" in c"),
            (LetterCase::SmallCaps, "Aɴ \"Éᴛᴜᴅᴇ\" ɪɴ C"),
        ] {
            assert_eq!(case.apply("An \"Étude\" in C"), expected);
        }
        assert_eq!(
            LetterCase::Capitalize.apply("the iPhone  of\tmary"),
            "The Iphone  Of\tMary"
        );
        assert_eq!(LetterCase::Capitalize.apply("ǆungla ǆ"), "ǅungla ǅ");
        assert_eq!(LetterCase::Capitalize.apply("\u{1C90}A"), "\u{10D0}a");
    }

    #[test]
    fn what_was_refused_says_why() {
        assert!(NotFinite.to_string().contains("finite"));
        assert!(InvalidFactor.to_string().contains("greater than zero"));
        assert!(InvalidInkShare.to_string().contains("100"));
        assert_eq!(FontStyle::BoldItalic.to_string(), "bold italic");
    }
}
