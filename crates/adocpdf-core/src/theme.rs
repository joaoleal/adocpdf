//! Themes, and the set of them a document draws on.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use crate::fonts::FontCatalog;
use crate::geometry::{Margins, PageGeometry};
use crate::length::Length;
use crate::look::Look;
use crate::settings::DocumentSettings;
use crate::style::{Color, Factor, FontStyle, TextStyle};
use crate::typography::{FontFamily, Typography};

/// The name a document uses to refer to a theme.
///
/// Constrained to lowercase letters, digits and hyphens so an identifier is
/// safe to place in a diagnostic or a file name without further quoting.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ThemeId(String);

impl ThemeId {
    /// The longest identifier accepted.
    pub const MAX_LENGTH: usize = 64;

    /// Creates a theme identifier.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidThemeId`] when the identifier is empty, longer than
    /// [`ThemeId::MAX_LENGTH`], or contains anything other than a lowercase
    /// ASCII letter, a digit, or a hyphen.
    pub fn new(id: &str) -> Result<Self, InvalidThemeId> {
        if id.is_empty() {
            return Err(InvalidThemeId::Empty);
        }
        if id.chars().count() > Self::MAX_LENGTH {
            return Err(InvalidThemeId::TooLong {
                length: id.chars().count(),
            });
        }
        if let Some(character) = id
            .chars()
            .find(|c| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-'))
        {
            return Err(InvalidThemeId::ForbiddenCharacter { character });
        }
        Ok(Self(id.to_owned()))
    }

    /// The identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Why a proposed theme identifier is not usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidThemeId {
    /// The identifier was empty.
    Empty,
    /// The identifier exceeded [`ThemeId::MAX_LENGTH`].
    TooLong {
        /// How many characters the identifier had.
        length: usize,
    },
    /// The identifier contained a character outside the permitted alphabet.
    ForbiddenCharacter {
        /// The first offending character.
        character: char,
    },
}

impl fmt::Display for InvalidThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("theme id must not be empty"),
            Self::TooLong { length } => write!(
                f,
                "theme id must be at most {} characters, got {length}",
                ThemeId::MAX_LENGTH
            ),
            Self::ForbiddenCharacter { character } => write!(
                f,
                "theme id must contain only lowercase letters, digits and hyphens, but \
                 contains {character:?}"
            ),
        }
    }
}

impl Error for InvalidThemeId {}

/// A complete visual treatment: how the page is shaped and how text is set.
///
/// The two halves are kept separately addressable because changing one has a
/// consequence changing the other does not: a page-geometry change forces a
/// page break where any other does not.
///
/// Beside them are the settings that belong to a document and not to a passage
/// of it. Only the theme of the whole document is asked for those.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    geometry: PageGeometry,
    background: Option<Color>,
    typography: Typography,
    look: Look,
    settings: DocumentSettings,
}

impl Theme {
    /// Creates a theme from a page geometry and the style of body text. It sets
    /// everything else like body text, and has the default settings for a
    /// document.
    #[must_use]
    pub fn new(geometry: PageGeometry, typography: Typography) -> Self {
        Self {
            geometry,
            background: None,
            typography,
            look: Look::default(),
            settings: DocumentSettings::default(),
        }
    }

    /// Gives the theme a look for what is not body text.
    #[must_use]
    pub fn with_look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Gives the pages a colour.
    #[must_use]
    pub const fn with_background(mut self, background: Option<Color>) -> Self {
        self.background = background;
        self
    }

    /// Gives the theme its own settings for a document.
    #[must_use]
    pub fn with_settings(mut self, settings: DocumentSettings) -> Self {
        self.settings = settings;
        self
    }

    /// How the page is shaped.
    #[must_use]
    pub fn geometry(&self) -> &PageGeometry {
        &self.geometry
    }

    /// The colour of the pages, where they have one.
    ///
    /// It is the page's, so a passage with another one starts on a new page.
    #[must_use]
    pub const fn background(&self) -> Option<Color> {
        self.background
    }

    /// How body text is set.
    #[must_use]
    pub fn typography(&self) -> &Typography {
        &self.typography
    }

    /// How everything else is set.
    #[must_use]
    pub const fn look(&self) -> &Look {
        &self.look
    }

    /// What the theme decides for a document as a whole.
    #[must_use]
    pub const fn settings(&self) -> &DocumentSettings {
        &self.settings
    }
}

/// What changes when the document moves from one theme to another.
///
/// The distinction exists because the two halves of a theme have different
/// consequences: the layout engine starts a new page when the page changes
/// mid-document, but continues on the current page when only typography does.
/// Classifying the transition here — rather than discovering it from the
/// engine's behaviour — means the rule is testable without rendering anything,
/// and can be reported to an author before a render happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeTransition {
    /// The two themes set a passage alike. Nothing needs to be emitted at all.
    ///
    /// Their settings for a document may differ: a passage has no say in them.
    Unchanged,
    /// Only how things are set differs. Text continues on the current page.
    TypographyOnly,
    /// The page differs, in its size, its margins or its colour. The following
    /// content starts on a new page.
    Page,
}

impl ThemeTransition {
    /// Classifies the move from `previous` to `next`.
    #[must_use]
    pub fn classify(previous: &Theme, next: &Theme) -> Self {
        if (previous.geometry(), previous.background()) != (next.geometry(), next.background()) {
            Self::Page
        } else if (previous.typography(), previous.look()) != (next.typography(), next.look()) {
            Self::TypographyOnly
        } else {
            Self::Unchanged
        }
    }

    /// Whether this transition makes the following content start on a new page.
    #[must_use]
    pub fn forces_page_break(self) -> bool {
        matches!(self, Self::Page)
    }

    /// Whether this transition requires emitting anything at all.
    #[must_use]
    pub fn requires_emission(self) -> bool {
        !matches!(self, Self::Unchanged)
    }
}

impl fmt::Display for ThemeTransition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unchanged => f.write_str("no change"),
            Self::TypographyOnly => f.write_str("typography only, continues on the same page"),
            Self::Page => f.write_str("page, starts a new page"),
        }
    }
}

/// The themes a document may refer to, and the one it falls back on.
///
/// Backed by an ordered map: iteration order is a function of the identifiers
/// alone, never of insertion order or hashing, so a document renders the same
/// way on every run.
#[derive(Debug, Clone, PartialEq)]
pub struct ThemeSet {
    default: Theme,
    named: BTreeMap<ThemeId, Theme>,
    fonts: FontCatalog,
}

impl ThemeSet {
    /// Creates a set with the given default and no named themes.
    #[must_use]
    pub fn new(default: Theme) -> Self {
        Self {
            default,
            named: BTreeMap::new(),
            fonts: FontCatalog::new(),
        }
    }

    /// Gives the themes the fonts they name.
    #[must_use]
    pub fn with_fonts(mut self, fonts: FontCatalog) -> Self {
        self.fonts = fonts;
        self
    }

    /// The fonts that any of the themes can set text in.
    #[must_use]
    pub const fn fonts(&self) -> &FontCatalog {
        &self.fonts
    }

    /// Adds a named theme, replacing any theme already under that identifier.
    #[must_use]
    pub fn with(mut self, id: ThemeId, theme: Theme) -> Self {
        self.named.insert(id, theme);
        self
    }

    /// The theme applied when nothing overrides it.
    #[must_use]
    pub fn default_theme(&self) -> &Theme {
        &self.default
    }

    /// Looks a theme up by identifier.
    ///
    /// Returns `None` when no theme carries that identifier; the caller decides
    /// whether that is an error, because the answer differs between a document
    /// referring to a missing theme and a caller merely asking.
    #[must_use]
    pub fn get(&self, id: &ThemeId) -> Option<&Theme> {
        self.named.get(id)
    }

    /// The identifiers of every named theme, in a stable order.
    pub fn ids(&self) -> impl Iterator<Item = &ThemeId> {
        self.named.keys()
    }
}

impl Default for ThemeSet {
    /// The theme that says nothing, and no font to set it in.
    fn default() -> Self {
        Self::new(plain_theme())
    }
}

/// What a theme begins from that says nothing at all.
///
/// The values are those Asciidoctor PDF begins from when a theme extends no
/// other: black Helvetica at 12 points, as close as the typeface allows, on A4
/// with half an inch of margin. It is not the theme of a document that names
/// none; that one is a theme file like any other.
///
/// # Panics
///
/// Does not panic. The values are constants known to satisfy every validation
/// rule, and a test below proves it, but the constructors are fallible so the
/// unwraps are written out rather than hidden.
#[must_use]
#[allow(
    clippy::expect_used,
    reason = "the arguments are compile-time constants, and \
              `a_theme_that_says_nothing_is_valid_and_a4_sized` proves they satisfy every rule. \
              Making this fallible would push an error that cannot occur onto every caller."
)]
pub fn plain_theme() -> Theme {
    let points = |points| Length::from_points(points).expect("the constant is a valid length");
    let geometry = PageGeometry::new(
        points(A4_POINTS.0),
        points(A4_POINTS.1),
        Margins::uniform(points(36.0)),
    )
    .expect("A4 with half-inch margins leaves a printable area");

    let typography = Typography::new(TextStyle {
        family: FontFamily::new("Helvetica").expect("the family name is well formed"),
        size: points(12.0),
        style: FontStyle::Normal,
        color: Color::BLACK,
        line_height: Factor::ONE,
        kerning: true,
        letter_case: None,
    });

    Theme::new(geometry, typography)
}

/// The width and height of an A4 page as PDF programs round them.
const A4_POINTS: (f64, f64) = (595.28, 841.89);

#[cfg(test)]
mod tests {
    use super::*;

    fn theme_with_width(millimeters: f64) -> Theme {
        let geometry = PageGeometry::new(
            Length::from_millimeters(millimeters).unwrap(),
            Length::from_millimeters(297.0).unwrap(),
            Margins::uniform(Length::from_millimeters(10.0).unwrap()),
        )
        .unwrap();
        Theme::new(geometry, plain_theme().typography().clone())
    }

    fn larger_text() -> Typography {
        let mut typography = plain_theme().typography().clone();
        typography.text.size = Length::from_points(18.0).unwrap();
        typography
    }

    #[test]
    fn a_theme_that_says_nothing_is_valid_and_a4_sized() {
        let theme = plain_theme();

        assert!((theme.geometry().width().millimeters() - 210.0).abs() < 0.01);
        assert!((theme.geometry().height().millimeters() - 297.0).abs() < 0.01);
        assert!((theme.typography().text.size.points() - 12.0).abs() < 1e-9);
    }

    #[test]
    fn a_new_set_falls_back_on_the_theme_that_says_nothing() {
        let set = ThemeSet::default();

        assert_eq!(set.default_theme(), &plain_theme());
    }

    #[test]
    fn a_named_theme_can_be_looked_up() {
        let id = ThemeId::new("wide").unwrap();
        let set = ThemeSet::default().with(id.clone(), theme_with_width(420.0));

        let found = set.get(&id).expect("the theme was just added");

        assert!((found.geometry().width().millimeters() - 420.0).abs() < 1e-9);
    }

    #[test]
    fn looking_up_an_unknown_theme_finds_nothing() {
        let set = ThemeSet::default();

        assert!(set.get(&ThemeId::new("absent").unwrap()).is_none());
    }

    #[test]
    fn adding_a_theme_twice_keeps_the_later_one() {
        let id = ThemeId::new("body").unwrap();

        let set = ThemeSet::default()
            .with(id.clone(), theme_with_width(300.0))
            .with(id.clone(), theme_with_width(400.0));

        let found = set.get(&id).unwrap();
        assert!((found.geometry().width().millimeters() - 400.0).abs() < 1e-9);
    }

    #[test]
    fn identifiers_are_listed_in_a_stable_order() {
        let set = ThemeSet::default()
            .with(ThemeId::new("zebra").unwrap(), theme_with_width(300.0))
            .with(ThemeId::new("alpha").unwrap(), theme_with_width(300.0))
            .with(ThemeId::new("middle").unwrap(), theme_with_width(300.0));

        let ids: Vec<&str> = set.ids().map(ThemeId::as_str).collect();

        assert_eq!(
            ids,
            ["alpha", "middle", "zebra"],
            "iteration order must depend on the identifiers alone, so renders are reproducible"
        );
    }

    #[test]
    fn changing_the_page_size_forces_a_page_break() {
        let transition =
            ThemeTransition::classify(&theme_with_width(210.0), &theme_with_width(420.0));

        assert_eq!(transition, ThemeTransition::Page);
        assert!(transition.forces_page_break());
    }

    #[test]
    fn changing_only_the_typography_does_not_force_a_page_break() {
        let base = theme_with_width(210.0);
        let restyled = Theme::new(*base.geometry(), larger_text());

        let transition = ThemeTransition::classify(&base, &restyled);

        assert_eq!(transition, ThemeTransition::TypographyOnly);
        assert!(!transition.forces_page_break());
        assert!(
            transition.requires_emission(),
            "the new typography still has to reach the output"
        );
    }

    #[test]
    fn a_heading_in_another_colour_is_a_change_that_stays_on_the_page() {
        let mut look = Look::default();
        look.codespan.text.color = Some(Color::rgb(1, 2, 3));

        let transition = ThemeTransition::classify(&plain_theme(), &plain_theme().with_look(look));

        assert_eq!(transition, ThemeTransition::TypographyOnly);
    }

    #[test]
    fn another_colour_of_the_page_forces_a_page_break() {
        let coloured = plain_theme().with_background(Some(Color::rgb(1, 2, 3)));

        let plain = plain_theme();

        for (previous, next) in [(&plain, &coloured), (&coloured, &plain)] {
            let transition = ThemeTransition::classify(previous, next);

            assert_eq!(transition, ThemeTransition::Page);
            assert!(transition.forces_page_break());
        }
    }

    #[test]
    fn a_transition_between_identical_themes_changes_nothing() {
        let transition =
            ThemeTransition::classify(&theme_with_width(210.0), &theme_with_width(210.0));

        assert_eq!(transition, ThemeTransition::Unchanged);
        assert!(!transition.forces_page_break());
        assert!(
            !transition.requires_emission(),
            "a redundant declaration must leave the output byte-identical"
        );
    }

    #[test]
    fn a_geometry_change_outranks_a_simultaneous_typography_change() {
        let base = theme_with_width(210.0);
        let both = Theme::new(*theme_with_width(420.0).geometry(), larger_text());

        let transition = ThemeTransition::classify(&base, &both);

        assert_eq!(
            transition,
            ThemeTransition::Page,
            "when both halves change, the page break still has to happen"
        );
    }

    #[test]
    fn a_transition_describes_its_own_consequence() {
        assert!(ThemeTransition::Page.to_string().contains("new page"));
        assert!(
            ThemeTransition::TypographyOnly
                .to_string()
                .contains("same page")
        );
    }

    #[test]
    fn a_well_formed_identifier_is_accepted() {
        assert_eq!(ThemeId::new("chapter-2").unwrap().as_str(), "chapter-2");
    }

    #[test]
    fn an_empty_identifier_is_rejected() {
        assert_eq!(ThemeId::new(""), Err(InvalidThemeId::Empty));
    }

    #[test]
    fn an_identifier_with_uppercase_or_markup_is_rejected() {
        for id in ["Chapter", "chapter 2", "chapter#", "chapter/../etc"] {
            assert!(
                matches!(
                    ThemeId::new(id),
                    Err(InvalidThemeId::ForbiddenCharacter { .. })
                ),
                "{id:?} must not be accepted as a theme id"
            );
        }
    }

    #[test]
    fn an_overlong_identifier_is_rejected() {
        let id = "a".repeat(ThemeId::MAX_LENGTH + 1);

        assert!(matches!(
            ThemeId::new(&id),
            Err(InvalidThemeId::TooLong { .. })
        ));
    }

    #[test]
    fn themes_that_differ_only_in_a_document_s_settings_are_alike_to_a_passage() {
        use crate::settings::Setting;

        let theme = plain_theme();
        let footless = theme
            .clone()
            .with_settings(theme.settings().clone().with(Setting::FooterShown(false)));

        assert_ne!(theme, footless);
        assert_eq!(
            ThemeTransition::classify(&theme, &footless),
            ThemeTransition::Unchanged
        );
    }
}
