//! Themes: the language Asciidoctor PDF's theme files are written in, the
//! themes and fonts that ship, and the step from one to the other.
//!
//! The only crate that names the YAML parser. It reads no file of its own, so
//! it works the same in a browser as on a command line.
//!
//! A theme goes through four steps. `yaml` turns a file into a tree of words.
//! `settings` makes one flat list of keys out of it and of every file it
//! extends, with variables and arithmetic done. `reader` checks one value at a
//! time. `model` puts the checked values into [`Theme`](adocpdf_core::theme::Theme).
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

mod arithmetic;
mod asked;
mod library;
mod model;
mod page;
mod reader;
mod settings;
mod shipped;
mod value;
mod yaml;

use adocpdf_core::fonts::FontCatalog;
use adocpdf_core::theme::{ThemeId, ThemeSet};
use adocpdf_domain::error::DomainError;
use adocpdf_domain::ports::{LoadedThemes, ThemeRepository, ThemeRequest};

/// The theme of a document that names none.
pub const DEFAULT: &str = "default";

/// The theme with the page on its side. It changes the page, so a section that
/// declares it starts a new one.
pub const WIDE: &str = "wide";

/// The theme in larger type. It leaves the page alone, so a section that
/// declares it goes on where the one before ended.
pub const LARGE_PRINT: &str = "large-print";

/// Supplies the themes that ship with the program.
#[derive(Debug, Clone, Copy, Default)]
pub struct ShippedThemes;

impl ShippedThemes {
    /// Creates the repository.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl ThemeRepository for ShippedThemes {
    fn load(&self, request: &ThemeRequest) -> Result<LoadedThemes, DomainError> {
        let (default, mut fonts, skipped) = asked::theme(DEFAULT, request, FontCatalog::new())?;
        let mut themes = ThemeSet::new(default);
        // A section with a theme of its own has the page of that theme, and not
        // the one the document asks for.
        let unchanged = ThemeRequest::default();
        for name in [WIDE, LARGE_PRINT] {
            let (theme, with_its_fonts, _) = asked::theme(name, &unchanged, fonts)?;
            fonts = with_its_fonts;
            let id = ThemeId::new(name).map_err(|error| invalid(name, &error))?;
            themes = themes.with(id, theme);
        }
        Ok(LoadedThemes {
            themes: themes.with_fonts(fonts),
            skipped,
        })
    }
}

/// Refuses the theme called `name`.
fn invalid(name: &str, reason: &dyn std::fmt::Display) -> DomainError {
    DomainError::InvalidTheme {
        id: name.to_owned(),
        reason: reason.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use adocpdf_core::fonts::FontFace;
    use adocpdf_core::look::HeadingRank;
    use adocpdf_core::presentation::Alignment;
    use adocpdf_core::style::{Color, Distance, FontStyle, Place, Size};
    use adocpdf_core::theme::Theme;

    use super::*;
    use crate::model::Page;
    use crate::reader::Reader;
    use crate::settings::Settings;
    use crate::value::Value;

    /// A value as `scripts/reference/themes.rb` writes it.
    fn written(value: &Value) -> String {
        match value {
            Value::Null => "~".to_owned(),
            Value::Number(number) if number.fract() == 0.0 => number.to_string(),
            Value::Number(number) => format!("{number:.6}"),
            Value::List(items) => {
                let items: Vec<_> = items.iter().map(written).collect();
                format!("[{}]", items.join(", "))
            }
            Value::Bool(value) => value.to_string(),
            Value::Text(_) | Value::Color(_) | Value::Transparent => {
                let text = value.to_text();
                let letters = text.chars().map(|letter| match letter {
                    ' '..='~' => letter.to_string(),
                    other => format!("<U+{:04X}>", u32::from(other)),
                });
                format!("\"{}\"", letters.collect::<String>())
            }
        }
    }

    /// Everything a theme says, as `scripts/reference/themes.rb` writes it.
    fn everything(settings: &Settings) -> String {
        let mut lines: Vec<String> = settings
            .iter()
            .map(|(key, setting)| format!("{key} = {}", written(&setting.value)))
            .collect();
        for (family, faces) in &settings.catalog {
            for (style, path) in faces {
                let file = path.trim_start_matches("GEM_FONTS_DIR/");
                lines.push(format!("font_catalog {family} {style} = {file}"));
            }
        }
        if !settings.fallbacks.is_empty() {
            let names = settings.fallbacks.iter().cloned().map(Value::Text);
            lines.push(format!(
                "font_fallbacks = {}",
                written(&Value::List(names.collect()))
            ));
        }
        lines.sort();
        lines.push(String::new());
        lines.join("\n")
    }

    #[test]
    fn every_theme_that_ships_says_what_the_reference_reads_in_it() {
        for (name, expected) in [
            ("base", include_str!("../reference/base.txt")),
            ("default", include_str!("../reference/default.txt")),
            (
                "default-for-print",
                include_str!("../reference/default-for-print.txt"),
            ),
            (
                "default-for-print-with-fallback-font",
                include_str!("../reference/default-for-print-with-fallback-font.txt"),
            ),
            (
                "default-for-print-with-font-fallbacks",
                include_str!("../reference/default-for-print-with-font-fallbacks.txt"),
            ),
            (
                "default-sans",
                include_str!("../reference/default-sans.txt"),
            ),
            (
                "default-sans-with-font-fallbacks",
                include_str!("../reference/default-sans-with-font-fallbacks.txt"),
            ),
            (
                "default-with-fallback-font",
                include_str!("../reference/default-with-fallback-font.txt"),
            ),
            (
                "default-with-font-fallbacks",
                include_str!("../reference/default-with-font-fallbacks.txt"),
            ),
        ] {
            let found = everything(&library::settings(name).unwrap());
            for (found, expected) in found.lines().zip(expected.lines()) {
                assert_eq!(found, expected, "in {name}");
            }
            assert_eq!(found.lines().count(), expected.lines().count(), "{name}");
        }
    }

    #[test]
    fn nothing_in_a_theme_that_ships_is_without_meaning() {
        for name in shipped::theme_names() {
            let settings = library::settings(name).unwrap();
            let reader = Reader::new(&settings);
            model::theme(&reader, &Page::default()).unwrap();
            assert_eq!(reader.into_meaningless(), [], "{name}");
            assert_eq!(settings.unknown, [], "{name}");
        }
    }

    fn themes() -> ThemeSet {
        ShippedThemes::new()
            .load(&ThemeRequest::default())
            .unwrap()
            .themes
    }

    fn default_theme() -> Theme {
        themes().default_theme().clone()
    }

    #[test]
    fn the_default_theme_is_set_as_the_reference_sets_it() {
        let theme = default_theme();
        let text = &theme.typography().text;
        assert_eq!(text.family.as_str(), "Noto Serif");
        assert!((text.size.points() - 10.5).abs() < 1e-9);
        assert!((text.leading() - 1.5).abs() < 1e-9);
        assert_eq!(text.color, Color::rgb(0x33, 0x33, 0x33));
        assert_eq!(theme.typography().alignment, Alignment::Justify);

        let margins = theme.geometry().margins();
        assert!((margins.top.points() - 36.0).abs() < 1e-9);
        assert!((margins.left.points() - 48.24).abs() < 1e-9);

        let look = theme.look();
        let heading = look.headings.of(HeadingRank::TOP);
        assert!(
            matches!(heading.text.size, Some(Size::Fixed(size)) if (size.points() - 27.0).abs() < 1e-9)
        );
        assert_eq!(heading.text.style, Some(FontStyle::Bold));
        assert!((heading.margin_top.points() - 4.8).abs() < 1e-9);
        assert_eq!(
            look.title_page.title_top,
            Some(Place::PercentOfArea(Distance::from_points(55.0).unwrap()))
        );
        assert_eq!(look.footer.text.color, None, "taken from body text");
        assert_eq!(
            look.footer.border.unwrap().color,
            Color::rgb(0xDD, 0xDD, 0xDD)
        );
        assert!(look.role("subtitle").is_some() && look.role("underline").is_some());
    }

    #[test]
    fn the_default_theme_brings_a_face_for_every_style() {
        let themes = themes();
        for family in ["Noto Serif", "M+ 1mn"] {
            let family = adocpdf_core::typography::FontFamily::new(family).unwrap();
            for style in FontStyle::ALL {
                let face: &FontFace = themes.fonts().face(&family, style).unwrap();
                assert!(!face.data.as_ref().is_empty(), "{family} {style}");
            }
        }
    }

    #[test]
    fn the_wide_theme_turns_the_page_and_changes_nothing_else() {
        let themes = themes();
        let default = themes.default_theme();
        let wide = themes.get(&ThemeId::new(WIDE).unwrap()).unwrap();
        assert_eq!(wide.geometry().width(), default.geometry().height());
        assert_eq!(wide.geometry().height(), default.geometry().width());
        assert_eq!(wide.typography(), default.typography());
        assert_eq!(wide.look(), default.look());
    }

    #[test]
    fn the_page_a_document_asks_for_is_not_that_of_a_section_with_its_own_theme() {
        let request = ThemeRequest {
            page_size: Some(adocpdf_domain::ports::Asked {
                value: "A5".to_owned(),
                location: adocpdf_domain::error::SourceLocation::new(2, 1),
            }),
            ..ThemeRequest::default()
        };
        let asked = ShippedThemes::new().load(&request).unwrap().themes;
        let wide = ThemeId::new(WIDE).unwrap();
        let width = |theme: &Theme| theme.geometry().width();

        assert_ne!(
            width(asked.default_theme()),
            width(themes().default_theme())
        );
        assert_eq!(asked.get(&wide), themes().get(&wide));
    }

    #[test]
    fn the_large_print_theme_leaves_the_page_alone() {
        let themes = themes();
        let default = themes.default_theme();
        let large = themes.get(&ThemeId::new(LARGE_PRINT).unwrap()).unwrap();
        assert_eq!(large.geometry(), default.geometry());
        assert!((large.typography().text.size.points() - 16.0).abs() < 1e-9);
        assert_ne!(
            large.look().headings.of(HeadingRank::TOP).text.size,
            default.look().headings.of(HeadingRank::TOP).text.size
        );
    }
}
