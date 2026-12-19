//! Themes: the language Asciidoctor PDF's theme files are written in, the
//! themes and fonts that ship, and the step from one to the other.
//!
//! The only crate that names the YAML parser. It reads no file of its own, so
//! it works the same in a browser as on a command line.
//!
//! A theme goes through four steps. `yaml` turns a file into a tree of words.
//! `settings` makes one flat list of keys out of it and of every file it
//! extends, with variables and arithmetic done. `reader` checks one value at a
//! time. `model` puts the checked values into [`Theme`].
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
mod budget;
mod catalog;
mod keys;
mod library;
mod model;
mod page;
mod reader;
mod report;
mod settings;
mod shipped;
mod value;
mod yaml;

use std::path::{Path, PathBuf};

use adocpdf_core::fonts::FontCatalog;
use adocpdf_core::theme::{Theme, ThemeId, ThemeSet};
use adocpdf_domain::error::{DomainError, SourceLocation};
use adocpdf_domain::ports::{
    Asked, LoadedThemes, SkippedConstruct, ThemeFiles, ThemeRepository, ThemeRequest,
};

use crate::catalog::{FontDir, Fonts, Unadded};
use crate::library::{Found, Origin, Shelf};

/// The theme of a document that names none.
pub const DEFAULT: &str = "default";

/// The theme of a document that names none and is to be printed.
const FOR_PRINT: &str = "default-for-print";

/// The theme with the page on its side. It changes the page, so a section that
/// declares it starts a new one.
pub const WIDE: &str = "wide";

/// The theme in larger type. It leaves the page alone, so a section that
/// declares it goes on where the one before ended.
pub const LARGE_PRINT: &str = "large-print";

/// Supplies the themes that ship with the program, and those of an author's.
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
    fn load(
        &self,
        request: &ThemeRequest,
        files: &dyn ThemeFiles,
    ) -> Result<LoadedThemes, DomainError> {
        let places = Places::of(request);
        let mut on_shelf = Shelf::new(files);
        let mut fonts = Fonts::new(files);
        let (name, found, catalog, mut skipped) =
            document_theme(request, &places, &mut on_shelf, &mut fonts)?;
        let catalog = catalog::with_places_named(catalog, &found.settings);
        let (catalog, missing, over) = catalog::with_fallbacks(catalog, &found.settings);
        skipped.extend(over.map(|named| {
            SkippedConstruct::in_document(
                format!(
                    "theme key \"font_fallbacks\", which names {named} families, more than the {} \
                     it may (the first {} are used)",
                    catalog::MAX_FALLBACKS,
                    catalog::MAX_FALLBACKS
                ),
                SourceLocation::START,
            )
        }));
        skipped.extend(missing.iter().map(|family| {
            SkippedConstruct::in_document(
                format!("font family {family:?}, which the theme falls back on and this build leaves out"),
                SourceLocation::START,
            )
        }));
        let (default, refused) = asked::theme(&found.settings, &name, request)?;
        skipped.extend(refused);
        let mut themes = ThemeSet::new(default);
        let mut catalog = catalog;
        for name in sections(request) {
            let Some((theme, refused)) =
                section_theme(&name, &places, &mut on_shelf, &mut fonts, &mut catalog)?
            else {
                continue;
            };
            skipped.extend(refused);
            let id = ThemeId::new(&name).map_err(|error| invalid(&name, &error))?;
            themes = themes.with(id, theme);
        }
        Ok(LoadedThemes {
            themes: themes.with_fonts(catalog::with_stand_ins(catalog)),
            skipped: once_each(skipped),
        })
    }
}

/// `skipped` with each report kept the first time only: themes that share a
/// file share its problems, and one report of each is enough.
fn once_each(skipped: Vec<SkippedConstruct>) -> Vec<SkippedConstruct> {
    let mut seen = std::collections::BTreeSet::new();
    skipped
        .into_iter()
        .filter(|report| {
            seen.insert((
                report.construct.clone(),
                report.file.clone(),
                report.location,
            ))
        })
        .collect()
}

/// The names of the themes a section may have: those the sections name, and
/// the two that ship for them.
fn sections(request: &ThemeRequest) -> Vec<String> {
    let mut names = request.sections.clone();
    for name in [WIDE, LARGE_PRINT] {
        if !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// Where a document's themes and fonts are, as it says.
struct Places {
    /// The directory the document is in, never empty.
    document_dir: PathBuf,
    /// Its themes directory, as a path.
    themes_dir: Option<PathBuf>,
    /// Its fonts directories, where it names them.
    fonts_dirs: Option<Vec<FontDir>>,
}

impl Places {
    fn of(request: &ThemeRequest) -> Self {
        let document_dir = if request.document_dir.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            request.document_dir.clone()
        };
        let mut places = Self {
            document_dir,
            themes_dir: None,
            fonts_dirs: None,
        };
        places.themes_dir = request
            .themes_dir
            .as_ref()
            .map(|asked| places.in_document(&Self::with_docdir(&asked.value)));
        places.fonts_dirs = request.fonts_dir.as_ref().map(|asked| {
            catalog::dirs_named(&Self::with_docdir(&asked.value), |dir| {
                places.in_document(dir)
            })
        });
        places
    }

    /// `value` with its first `{docdir}` the document's directory, as the
    /// reference has it. Every path a document writes is relative to that
    /// directory already, so here it is `.`.
    fn with_docdir(value: &str) -> String {
        value.replacen("{docdir}", ".", 1)
    }

    /// A path the document writes: relative to the document, so that a render
    /// does not depend on where it is run from.
    fn in_document(&self, path: &str) -> PathBuf {
        library::normal(&self.document_dir.join(path))
    }

    /// Where the fonts of a theme in `theme_dir` are looked for.
    fn font_dirs(&self, theme_dir: Option<&Path>) -> Vec<FontDir> {
        self.fonts_dirs
            .clone()
            .unwrap_or_else(|| catalog::dirs_of(theme_dir))
    }
}

/// The document's theme: its name, what it says, the fonts its catalog
/// brings, and what to report of choosing it.
///
/// A theme that cannot be found or read is reported, and the default is used
/// in its place, as the reference does; so is one whose catalog takes the
/// render past a limit of fonts, as for the other limits of themes.
fn document_theme(
    request: &ThemeRequest,
    places: &Places,
    shelf: &mut Shelf<'_>,
    fonts: &mut Fonts<'_>,
) -> Result<(String, Found, FontCatalog, Vec<SkippedConstruct>), DomainError> {
    let (name, origin, dir, asked) = asked_for(request, places);
    let reason = match library::load(&origin, dir.as_deref(), shelf, &asked.asker()) {
        Ok(found) => {
            let dirs = places.font_dirs(found.dir.as_deref());
            match fonts.add(FontCatalog::new(), &found.settings, &name, &dirs) {
                Ok(catalog) => return Ok((name, found, catalog, Vec::new())),
                Err(Unadded::Over(reason)) => reason,
                Err(Unadded::Failed(error)) => return Err(error),
            }
        }
        Err(failure) => failure.reason()?,
    };
    // What the theme applied and read is not used, so it does not count, and
    // the default is never refused for what it took.
    shelf.forget_applied();
    fonts.forget();
    let found = library::load(&Origin::Shipped(DEFAULT.to_owned()), None, shelf, DEFAULT)
        .map_err(|failure| invalid(DEFAULT, &failure.reason().unwrap_or_else(|e| e.to_string())))?;
    let dirs = places.font_dirs(found.dir.as_deref());
    let catalog = fonts
        .add(FontCatalog::new(), &found.settings, DEFAULT, &dirs)
        .map_err(|unadded| unadded.into_error(DEFAULT))?;
    Ok((
        DEFAULT.to_owned(),
        found,
        catalog,
        vec![asked.refused(&name, &reason)],
    ))
}

/// The theme the document asks for, where it is, and who asked for it.
fn asked_for<'r>(
    request: &'r ThemeRequest,
    places: &Places,
) -> (String, Origin, Option<PathBuf>, Asking<'r>) {
    let themes_dir = places.themes_dir.as_deref();
    match (&request.command_line, &request.theme) {
        (Some(name), _) => {
            let (origin, dir) = Origin::find(name, themes_dir);
            (name.clone(), origin, dir, Asking::CommandLine)
        }
        (None, Some(asked)) => {
            let beside =
                library::names_a_file(&asked.value).then_some(places.document_dir.as_path());
            let (origin, dir) = Origin::find(&asked.value, themes_dir.or(beside));
            (asked.value.clone(), origin, dir, Asking::Document(asked))
        }
        (None, None) => {
            let printed = request
                .media
                .as_ref()
                .is_some_and(|media| media.value != "screen");
            let name = if printed { FOR_PRINT } else { DEFAULT };
            let (origin, dir) = Origin::find(name, None);
            (name.to_owned(), origin, dir, Asking::Nobody)
        }
    }
}

/// Who named the document's theme.
enum Asking<'a> {
    CommandLine,
    Document(&'a Asked),
    Nobody,
}

impl Asking<'_> {
    /// Who asked, as an error names them.
    fn asker(&self) -> String {
        match self {
            Self::CommandLine => "option \"--theme\"".to_owned(),
            Self::Document(asked) => format!("attribute \"pdf-theme\" at {}", asked.location),
            Self::Nobody => "the theme".to_owned(),
        }
    }

    /// The report of a theme called `name` that could not be had.
    fn refused(&self, name: &str, reason: &str) -> SkippedConstruct {
        let (what, location) = match self {
            Self::CommandLine => ("option \"--theme\"".to_owned(), SourceLocation::START),
            Self::Document(asked) => ("attribute \"pdf-theme\"".to_owned(), asked.location),
            Self::Nobody => ("the theme".to_owned(), SourceLocation::START),
        };
        SkippedConstruct::in_document(
            format!("{what} with value {name:?} ({reason}; the default theme is used)"),
            location,
        )
    }
}

/// A theme a section names, and its report, with the fonts it brings added
/// to `catalog`, which is taken and given back rather than copied; nothing
/// where there is no such theme, which planning reports with the section.
fn section_theme(
    name: &str,
    places: &Places,
    shelf: &mut Shelf<'_>,
    fonts: &mut Fonts<'_>,
    catalog: &mut FontCatalog,
) -> Result<Option<(Theme, Vec<SkippedConstruct>)>, DomainError> {
    let (origin, dir) = Origin::find(name, places.themes_dir.as_deref());
    let asker = format!("section theme {name:?}");
    let found = match library::load(&origin, dir.as_deref(), shelf, &asker) {
        Ok(found) => found,
        Err(library::Failure::Missing(_)) => return Ok(None),
        Err(failure) => {
            let reason = failure.reason()?;
            return Err(invalid(name, &reason));
        }
    };
    let added = fonts
        .add(
            std::mem::take(catalog),
            &found.settings,
            name,
            &places.font_dirs(found.dir.as_deref()),
        )
        .map_err(|unadded| unadded.into_error(name))?;
    // A section with a theme of its own has the page of that theme, and not
    // the one the document asks for.
    *catalog = catalog::with_places_named(added, &found.settings);
    let (theme, refused) = asked::theme(&found.settings, name, &ThemeRequest::default())?;
    Ok(Some((theme, refused)))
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

    use adocpdf_domain::ports::NoThemeFiles;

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
            .load(&ThemeRequest::default(), &NoThemeFiles)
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
            page_size: Some(Asked {
                value: "A5".to_owned(),
                location: SourceLocation::new(2, 1),
            }),
            ..ThemeRequest::default()
        };
        let asked = ShippedThemes::new()
            .load(&request, &NoThemeFiles)
            .unwrap()
            .themes;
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

    /// No theme file, however it is written, makes the loader panic or hang:
    /// it is read from the project, and often written by somebody else.
    mod properties {
        use std::path::Path;

        use proptest::prelude::*;

        use super::*;

        /// Every file has the same text: the document's theme, what it
        /// extends, and the theme of a section.
        struct Same(String);

        impl ThemeFiles for Same {
            fn read(&self, _path: &Path, _limit: u64) -> Result<Vec<u8>, DomainError> {
                Ok(self.0.clone().into_bytes())
            }
        }

        /// Lines a theme file is made of: keys at several depths, values of
        /// every kind the language has, and the characters YAML gives meaning.
        fn line() -> impl Strategy<Value = String> {
            let key = prop_oneof![
                Just("base".to_owned()),
                Just("font".to_owned()),
                Just("catalog".to_owned()),
                Just("extends".to_owned()),
                Just("heading".to_owned()),
                Just("page".to_owned()),
                "[a-z_-]{1,12}",
            ];
            let value = prop_oneof![
                Just(String::new()),
                Just("default".to_owned()),
                Just("./fuzz-theme.yml".to_owned()),
                Just("$base-font-size * 2.6".to_owned()),
                Just("floor($base_font_size / 0)".to_owned()),
                Just("[1in, 0.5cm, 10%, 2vw]".to_owned()),
                Just("#333".to_owned()),
                Just("[0, 50, 100, 0]".to_owned()),
                Just("&a [x, *a]".to_owned()),
                Just("*a".to_owned()),
                Just("!important".to_owned()),
                "[ -~]{0,24}",
            ];
            ("[ ]{0,6}", key, prop::bool::ANY, value).prop_map(|(indent, key, dash, value)| {
                format!("{indent}{}{key}: {value}", if dash { "- " } else { "" })
            })
        }

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(256))]

            #[test]
            fn any_theme_file_is_loaded_or_refused(lines in prop::collection::vec(line(), 0..24)) {
                let request = ThemeRequest {
                    command_line: Some("fuzz-theme.yml".to_owned()),
                    sections: vec!["fuzz".to_owned()],
                    ..ThemeRequest::default()
                };

                drop(ShippedThemes::new().load(&request, &Same(lines.join("\n"))));
            }

            #[test]
            fn any_text_at_all_is_loaded_or_refused(text in "\\PC{0,400}") {
                let request = ThemeRequest {
                    command_line: Some("fuzz-theme.yml".to_owned()),
                    ..ThemeRequest::default()
                };

                drop(ShippedThemes::new().load(&request, &Same(text)));
            }
        }
    }
}
#[cfg(test)]
mod published {
    use std::collections::BTreeMap;

    use crate::keys;
    use crate::model::{self, Page};
    use crate::reader::Reader;

    /// What `docs/theming.md` says of each key.
    fn page() -> BTreeMap<String, String> {
        include_str!("../../../docs/theming.md")
            .lines()
            .filter_map(|line| {
                let rest = line.strip_prefix("| `")?;
                let (key, rest) = rest.split_once("` |")?;
                Some((
                    key.to_owned(),
                    rest.trim().trim_end_matches('|').trim().to_owned(),
                ))
            })
            .collect()
    }

    #[test]
    fn the_page_names_every_key_the_reference_reads_once() {
        let page = page();
        let listed: Vec<&str> = include_str!("../reference/keys.txt").lines().collect();

        let missing: Vec<&&str> = listed
            .iter()
            .filter(|key| !page.contains_key(**key))
            .collect();
        assert!(missing.is_empty(), "not on the page: {missing:?}");
        assert_eq!(
            page.len(),
            listed.len(),
            "a key on the page the reference does not read"
        );
    }

    #[test]
    fn the_page_calls_honoured_exactly_the_keys_that_take_effect() {
        let settings = crate::library::settings("default").unwrap();
        let reader = Reader::new(&settings);
        model::theme(&reader, &Page::default()).unwrap();
        let (_, asked) = reader.finish();

        let wrong: Vec<(String, String)> = page()
            .into_iter()
            .filter(|(key, status)| (status == "honoured") != keys::takes_effect(key, &asked))
            .collect();

        assert!(wrong.is_empty(), "the page is wrong about: {wrong:#?}");
    }
}
