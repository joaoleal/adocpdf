//! Finding the faces a theme's font catalog names.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use adocpdf_core::fonts::{FontCatalog, FontData, FontFace};
use adocpdf_core::style::FontStyle;
use adocpdf_core::typography::FontFamily;
use adocpdf_domain::error::DomainError;
use adocpdf_domain::ports::ThemeFiles;

use crate::settings::Settings;
use crate::shipped;
use crate::value::Value;

/// How large one font file may be.
pub(crate) const FONT_LIMIT: u64 = 32 << 20;

/// How many bytes of fonts all themes together may read.
pub(crate) const TOTAL_LIMIT: u64 = 128 << 20;

/// A place fonts are looked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum FontDir {
    /// The fonts that ship, which a catalog calls `GEM_FONTS_DIR`.
    Shipped,
    /// A directory of an author's.
    Authored(PathBuf),
}

impl FontDir {
    fn written(&self) -> String {
        match self {
            Self::Shipped => shipped::FONTS_DIR.to_owned(),
            // The directory a path relative to nothing is in.
            Self::Authored(path) if path.as_os_str().is_empty() => ".".to_owned(),
            Self::Authored(path) => path.display().to_string(),
        }
    }
}

/// The places `pdf-fontsdir` names, split as the reference splits them: on a
/// semicolon or a comma, an empty one or `GEM_FONTS_DIR` meaning the fonts
/// that ship. `place` makes an author's directory a path.
pub(crate) fn dirs_named(written: &str, place: impl Fn(&str) -> PathBuf) -> Vec<FontDir> {
    written
        .split([';', ','])
        .map(|dir| {
            if dir.is_empty() || dir == shipped::FONTS_DIR {
                FontDir::Shipped
            } else {
                FontDir::Authored(place(dir))
            }
        })
        .collect()
}

/// Where the fonts of a theme in `theme_dir` are, where the document says
/// nothing: beside the theme, then among those that ship.
pub(crate) fn dirs_of(theme_dir: Option<&Path>) -> Vec<FontDir> {
    theme_dir.map_or_else(
        || vec![FontDir::Shipped],
        |dir| vec![FontDir::Authored(dir.to_path_buf()), FontDir::Shipped],
    )
}

/// `fonts`, with where `settings` name each family it does not have, so that
/// text set in one can be refused saying where. A stand-in and a typeface
/// every PDF reader has are not missing.
pub(crate) fn with_places_named(mut fonts: FontCatalog, settings: &Settings) -> FontCatalog {
    for (key, setting) in settings.iter() {
        if !key.ends_with("font_family") {
            continue;
        }
        let Some(family) = crate::reader::family(&setting.value) else {
            continue;
        };
        let known = fonts.has_family(&family)
            || shipped::STAND_INS
                .iter()
                .any(|(name, _)| *name == family.as_str())
            || crate::reader::BUILT_IN.contains(&family.as_str());
        if !known {
            let place = format!(
                "{key} at {} line {}",
                setting.place.file, setting.place.line
            );
            fonts = fonts.with_place_named(family, place);
        }
    }
    fonts
}

/// `fonts` with the stand-ins for Helvetica, Times and Courier, for each of
/// them it has no faces for of its own: a catalog that gives one of these
/// names files wins.
pub(crate) fn with_stand_ins(mut fonts: FontCatalog) -> FontCatalog {
    for (name, file) in shipped::STAND_INS {
        let Ok(family) = FontFamily::new(name) else {
            continue;
        };
        if fonts.has_family(&family) {
            continue;
        }
        for style in FontStyle::ALL {
            let file = format!("{file}-{}.ttf", style_word(style));
            if let Some(data) = shipped::font(&file) {
                fonts = fonts.with_face(family.clone(), style, FontFace { file, data });
            }
        }
    }
    fonts
}

/// What a font's file name calls `style`.
const fn style_word(style: FontStyle) -> &'static str {
    match style {
        FontStyle::Normal => "regular",
        FontStyle::Bold => "bold",
        FontStyle::Italic => "italic",
        FontStyle::BoldItalic => "bold_italic",
    }
}

/// The families `settings` falls back on that `fonts` has, set as its
/// fallbacks, and the names of those it does not have.
pub(crate) fn with_fallbacks(
    fonts: FontCatalog,
    settings: &Settings,
) -> (FontCatalog, Vec<String>) {
    let (had, missing): (Vec<_>, Vec<_>) = settings
        .fallbacks
        .iter()
        .partition(|name| FontFamily::new(name).is_ok_and(|family| fonts.has_family(&family)));
    let families = had
        .into_iter()
        .filter_map(|name| FontFamily::new(name).ok())
        .collect();
    (
        fonts.with_fallbacks(families),
        missing.into_iter().cloned().collect(),
    )
}

/// Reads fonts, counting what it read against the limit for all of them.
pub(crate) struct Fonts<'a> {
    files: &'a dyn ThemeFiles,
    read: BTreeMap<PathBuf, FontData>,
    total: u64,
}

impl<'a> Fonts<'a> {
    pub(crate) fn new(files: &'a dyn ThemeFiles) -> Self {
        Self {
            files,
            read: BTreeMap::new(),
            total: 0,
        }
    }

    /// Adds the faces of the catalog of `settings`, the theme called
    /// `theme`, looked for in `dirs`, to `fonts`.
    ///
    /// # Errors
    ///
    /// Returns [`DomainError::InvalidTheme`] where a file is in none of the
    /// places or a typeface has a name that cannot be one, and the errors of
    /// [`ThemeFiles::read`] other than a missing file.
    pub(crate) fn add(
        &mut self,
        mut fonts: FontCatalog,
        settings: &Settings,
        theme: &str,
        dirs: &[FontDir],
    ) -> Result<FontCatalog, DomainError> {
        let invalid = |reason: String| DomainError::InvalidTheme {
            id: theme.to_owned(),
            reason,
        };
        for (name, faces) in &settings.catalog {
            let family = FontFamily::new(name).map_err(|error| invalid(error.to_string()))?;
            for (style, path) in faces {
                let Some(style) = crate::reader::style(&Value::Text(style.clone())) else {
                    continue;
                };
                let found = self.find(path, dirs).map_err(|error| {
                    let asker = format!("the font catalog of theme {theme} for {name} {style}");
                    match error {
                        // Not the input: a font, and its theme is at fault.
                        DomainError::InputUnreadable { path, reason } => invalid(format!(
                            "font file {path}, which {asker} names, cannot be read: {reason}"
                        )),
                        other => crate::library::asked_by(other, &asker),
                    }
                })?;
                let Some((file, data)) = found else {
                    if path.starts_with(shipped::FONTS_DIR) {
                        // A family the fallback themes add that this build
                        // leaves out: the theme says so in its report.
                        continue;
                    }
                    let places: Vec<String> = dirs.iter().map(FontDir::written).collect();
                    return Err(invalid(if Path::new(path).is_absolute() {
                        format!("{path} not found")
                    } else {
                        format!("{path} not found in {}", places.join(" or "))
                    }));
                };
                fonts = fonts.with_face(family.clone(), style, FontFace { file, data });
            }
        }
        Ok(fonts)
    }

    /// The face at `path`, from the first of `dirs` that has it.
    fn find(
        &mut self,
        path: &str,
        dirs: &[FontDir],
    ) -> Result<Option<(String, FontData)>, DomainError> {
        if let Some(rest) = path
            .strip_prefix(shipped::FONTS_DIR)
            .and_then(|rest| rest.strip_prefix(['/', '\\']))
        {
            return Ok(shipped::font(rest).map(|data| (rest.to_owned(), data)));
        }
        for dir in dirs {
            match dir {
                FontDir::Shipped => {
                    if let Some(data) = shipped::font(path) {
                        return Ok(Some((path.to_owned(), data)));
                    }
                }
                FontDir::Authored(dir) => {
                    let at = crate::library::normal(&dir.join(path));
                    if let Some(data) = self.read_at(&at)? {
                        return Ok(Some((at.display().to_string(), data)));
                    }
                }
            }
        }
        Ok(None)
    }

    /// The bytes at `at`, read once however many faces name them.
    fn read_at(&mut self, at: &Path) -> Result<Option<FontData>, DomainError> {
        if let Some(data) = self.read.get(at) {
            return Ok(Some(data.clone()));
        }
        let left = TOTAL_LIMIT.saturating_sub(self.total);
        let bytes = match self.files.read(at, FONT_LIMIT.min(left)) {
            Ok(bytes) => bytes,
            Err(DomainError::InputNotFound { .. }) => return Ok(None),
            Err(DomainError::TooLarge { path, .. }) if left < FONT_LIMIT => {
                return Err(DomainError::TooLarge {
                    path: format!("{path}, with the fonts read before it,"),
                    limit: TOTAL_LIMIT,
                });
            }
            Err(other) => return Err(other),
        };
        self.total += u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let data = FontData::new(bytes);
        self.read.insert(at.to_path_buf(), data.clone());
        Ok(Some(data))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;
    use crate::settings::File;
    use crate::yaml;

    /// Font files by where they are, counting the reads.
    struct Files(BTreeMap<PathBuf, Vec<u8>>, Cell<usize>);

    impl ThemeFiles for Files {
        fn read(&self, path: &Path, limit: u64) -> Result<Vec<u8>, DomainError> {
            self.1.set(self.1.get() + 1);
            let bytes = self.0.get(path).ok_or_else(|| DomainError::InputNotFound {
                path: path.display().to_string(),
            })?;
            if bytes.len() as u64 > limit {
                return Err(DomainError::TooLarge {
                    path: path.display().to_string(),
                    limit,
                });
            }
            Ok(bytes.clone())
        }
    }

    fn files(entries: &[(&str, usize)]) -> Files {
        Files(
            entries
                .iter()
                .map(|(path, size)| (PathBuf::from(path), vec![7; *size]))
                .collect(),
            Cell::new(0),
        )
    }

    fn catalog(text: &str) -> Settings {
        let mut settings = Settings::default();
        let file = File {
            name: std::rc::Rc::from("me.yml"),
            ships: false,
            literal: false,
        };
        settings
            .read(
                &yaml::read(text).unwrap().unwrap(),
                &file,
                &mut crate::budget::Budget::default(),
            )
            .unwrap();
        settings
    }

    fn family(name: &str) -> FontFamily {
        FontFamily::new(name).unwrap()
    }

    #[test]
    fn a_directory_relative_to_nothing_is_written_as_the_current_one() {
        assert_eq!(FontDir::Authored(PathBuf::new()).written(), ".");
        assert_eq!(FontDir::Authored(PathBuf::from("fonts")).written(), "fonts");
        assert_eq!(FontDir::Shipped.written(), shipped::FONTS_DIR);
    }

    #[test]
    fn a_face_is_taken_from_the_first_place_that_has_it_and_read_once() {
        let files = files(&[("fonts/brand.ttf", 3), ("themes/brand.ttf", 5)]);
        let dirs = dirs_named("fonts;GEM_FONTS_DIR", |dir| PathBuf::from(dir));
        let settings = catalog("font:\n  catalog:\n    Brand: brand.ttf\n");

        let fonts = Fonts::new(&files)
            .add(FontCatalog::new(), &settings, "me", &dirs)
            .unwrap();

        let face = fonts.face(&family("Brand"), FontStyle::BoldItalic).unwrap();
        assert_eq!(face.file, "fonts/brand.ttf");
        assert_eq!(face.data.as_ref().len(), 3);
        assert_eq!(files.1.get(), 1, "four styles, one file");
    }

    #[test]
    fn a_font_that_ships_is_found_by_its_name_or_its_directory() {
        let files = files(&[]);
        let settings = catalog(
            "font:\n  catalog:\n    A: notoserif-regular-subset.ttf\n    \
             B: GEM_FONTS_DIR/mplus1mn-regular-subset.ttf\n",
        );

        let fonts = Fonts::new(&files)
            .add(
                FontCatalog::new(),
                &settings,
                "me",
                &dirs_of(Some(Path::new("t"))),
            )
            .unwrap();

        assert!(fonts.has_family(&family("A")) && fonts.has_family(&family("B")));
    }

    #[test]
    fn a_face_nowhere_names_the_file_and_the_places() {
        let files = files(&[]);
        let settings = catalog("font:\n  catalog:\n    Brand:\n      bold: b.ttf\n");

        let error = Fonts::new(&files)
            .add(
                FontCatalog::new(),
                &settings,
                "me",
                &dirs_of(Some(Path::new("t"))),
            )
            .unwrap_err();

        assert_eq!(
            error.to_string(),
            "theme me is invalid: b.ttf not found in t or GEM_FONTS_DIR"
        );
    }

    #[test]
    fn fonts_over_the_limit_stop() {
        let files = files(&[("t/big.ttf", usize::try_from(FONT_LIMIT).unwrap() + 1)]);
        let settings = catalog("font:\n  catalog:\n    Brand: big.ttf\n");

        let error = Fonts::new(&files)
            .add(
                FontCatalog::new(),
                &settings,
                "me",
                &dirs_of(Some(Path::new("t"))),
            )
            .unwrap_err();

        assert!(matches!(error, DomainError::TooLarge { .. }), "{error}");
    }

    #[test]
    fn all_fonts_together_have_a_limit() {
        let files = files(&[("t/a.ttf", 2)]);
        let mut fonts = Fonts::new(&files);
        fonts.total = TOTAL_LIMIT - 1;
        let settings = catalog("font:\n  catalog:\n    A: a.ttf\n");

        let error = fonts
            .add(
                FontCatalog::new(),
                &settings,
                "me",
                &dirs_of(Some(Path::new("t"))),
            )
            .unwrap_err();

        assert_eq!(
            error,
            DomainError::TooLarge {
                path: "t/a.ttf, with the fonts read before it,".to_owned(),
                limit: TOTAL_LIMIT,
            }
        );
    }
}
