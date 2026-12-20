//! Finding the faces a theme's font catalog names.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use adocpdf_core::fonts::{FontCatalog, FontData, FontFace};
use adocpdf_core::style::FontStyle;
use adocpdf_core::typography::FontFamily;
use adocpdf_domain::error::DomainError;
use adocpdf_domain::limits::{ThemeLimits, raise};
use adocpdf_domain::ports::ThemeFiles;
use adocpdf_domain::supplied_fonts::SuppliedFonts;

use crate::settings::Settings;
use crate::shipped;
use crate::value::Value;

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

/// Adds to `named` each stand-in a `*_font_family` key of `settings` names.
pub(crate) fn stand_ins_named(settings: &Settings, named: &mut BTreeSet<&'static str>) {
    for (key, setting) in settings.iter() {
        if !key.ends_with("font_family") {
            continue;
        }
        let Some(family) = crate::reader::family(&setting.value) else {
            continue;
        };
        if let Some((name, _)) = shipped::STAND_INS
            .iter()
            .find(|(name, _)| *name == family.as_str())
        {
            named.insert(name);
        }
    }
}

/// `fonts` with the stand-ins for Helvetica, Times and Courier, for each of
/// them `named` has and it has no faces for of its own: a catalog that gives
/// one of these names files wins. Each face is the one this build ships;
/// where it ships none, the one the host handed in; and where
/// there is none of those either, or it is refused, the face of the family
/// the default theme sets the same kind of text in. Each refusal and each
/// family set in another is said in the reports given back.
///
/// `shipped` gives the faces this build ships, so that a test can ask what a
/// build without them does.
pub(crate) fn with_stand_ins(
    mut fonts: FontCatalog,
    named: &BTreeSet<&'static str>,
    supplied: &SuppliedFonts,
    reads: &mut Fonts<'_>,
    shipped: &dyn Fn(&str) -> Option<FontData>,
) -> (FontCatalog, Vec<String>) {
    let mut reports = Vec::new();
    for (name, file) in shipped::STAND_INS {
        let Ok(family) = FontFamily::new(name) else {
            continue;
        };
        // A family no theme names sets no text: it is left out whatever the
        // build, so that a build that ships it and one handed it give the
        // engine the same fonts.
        if fonts.has_family(&family) || !named.contains(name) {
            continue;
        }
        let mut substituted = false;
        for style in FontStyle::ALL {
            let file = format!("{file}-{}.ttf", style_word(style));
            if let Some(data) = shipped(&file) {
                fonts = fonts.with_face(family.clone(), style, FontFace { file, data });
                continue;
            }
            let handed = supplied
                .face(&file)
                .map(|bytes| reads.supplied(&file, bytes));
            let data = match handed {
                Some(Ok(data)) => Some(data),
                Some(Err(reason)) => {
                    reports.push(format!("font file {file:?}, handed in, which {reason}"));
                    None
                }
                None => None,
            };
            if let Some(data) = data {
                fonts = fonts.with_face(family.clone(), style, FontFace { file, data });
            } else if let Some(face) = substitute(name, style) {
                substituted = true;
                fonts = fonts.with_face(family.clone(), style, face);
            }
        }
        if substituted {
            let instead = shipped::SUBSTITUTES
                .iter()
                .find_map(|(stand_in, written, _, _)| (*stand_in == name).then_some(*written))
                .unwrap_or_default();
            reports.push(format!(
                "font family {name:?}, which this build leaves out and was not handed in \
                 (it is set in {instead})"
            ));
        }
    }
    (fonts, reports)
}

/// The face of `style` of the family the default theme sets the same kind of
/// text in as the stand-in called `name`.
fn substitute(name: &str, style: FontStyle) -> Option<FontFace> {
    let (_, _, start, end) = shipped::SUBSTITUTES
        .iter()
        .find(|(stand_in, ..)| *stand_in == name)?;
    let file = format!("{start}-{}{end}.ttf", style_word(style));
    let data = shipped::font(&file)?;
    Some(FontFace { file, data })
}

/// Whether `bytes` begin as a TrueType or OpenType font does, with a table
/// directory that lies inside them and names the tables a font cannot do
/// without. Bytes a page could not fetch whole fail it.
pub(crate) fn looks_like_a_font(bytes: &[u8]) -> bool {
    let word = |at: usize| -> Option<u32> {
        let four: [u8; 4] = bytes.get(at..at.checked_add(4)?)?.try_into().ok()?;
        Some(u32::from_be_bytes(four))
    };
    let Some(version) = word(0) else {
        return false;
    };
    if !matches!(version, 0x0001_0000 | 0x4F54_544F | 0x7472_7565) {
        return false;
    }
    let Some(tables) = bytes
        .get(4..6)
        .and_then(|two| <[u8; 2]>::try_from(two).ok())
        .map(|two| usize::from(u16::from_be_bytes(two)))
    else {
        return false;
    };
    let mut found = BTreeSet::new();
    for index in 0..tables {
        let record = 12 + index * 16;
        let (Some(tag), Some(offset), Some(length)) =
            (word(record), word(record + 8), word(record + 12))
        else {
            return false;
        };
        let end = u64::from(offset) + u64::from(length);
        if end > u64::try_from(bytes.len()).unwrap_or(u64::MAX) {
            return false;
        }
        found.insert(tag.to_be_bytes());
    }
    [*b"cmap", *b"head", *b"hhea", *b"hmtx", *b"maxp"]
        .iter()
        .all(|tag| found.contains(tag))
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
/// fallbacks, the names of those it does not have, and how many it named
/// where that is more than `most`, `font-fallbacks`, of which the first are
/// kept. Each is named in every list of typefaces the document sets text in,
/// and every style of each is given to the engine.
pub(crate) fn with_fallbacks(
    fonts: FontCatalog,
    settings: &Settings,
    most: usize,
) -> (FontCatalog, Vec<String>, Option<usize>) {
    let mut named: Vec<&String> = Vec::new();
    for name in &settings.fallbacks {
        if !named.contains(&name) {
            named.push(name);
        }
    }
    let over = (named.len() > most).then_some(named.len());
    named.truncate(most);
    let (had, missing): (Vec<_>, Vec<_>) = named
        .into_iter()
        .partition(|name| FontFamily::new(name).is_ok_and(|family| fonts.has_family(&family)));
    let families = had
        .into_iter()
        .filter_map(|name| FontFamily::new(name).ok())
        .collect();
    (
        fonts.with_fallbacks(families),
        missing.into_iter().cloned().collect(),
        over,
    )
}

/// Why a catalog was not added.
#[derive(Debug)]
pub(crate) enum Unadded {
    /// It takes the render past a limit of fonts: what it passed. A document
    /// theme that does is reported and the default used, and a section's
    /// theme is replaced by the document's, as for the other limits of
    /// themes.
    Over(String),
    /// Anything else.
    Failed(DomainError),
}

impl From<DomainError> for Unadded {
    fn from(error: DomainError) -> Self {
        Self::Failed(error)
    }
}

impl Unadded {
    /// As an error of the theme called `theme`.
    pub(crate) fn into_error(self, theme: &str) -> DomainError {
        match self {
            Self::Over(reason) => DomainError::InvalidTheme {
                id: theme.to_owned(),
                reason,
            },
            Self::Failed(error) => error,
        }
    }
}

/// Reads fonts, counting what it read against the limits of a render: how
/// large one font file may be (`font-file-size`), how many bytes of fonts all
/// themes together may read (`font-total-size`), how many files
/// (`font-files`) and families (`font-families`) their catalogs may name,
/// counting a family each time a theme names it, and how many faces the
/// engine may need (`font-faces`).
pub(crate) struct Fonts<'a> {
    files: &'a dyn ThemeFiles,
    limits: ThemeLimits,
    read: BTreeMap<PathBuf, FontData>,
    total: u64,
    /// How many families the catalogs added so far name.
    families: usize,
    /// The families the themes so far set text in or fall back on.
    faced: BTreeSet<String>,
}

impl<'a> Fonts<'a> {
    pub(crate) fn new(files: &'a dyn ThemeFiles, limits: &ThemeLimits) -> Self {
        Self {
            files,
            limits: *limits,
            read: BTreeMap::new(),
            total: 0,
            families: 0,
            faced: BTreeSet::new(),
        }
    }

    /// Forgets what was read and counted, for a theme that is not used.
    pub(crate) fn forget(&mut self) {
        self.read.clear();
        self.total = 0;
        self.families = 0;
        self.faced.clear();
    }

    /// Counts the faces the theme `settings` describe may need: the four styles of each family a key sets text in or the
    /// theme falls back on, with those of the themes before it, and the last
    /// resort. The faces a document needs are some of these, so the renderer
    /// never needs more than are counted here.
    ///
    /// # Errors
    ///
    /// Returns [`Unadded::Over`] where they are more than `font-faces`.
    pub(crate) fn count_faces(&mut self, settings: &Settings) -> Result<(), Unadded> {
        let named = settings.iter().filter_map(|(key, setting)| {
            key.ends_with("font_family")
                .then(|| crate::reader::family(&setting.value))
                .flatten()
                .map(|family| family.as_str().to_owned())
        });
        self.faced.extend(named);
        self.faced.extend(settings.fallbacks.iter().cloned());
        let faces = self.faced.len().saturating_mul(4).saturating_add(1);
        if faces > self.limits.faces {
            return Err(Unadded::Over(format!(
                "its fonts take the faces this document may need to {faces}, past {}; {}",
                self.limits.faces,
                raise("font-faces")
            )));
        }
        Ok(())
    }

    /// Adds the faces of the catalog of `settings`, the theme called
    /// `theme`, looked for in `dirs`, to `fonts`.
    ///
    /// # Errors
    ///
    /// Returns [`Unadded::Over`] where the catalogs of the render pass
    /// [`MAX_FAMILIES`] families or [`MAX_FONT_FILES`] files, and otherwise
    /// [`DomainError::InvalidTheme`] where a file is in none of the places or
    /// a typeface has a name that cannot be one, and the errors of
    /// [`ThemeFiles::read`] other than a missing file.
    pub(crate) fn add(
        &mut self,
        mut fonts: FontCatalog,
        settings: &Settings,
        theme: &str,
        dirs: &[FontDir],
    ) -> Result<FontCatalog, Unadded> {
        let invalid = |reason: String| DomainError::InvalidTheme {
            id: theme.to_owned(),
            reason,
        };
        self.families = self.families.saturating_add(settings.catalog.len());
        if self.families > self.limits.families {
            return Err(Unadded::Over(format!(
                "its font catalog takes the families of this document past {}; {}",
                self.limits.families,
                raise("font-families")
            )));
        }
        for (name, faces) in &settings.catalog {
            let family = FontFamily::new(name).map_err(|error| invalid(error.to_string()))?;
            for (style, path) in faces {
                let Some(style) = crate::reader::style(&Value::Text(style.clone())) else {
                    continue;
                };
                let asker = format!("the font catalog of theme {theme} for {name} {style}");
                let found = self.find(path, dirs).map_err(|unadded| match unadded {
                    // Past a limit of the fonts, like the others: the theme is
                    // replaced, and the render goes on.
                    Unadded::Over(reason) => Unadded::Over(reason.replacen(
                        " is past",
                        &format!(", which {asker} names, is past"),
                        1,
                    )),
                    // Not the input: a font, and its theme is at fault.
                    Unadded::Failed(DomainError::InputUnreadable { path, reason }) => {
                        Unadded::Failed(invalid(format!(
                            "font file {path}, which {asker} names, cannot be read: {reason}"
                        )))
                    }
                    Unadded::Failed(other) => {
                        Unadded::Failed(crate::library::asked_by(other, &asker))
                    }
                })?;
                if self.read.len() > self.limits.files {
                    return Err(Unadded::Over(format!(
                        "{path}, which the font catalog of theme {theme} for {name} {style} \
                         names, takes the font files of this document past {}; {}",
                        self.limits.files,
                        raise("font-files")
                    )));
                }
                let Some((file, data)) = found else {
                    if path.starts_with(shipped::FONTS_DIR) {
                        // A family the fallback themes add that this build
                        // leaves out: the theme says so in its report.
                        continue;
                    }
                    let places: Vec<String> = dirs.iter().map(FontDir::written).collect();
                    return Err(Unadded::Failed(invalid(if Path::new(path).is_absolute() {
                        format!("{path} not found")
                    } else {
                        format!("{path} not found in {}", places.join(" or "))
                    })));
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
    ) -> Result<Option<(String, FontData)>, Unadded> {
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

    /// The face `name` the host handed in, counted against the limits of the
    /// fonts a theme reads; or why it is refused.
    pub(crate) fn supplied(&mut self, name: &str, bytes: &[u8]) -> Result<FontData, String> {
        let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let limits = self.limits;
        if size > limits.font_file_size {
            return Err(format!(
                "is larger than {} bytes; {}",
                limits.font_file_size,
                raise("font-file-size")
            ));
        }
        if self.total.saturating_add(size) > limits.font_total_size {
            return Err(format!(
                "takes the fonts of this document past {} bytes; {}",
                limits.font_total_size,
                raise("font-total-size")
            ));
        }
        if self.read.len() >= limits.files {
            return Err(format!(
                "takes the font files of this document past {}; {}",
                limits.files,
                raise("font-files")
            ));
        }
        if !looks_like_a_font(bytes) {
            return Err("is not a font".to_owned());
        }
        self.total += size;
        let data = FontData::new(bytes.to_vec());
        self.read
            .insert(PathBuf::from(format!("(handed in)/{name}")), data.clone());
        Ok(data)
    }

    /// The bytes at `at`, read once however many faces name them.
    ///
    /// # Errors
    ///
    /// Returns [`Unadded::Over`] for a file past `font-file-size`, or one
    /// that takes the fonts read past `font-total-size`, and the errors of
    /// [`ThemeFiles::read`] other than a missing file.
    fn read_at(&mut self, at: &Path) -> Result<Option<FontData>, Unadded> {
        if let Some(data) = self.read.get(at) {
            return Ok(Some(data.clone()));
        }
        let (largest, total) = (self.limits.font_file_size, self.limits.font_total_size);
        let left = total.saturating_sub(self.total);
        let bytes = match self.files.read(at, largest.min(left)) {
            Ok(bytes) => bytes,
            Err(DomainError::InputNotFound { .. }) => return Ok(None),
            Err(DomainError::TooLarge { path, .. }) if left < largest => {
                return Err(Unadded::Over(format!(
                    "font file {path} is past {total} bytes with the fonts read before it; {}",
                    raise("font-total-size")
                )));
            }
            Err(DomainError::TooLarge { path, limit }) => {
                return Err(Unadded::Over(format!(
                    "font file {path} is past {limit} bytes; {}",
                    raise("font-file-size")
                )));
            }
            Err(other) => return Err(Unadded::Failed(other)),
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

        let fonts = Fonts::new(&files, &ThemeLimits::default())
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

        let fonts = Fonts::new(&files, &ThemeLimits::default())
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

        let error = Fonts::new(&files, &ThemeLimits::default())
            .add(
                FontCatalog::new(),
                &settings,
                "me",
                &dirs_of(Some(Path::new("t"))),
            )
            .unwrap_err()
            .into_error("me");

        assert_eq!(
            error.to_string(),
            "theme me is invalid: b.ttf not found in t or GEM_FONTS_DIR"
        );
    }

    /// Why adding the catalog of `text`, its files in `t`, is refused within
    /// `limits`, with `before` bytes of fonts read already.
    fn over(files: &Files, text: &str, limits: &ThemeLimits, before: u64) -> String {
        let mut fonts = Fonts::new(files, limits);
        fonts.total = before;
        match fonts.add(
            FontCatalog::new(),
            &catalog(text),
            "me",
            &dirs_of(Some(Path::new("t"))),
        ) {
            Err(Unadded::Over(reason)) => reason,
            other => panic!("not over a limit: {other:?}"),
        }
    }

    #[test]
    fn a_font_over_its_size_takes_its_theme_past_a_limit() {
        let largest = ThemeLimits::default().font_file_size;
        let files = files(&[("t/big.ttf", usize::try_from(largest).unwrap() + 1)]);

        let reason = over(
            &files,
            "font:\n  catalog:\n    Brand: big.ttf\n",
            &ThemeLimits::default(),
            0,
        );

        assert_eq!(
            reason,
            format!(
                "font file t/big.ttf, which the font catalog of theme me for Brand bold names, \
                 is past {largest} bytes; raise the limit font-file-size"
            )
        );
    }

    #[test]
    fn all_fonts_together_have_a_limit() {
        let total = ThemeLimits::default().font_total_size;
        let files = files(&[("t/a.ttf", 2)]);

        let reason = over(
            &files,
            "font:\n  catalog:\n    A: a.ttf\n",
            &ThemeLimits::default(),
            total - 1,
        );

        assert_eq!(
            reason,
            format!(
                "font file t/a.ttf, which the font catalog of theme me for A bold names, is \
                 past {total} bytes with the fonts read before it; raise the limit \
                 font-total-size"
            )
        );
    }

    #[test]
    fn the_sizes_of_fonts_are_the_limits_they_are_given() {
        let files = files(&[("t/a.ttf", 10), ("t/b.ttf", 10)]);
        let text = "font:\n  catalog:\n    A: a.ttf\n    B: b.ttf\n";
        let fits = |limits: &ThemeLimits| {
            Fonts::new(&files, limits)
                .add(
                    FontCatalog::new(),
                    &catalog(text),
                    "me",
                    &dirs_of(Some(Path::new("t"))),
                )
                .is_ok()
        };

        let small = ThemeLimits {
            font_file_size: 9,
            ..ThemeLimits::default()
        };
        let little = ThemeLimits {
            font_total_size: 19,
            ..ThemeLimits::default()
        };
        assert!(!fits(&small));
        assert!(!fits(&little));
        assert!(fits(&ThemeLimits {
            font_file_size: 10,
            font_total_size: 20,
            ..ThemeLimits::default()
        }));
        assert!(over(&files, text, &small, 0).ends_with("raise the limit font-file-size"));
        assert!(over(&files, text, &little, 0).ends_with("raise the limit font-total-size"));
    }

    /// Adds the catalog of `text` to nothing, finding its files in `t`.
    fn added(files: &Files, text: &str) -> Result<FontCatalog, DomainError> {
        Fonts::new(files, &ThemeLimits::default())
            .add(
                FontCatalog::new(),
                &catalog(text),
                "me",
                &dirs_of(Some(Path::new("t"))),
            )
            .map_err(|unadded| unadded.into_error("me"))
    }

    #[test]
    fn the_catalogs_of_a_render_name_at_most_1024_families() {
        let files = files(&[("t/a.ttf", 2)]);
        let entries = |count: usize| {
            (0..count).fold("font:\n  catalog:\n".to_owned(), |text, number| {
                text + &format!("    F{number}: a.ttf\n")
            })
        };

        assert!(added(&files, &entries(1_024)).is_ok());
        let error = added(&files, &entries(1_025)).unwrap_err().to_string();
        assert!(error.contains("past 1024"), "{error}");
    }

    #[test]
    fn the_catalogs_of_a_render_name_at_most_256_font_files() {
        let names: Vec<String> = (0..257).map(|number| format!("t/f{number}.ttf")).collect();
        let entries: Vec<(&str, usize)> = names.iter().map(|name| (name.as_str(), 2)).collect();
        let files = files(&entries);
        let text = (0..257).fold("font:\n  catalog:\n".to_owned(), |text, number| {
            text + &format!("    F{number}: f{number}.ttf\n")
        });

        let error = added(&files, &text).unwrap_err().to_string();

        assert!(
            error.contains("font files of this document past 256"),
            "{error}"
        );
        assert_eq!(files.1.get(), 257, "one past the limit, and no more");
    }

    #[test]
    fn a_theme_falls_back_on_at_most_16_families_the_first_it_names() {
        let names: Vec<String> = (0..20).map(|number| format!("F{number}")).collect();
        let text = format!(
            "font:\n  catalog:\n{}  fallbacks: [{}, F0]\n",
            names.iter().fold(String::new(), |text, name| text
                + &format!("    {name}: a.ttf\n")),
            names.join(", ")
        );
        let files = files(&[("t/a.ttf", 2)]);
        let fonts = added(&files, &text).unwrap();

        let (fonts, missing, over) =
            with_fallbacks(fonts, &catalog(&text), ThemeLimits::default().fallbacks);

        assert_eq!(over, Some(20), "named twice is named once");
        assert!(missing.is_empty());
        let kept: Vec<&str> = fonts.fallbacks().iter().map(FontFamily::as_str).collect();
        assert_eq!(
            kept,
            names[..16].iter().map(String::as_str).collect::<Vec<_>>()
        );
    }
}
