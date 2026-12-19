//! Finding a theme, and every theme it extends.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;

use adocpdf_domain::error::DomainError;
use adocpdf_domain::limits::{RAISE, ThemeLimits, raise};
use adocpdf_domain::ports::ThemeFiles;

use crate::budget::{Budget, Spent};
use crate::settings::{File, Settings};
use crate::shipped;
use crate::value::Value;
use crate::yaml::{self, Kind, Node};

/// What makes a theme load again although it was loaded before.
const IMPORTANT: &str = " !important";

/// The theme the reference reads word by word.
const BASE: &str = "base";

/// Where a theme is.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Origin {
    /// One that ships, by its name.
    Shipped(String),
    /// An author's file, by its path as written.
    Authored(PathBuf),
}

impl Origin {
    /// The theme called `name`, looked for as Asciidoctor PDF looks for it: a
    /// name ending in `.yml` is a file in `dir`, or as written where there is
    /// none; any other is `NAME-theme.yml` in `dir`, or a theme that ships.
    /// What comes back with it is the directory of the themes it extends.
    pub(crate) fn find(name: &str, dir: Option<&Path>) -> (Self, Option<PathBuf>) {
        if names_a_file(name) {
            dir.map_or_else(
                || {
                    let path = normal(Path::new(name));
                    let parent = path.parent().map(Path::to_path_buf);
                    (Self::Authored(path), parent)
                },
                |dir| {
                    (
                        Self::Authored(normal(&dir.join(name))),
                        Some(dir.to_path_buf()),
                    )
                },
            )
        } else {
            dir.map_or_else(
                || (Self::Shipped(name.to_owned()), None),
                |dir| {
                    let path = normal(&dir.join(format!("{name}-theme.yml")));
                    (Self::Authored(path), Some(dir.to_path_buf()))
                },
            )
        }
    }

    /// How a reader would name it.
    pub(crate) fn file_name(&self) -> String {
        match self {
            Self::Shipped(name) => format!("{name}-theme.yml"),
            Self::Authored(path) => path.display().to_string(),
        }
    }
}

/// A theme that was found and read.
#[derive(Debug)]
pub(crate) struct Found {
    /// Everything it says.
    pub(crate) settings: Settings,
    /// Its directory, where its fonts are looked for: none for one that ships.
    pub(crate) dir: Option<PathBuf>,
}

/// Why a theme could not be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Failure {
    /// Something no theme may do, which stops the render: a file outside the
    /// project root, or one over a limit.
    Stop(DomainError),
    /// The theme is not there, naming where it was looked for.
    Missing(String),
    /// The theme is broken, or something it extends is missing or broken: why,
    /// naming the file.
    Unusable(String),
    /// The theme takes the render past one of its limits: why, naming the
    /// file and the limit. Its theme is replaced, and the render goes on.
    Over(String),
}

impl Failure {
    /// Why the theme cannot be had, where it is not a reason to stop.
    pub(crate) fn reason(self) -> Result<String, DomainError> {
        match self {
            Self::Stop(error) => Err(error),
            Self::Missing(reason) | Self::Unusable(reason) | Self::Over(reason) => Ok(reason),
        }
    }
}

/// The settings of the theme that ships under `name`.
///
/// # Errors
///
/// Returns [`DomainError::InvalidTheme`] where no such theme ships or its file
/// cannot be read.
#[cfg(test)]
pub(crate) fn settings(name: &str) -> Result<Settings, DomainError> {
    load(
        &Origin::Shipped(name.to_owned()),
        None,
        &mut Shelf::new(
            &adocpdf_domain::ports::NoThemeFiles,
            &ThemeLimits::default(),
        ),
        "a test",
    )
    .map(|found| found.settings)
    .map_err(|failure| DomainError::InvalidTheme {
        id: name.to_owned(),
        reason: failure.reason().unwrap_or_else(|error| error.to_string()),
    })
}

/// The files of the themes of one render: each read and parsed once,
/// whatever extends it and however many themes name it, and what the render
/// has applied of them, within its limits: how large one file may be
/// (`theme-file-size`), how many files one theme may be made of
/// (`theme-files`), and how many times, and how much text, the render may
/// apply, counting every theme of its sections (`theme-applications` and
/// `theme-text`).
pub(crate) struct Shelf<'a> {
    files: &'a dyn ThemeFiles,
    limits: ThemeLimits,
    read: BTreeMap<Origin, Result<Rc<Parsed>, Failure>>,
    applied: usize,
    bytes: u64,
    /// The work its themes have done.
    budget: Budget,
}

/// A theme file, read.
struct Parsed {
    /// What it says, without what it extends.
    root: Option<Node>,
    /// What it extends: each name, and whether it is loaded even where it was
    /// loaded before.
    extends: Vec<(String, bool)>,
    file: File,
    /// The directory the themes it extends with `./` are in.
    own_dir: Option<PathBuf>,
    /// How much text it is.
    size: u64,
}

impl<'a> Shelf<'a> {
    /// A shelf with nothing on it, whose authors' files are in `files`.
    pub(crate) fn new(files: &'a dyn ThemeFiles, limits: &ThemeLimits) -> Self {
        Self {
            files,
            limits: *limits,
            read: BTreeMap::new(),
            applied: 0,
            bytes: 0,
            budget: Budget::new(limits),
        }
    }

    /// Counts nothing applied so far: what a theme that will not be used
    /// applied, and the work it did.
    pub(crate) fn forget_applied(&mut self) {
        self.applied = 0;
        self.bytes = 0;
        self.budget = Budget::new(&self.limits);
    }

    /// The file at `origin`, read and parsed the first time it is asked for.
    fn take(&mut self, origin: &Origin, name: &str) -> Result<Rc<Parsed>, Failure> {
        if let Some(known) = self.read.get(origin) {
            return known.clone();
        }
        let parsed = self.parse(origin, name).map(Rc::new);
        self.read.insert(origin.clone(), parsed.clone());
        parsed
    }

    fn parse(&self, origin: &Origin, name: &str) -> Result<Parsed, Failure> {
        let (text, file, own_dir) = text(self.files, origin, name, self.limits.file_size)?;
        let root = yaml::read_within(&text, &self.limits).map_err(|error| {
            let reason = format!("{name} line {}: {}", error.line, error.reason);
            if error.reason.contains(RAISE) {
                Failure::Over(reason)
            } else {
                Failure::Unusable(reason)
            }
        })?;
        let mut root = root;
        let extends = root.as_mut().map(take_extends).unwrap_or_default();
        Ok(Parsed {
            root,
            extends,
            file,
            own_dir,
            size: u64::try_from(text.len()).unwrap_or(u64::MAX),
        })
    }

    /// Counts `parsed`, called `name`, as applied once more.
    fn apply(&mut self, parsed: &Parsed, name: &str) -> Result<(), Failure> {
        self.applied += 1;
        self.bytes = self.bytes.saturating_add(parsed.size);
        if self.applied > self.limits.applications {
            return Err(Failure::Over(format!(
                "{name} makes the theme files this document applies more than {}; {}",
                self.limits.applications,
                raise("theme-applications")
            )));
        }
        if self.bytes > self.limits.text {
            return Err(Failure::Over(format!(
                "{name} makes the theme text this document applies more than {} bytes; {}",
                self.limits.text,
                raise("theme-text")
            )));
        }
        Ok(())
    }
}

/// The theme at `origin`, and every theme it extends, taking its files from
/// `shelf`. `dir` is where the themes it extends by name are.
///
/// # Errors
///
/// Returns [`Failure::Stop`] for a file that may not be read,
/// [`Failure::Unusable`] for one that is missing or broken, and
/// [`Failure::Over`] for one that takes the render past a limit.
pub(crate) fn load(
    origin: &Origin,
    dir: Option<&Path>,
    shelf: &mut Shelf<'_>,
    asker: &str,
) -> Result<Found, Failure> {
    let mut library = Library {
        shelf,
        settings: Settings::default(),
        loaded: BTreeSet::new(),
        count: 0,
    };
    let authored = matches!(origin, Origin::Authored(_));
    if authored {
        library
            .settings
            .begin_with("base_font_size", Value::Number(12.0));
    }
    library.load(origin, dir, asker)?;
    let mut settings = library.settings;
    if authored {
        begin_as_an_author_does(&mut settings);
    }
    let dir = match origin {
        Origin::Shipped(_) => None,
        Origin::Authored(_) => dir.map(Path::to_path_buf),
    };
    Ok(Found { settings, dir })
}

/// What Asciidoctor PDF gives a theme of an author's that its files leave
/// out, after reading them.
fn begin_as_an_author_does(settings: &mut Settings) {
    let text = |value: &str| Value::Text(value.to_owned());
    settings.begin_with("base_text_align", text("left"));
    settings.begin_with("base_line_height", Value::Number(1.0));
    settings.begin_with(
        "base_font_color",
        Value::Text("000000".to_owned()).into_color(),
    );
    let code = settings
        .get("codespan_font_family")
        .map_or_else(|| text("Courier"), |setting| setting.value.clone());
    settings.begin_with("code_font_family", code.clone());
    settings.begin_with("conum_font_family", code);
    if let Some(heading) = settings
        .get("heading_font_family")
        .map(|it| it.value.clone())
    {
        settings.begin_with("abstract_title_font_family", heading.clone());
        settings.begin_with("sidebar_title_font_family", heading);
    }
}

/// A theme being loaded.
struct Library<'a, 'b> {
    shelf: &'a mut Shelf<'b>,
    settings: Settings,
    loaded: BTreeSet<Origin>,
    count: usize,
}

impl Library<'_, '_> {
    /// Loads the theme at `origin`, which `asker` named, and those it extends.
    fn load(&mut self, origin: &Origin, dir: Option<&Path>, asker: &str) -> Result<(), Failure> {
        let name = origin.file_name();
        self.count += 1;
        let most = self.shelf.limits.files_per_theme;
        if self.count > most {
            return Err(Failure::Over(format!(
                "{name} makes the theme more than {most} files; {}",
                raise("theme-files")
            )));
        }
        self.loaded.insert(origin.clone());
        let parsed = self
            .shelf
            .take(origin, &name)
            .map_err(|failure| match failure {
                Failure::Stop(error) => Failure::Stop(asked_by(error, asker)),
                other => other,
            })?;
        self.shelf.apply(&parsed, &name)?;
        for (parent, insists) in &parsed.extends {
            let (parent, parent_dir) = if parent == BASE || shipped::theme(parent).is_some() {
                (Origin::Shipped(parent.clone()), None)
            } else if parent.starts_with("./") {
                Origin::find(
                    parent,
                    Some(parsed.own_dir.as_deref().unwrap_or_else(|| Path::new(""))),
                )
            } else {
                Origin::find(parent, dir)
            };
            if *insists || !self.loaded.contains(&parent) {
                self.load(
                    &parent,
                    parent_dir.as_deref(),
                    &format!("extends in {name}"),
                )
                .map_err(|failure| match failure {
                    Failure::Missing(reason) => {
                        Failure::Unusable(format!("{reason}, which {name} extends"))
                    }
                    other => other,
                })?;
            }
        }
        if let Some(root) = &parsed.root {
            self.settings
                .read(root, &parsed.file, &mut self.shelf.budget)
                .map_err(|spent| spent_on(&name, &spent))?;
        }
        Ok(())
    }
}

/// Why the file `name` cannot be applied, where applying it passed a limit
/// of the render's budget.
fn spent_on(name: &str, spent: &Spent) -> Failure {
    Failure::Over(format!(
        "{name} line {}: applying it takes the themes of this document past {} {}; {}",
        spent.line,
        spent.limit,
        spent.what,
        raise(spent.name)
    ))
}

/// The text of the file `origin` names, what to call it, and the directory
/// the themes it extends with `./` are in.
fn text(
    files: &dyn ThemeFiles,
    origin: &Origin,
    name: &str,
    largest: u64,
) -> Result<(String, File, Option<PathBuf>), Failure> {
    Ok(match origin {
        Origin::Shipped(shipped_name) => {
            let text = shipped::theme(shipped_name).ok_or_else(|| {
                Failure::Missing(format!("no theme called {shipped_name:?} ships"))
            })?;
            let file = File {
                name: Rc::from(name),
                ships: true,
                literal: shipped_name == BASE,
            };
            (text.to_owned(), file, None)
        }
        Origin::Authored(path) => {
            let bytes = files
                .read(path, largest)
                .map_err(|error| failure(name, error))?;
            let text = String::from_utf8(bytes)
                .map_err(|_| Failure::Unusable(format!("{name} is not UTF-8 text")))?;
            let file = File {
                name: Rc::from(name),
                ships: false,
                literal: false,
            };
            let own_dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
            (quote_colours(&text), file, Some(own_dir))
        }
    })
}

/// What a failure to read the file `name` means for its theme.
fn failure(name: &str, error: DomainError) -> Failure {
    match error {
        DomainError::InputNotFound { .. } => Failure::Missing(format!("{name} does not exist")),
        DomainError::InputUnreadable { reason, .. } => {
            Failure::Unusable(format!("{name} cannot be read: {reason}"))
        }
        // A file past the size of one is past a limit of the theme, like the
        // others: the theme is replaced, and the render goes on.
        DomainError::TooLarge { limit, .. } => Failure::Over(format!(
            "{name} is larger than {limit} bytes; {}",
            raise("theme-file-size")
        )),
        other => Failure::Stop(other),
    }
}

/// `error`, saying who asked for the path where it is one outside the root:
/// the path alone does not tell an author which line to change.
pub(crate) fn asked_by(error: DomainError, asker: &str) -> DomainError {
    match error {
        DomainError::PathOutsideRoot { requested, root } => DomainError::PathOutsideRoot {
            requested: format!("{requested}, which {asker} names,"),
            root,
        },
        other => other,
    }
}

/// Whether a theme's name is a file's: one whose extension is `yml`, as
/// written, since Asciidoctor PDF compares the ending without folding case.
pub(crate) fn names_a_file(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|extension| extension == "yml")
}

/// `path` without the steps that go nowhere: `.`, and a directory followed by
/// `..`. Two ways of writing one file are then one file, as they are to the
/// reference, which makes them absolute.
pub(crate) fn normal(path: &Path) -> PathBuf {
    let mut parts: Vec<Component<'_>> = Vec::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir if matches!(parts.last(), Some(Component::Normal(_))) => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.iter().collect()
}

/// Takes out of a file what it extends: each name, and whether it is loaded
/// even where it was loaded before.
fn take_extends(root: &mut Node) -> Vec<(String, bool)> {
    let Kind::Map(entries) = Rc::make_mut(&mut root.kind) else {
        return Vec::new();
    };
    let Some(index) = entries.iter().position(|(key, _)| &**key == "extends") else {
        return Vec::new();
    };
    let names = match entries.remove(index).1.to_value() {
        Value::List(names) => names,
        Value::Null => Vec::new(),
        one => vec![one],
    };
    names
        .iter()
        .map(|name| {
            let name = name.to_text();
            name.strip_suffix(IMPORTANT)
                .map_or_else(|| (name.clone(), false), |name| (name.to_owned(), true))
        })
        .collect()
}

/// An author's file with each bare colour quoted, line by line, as the
/// reference quotes it before YAML can read `000000` as a number or `#333` as
/// a comment.
pub(crate) fn quote_colours(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut quoted = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let (body, end) = line
            .strip_suffix('\n')
            .map_or((line, ""), |body| (body, "\n"));
        quoted.push_str(&quote_colour(body).unwrap_or_else(|| body.to_owned()));
        quoted.push_str(end);
    }
    quoted
}

/// One line with its colour quoted, where it is a key and a colour and
/// nothing else, by the reference's `HexColorEntryRx`:
/// `^(?<k> *\p{Graph}+): +(?!null$)(?<q>["']?)(?<h>#)?(?<v>\h{3,6})\k<q> *(?:#.*)?$`.
fn quote_colour(line: &str) -> Option<String> {
    let indent = line.len() - line.trim_start_matches(' ').len();
    let rest = line.get(indent..)?;
    let gap = rest.find(char::is_whitespace)?;
    let key = rest.get(..gap)?.strip_suffix(':')?;
    if key.is_empty() || key.chars().any(char::is_control) {
        return None;
    }
    let after = rest.get(gap..)?;
    let value = after.trim_start_matches(' ');
    if value.len() == after.len() || value == "null" {
        return None;
    }
    let quote = value
        .chars()
        .next()
        .filter(|first| matches!(first, '"' | '\''));
    let value = quote.map_or(value, |quote| &value[quote.len_utf8()..]);
    let hash = value.starts_with('#');
    let value = value.strip_prefix('#').unwrap_or(value);
    let digits = value.len()
        - value
            .trim_start_matches(|letter: char| letter.is_ascii_hexdigit())
            .len();
    if !(3..=6).contains(&digits) {
        return None;
    }
    let (hex, tail) = value.split_at(digits);
    let tail = match quote {
        Some(quote) => tail.strip_prefix(quote)?,
        None => tail,
    };
    let tail = tail.trim_start_matches(' ');
    if !(tail.is_empty() || tail.starts_with('#')) {
        return None;
    }
    let key = &line[..indent + key.len()];
    Some(if hash || key.ends_with("color") {
        format!("{key}: '{hex}'")
    } else {
        format!("{key}: {hex}")
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fmt::Write as _;

    use super::*;

    /// Theme files by where they are, and what was read, in order.
    #[derive(Default)]
    struct Files {
        files: BTreeMap<PathBuf, String>,
        reads: std::cell::RefCell<Vec<PathBuf>>,
    }

    impl Files {
        fn with(mut self, path: &str, text: &str) -> Self {
            self.files.insert(PathBuf::from(path), text.to_owned());
            self
        }
    }

    impl ThemeFiles for Files {
        fn read(&self, path: &Path, limit: u64) -> Result<Vec<u8>, DomainError> {
            self.reads.borrow_mut().push(path.to_path_buf());
            if path.starts_with("/outside") {
                return Err(DomainError::PathOutsideRoot {
                    requested: path.display().to_string(),
                    root: "/project".to_owned(),
                });
            }
            let text = self
                .files
                .get(path)
                .ok_or_else(|| DomainError::InputNotFound {
                    path: path.display().to_string(),
                })?;
            if text.len() as u64 > limit {
                return Err(DomainError::TooLarge {
                    path: path.display().to_string(),
                    limit,
                });
            }
            Ok(text.clone().into_bytes())
        }
    }

    fn found(files: &Files, name: &str, dir: Option<&str>) -> Result<Found, Failure> {
        let dir = dir.map(PathBuf::from);
        let (origin, dir) = Origin::find(name, dir.as_deref());
        load(
            &origin,
            dir.as_deref(),
            &mut Shelf::new(files, &ThemeLimits::default()),
            "a test",
        )
    }

    fn number(found: &Found, key: &str) -> Option<f64> {
        match found.settings.value(key)? {
            Value::Number(number) => Some(*number),
            _ => None,
        }
    }

    #[test]
    fn a_name_is_a_file_in_the_themes_directory_and_a_yml_is_a_path() {
        let (origin, dir) = Origin::find("brand", Some(Path::new("themes")));
        assert_eq!(
            origin,
            Origin::Authored(PathBuf::from("themes/brand-theme.yml"))
        );
        assert_eq!(dir, Some(PathBuf::from("themes")));
        let (origin, dir) = Origin::find("./sub/brand.yml", None);
        assert_eq!(origin, Origin::Authored(PathBuf::from("sub/brand.yml")));
        assert_eq!(dir, Some(PathBuf::from("sub")));
        assert_eq!(
            Origin::find("default", None).0,
            Origin::Shipped("default".to_owned())
        );
    }

    #[test]
    fn a_chain_is_read_from_the_far_end_and_each_file_wins_over_the_one_it_extends() {
        let files = Files::default()
            .with(
                "t/b-theme.yml",
                "extends: ./a-theme.yml\nbase: {font-size: 9}\n",
            )
            .with(
                "t/a-theme.yml",
                "extends: default\nbase: {font-size: 8, line-height: 2}\n",
            );

        let found = found(&files, "b", Some("t")).unwrap();

        assert_eq!(number(&found, "base_font_size"), Some(9.0));
        assert_eq!(number(&found, "base_line_height"), Some(2.0));
        assert_eq!(
            number(&found, "heading_h1_font_size"),
            Some(27.0),
            "from default"
        );
        assert_eq!(found.dir, Some(PathBuf::from("t")));
    }

    #[test]
    fn two_files_that_extend_each_other_are_each_read_once() {
        let files = Files::default()
            .with("a.yml", "extends: ./b.yml\nx: 1\n")
            .with("b.yml", "extends: ./a.yml\ny: 2\n");

        let found = found(&files, "a.yml", None).unwrap();

        assert_eq!(number(&found, "y"), Some(2.0));
        assert_eq!(files.reads.borrow().len(), 2);
    }

    #[test]
    fn what_is_important_is_read_again() {
        let files = Files::default()
            .with("a.yml", "extends: [./b.yml, ./c.yml, ./b.yml !important]\n")
            .with("b.yml", "x: 1\n")
            .with("c.yml", "x: 2\n");

        let found = found(&files, "a.yml", None).unwrap();

        assert_eq!(number(&found, "x"), Some(1.0));
        assert_eq!(files.reads.borrow().len(), 3, "applied again, read once");
    }

    /// `t.yml`, which insists on `a.yml` 31 times: 32 files applied.
    fn insisting(files: Files) -> Files {
        let again = vec!["'./a.yml !important'"; 31].join(", ");
        files
            .with("t.yml", &format!("extends: [{again}]\n"))
            .with("a.yml", "x: 1\n")
    }

    #[test]
    fn a_file_insisted_on_again_and_again_is_read_once() {
        let files = insisting(Files::default());

        let found = found(&files, "t.yml", None).unwrap();

        assert_eq!(number(&found, "x"), Some(1.0));
        assert_eq!(files.reads.borrow().len(), 2, "{:?}", files.reads.borrow());
    }

    #[test]
    fn themes_on_one_shelf_read_each_file_once() {
        let files = Files::default()
            .with("one.yml", "extends: ./common.yml\n")
            .with("two.yml", "extends: ./common.yml\n")
            .with("common.yml", "x: 1\n");
        let mut shelf = Shelf::new(&files, &ThemeLimits::default());

        for name in ["one.yml", "two.yml", "one.yml"] {
            let (origin, dir) = Origin::find(name, None);
            load(&origin, dir.as_deref(), &mut shelf, "a test").unwrap();
        }

        assert_eq!(files.reads.borrow().len(), 3, "{:?}", files.reads.borrow());
    }

    /// Loads `name` on `shelf` `times` times, and says why the last failed.
    fn last_failure(files: &Files, name: &str, times: usize) -> Option<String> {
        let mut shelf = Shelf::new(files, &ThemeLimits::default());
        let (origin, dir) = Origin::find(name, None);
        let mut last = None;
        for _ in 0..times {
            last = load(&origin, dir.as_deref(), &mut shelf, "a test").err();
        }
        last.map(|failure| failure.reason().unwrap())
    }

    #[test]
    fn a_render_applies_at_most_256_theme_files() {
        let files = insisting(Files::default());

        assert_eq!(last_failure(&files, "t.yml", 8), None);
        let reason = last_failure(&files, "t.yml", 9).unwrap();
        assert!(reason.contains("more than 256"), "{reason}");
        assert!(
            reason.contains("t.yml") || reason.contains("a.yml"),
            "{reason}"
        );
    }

    #[test]
    fn a_render_applies_at_most_8_mib_of_theme_text() {
        let comment = format!("# {}\n", "x".repeat(999_000));
        let files = Files::default().with("big.yml", &comment);

        assert_eq!(last_failure(&files, "big.yml", 8), None);
        let reason = last_failure(&files, "big.yml", 9).unwrap();
        assert!(reason.contains("big.yml"), "{reason}");
        assert!(reason.contains("more than 8388608 bytes"), "{reason}");
        assert_eq!(files.reads.borrow().len(), 1 + 1, "one read per shelf");
    }

    /// The work of loading `name` from `files`: values, terms and bytes.
    fn work(files: &Files, name: &str, dir: Option<&str>) -> (usize, usize, usize) {
        let dir = dir.map(PathBuf::from);
        let (origin, dir) = Origin::find(name, dir.as_deref());
        let mut shelf = Shelf::new(files, &ThemeLimits::default());
        load(&origin, dir.as_deref(), &mut shelf, "a test").unwrap();
        shelf.budget.done()
    }

    #[test]
    fn every_theme_that_ships_does_under_a_hundredth_of_the_work_a_render_may() {
        let files = Files::default();
        for name in shipped::theme_names() {
            let (values, terms, bytes) = work(&files, name, None);

            assert!(
                values * 100 < ThemeLimits::default().values,
                "{name}: {values}"
            );
            assert!(
                terms * 100 < ThemeLimits::default().terms,
                "{name}: {terms}"
            );
            assert!(
                bytes * 100 < ThemeLimits::default().stored,
                "{name}: {bytes}"
            );
        }
    }

    /// Why `t.yml`, which insists on `a.yml` five times, cannot be had.
    fn insisting_five_times_on(a: &str) -> String {
        let again = ["'./a.yml !important'"; 5].join(", ");
        let files = Files::default()
            .with("t.yml", &format!("extends: [{again}]\n"))
            .with("a.yml", a);
        let started = std::time::Instant::now();
        let reason = found(&files, "t.yml", None).unwrap_err().reason().unwrap();
        assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
        reason
    }

    /// A map of 300 keys of `value`, named `times` times from the next line
    /// on.
    fn repeated(value: &str, times: usize) -> String {
        let keys: Vec<String> = (0..300).map(|key| format!("k{key}: {value}")).collect();
        let mut text = format!("m: &m {{{}}}\n", keys.join(", "));
        for repeat in 0..times {
            let _ = writeln!(text, "x{repeat}: *m");
        }
        text
    }

    #[test]
    fn a_render_applies_at_most_200000_values() {
        let reason = insisting_five_times_on(&repeated("1", 160));

        assert!(
            reason.starts_with("a.yml line ")
                && reason.ends_with("past 200000 values applied; raise the limit theme-values"),
            "{reason}"
        );
    }

    #[test]
    fn a_render_works_out_at_most_200000_terms() {
        let mut text = "v: 1\n".to_owned();
        for key in 0..1_000 {
            let terms = vec!["$v"; 100].join(" + ");
            let _ = writeln!(text, "k{key}: {terms} + {key}");
        }

        let reason = insisting_five_times_on(&text);

        assert!(
            reason.ends_with("past 200000 terms worked out; raise the limit theme-terms"),
            "{reason}"
        );
    }

    #[test]
    fn a_render_stores_at_most_16_mib_of_keys_and_values() {
        let text = format!("e: &e '{}'\n{}", "y".repeat(1_000), repeated("*e", 12));

        let reason = insisting_five_times_on(&text);

        assert!(
            reason
                .ends_with("past 16777216 bytes of keys and values; raise the limit theme-stored"),
            "{reason}"
        );
    }

    #[test]
    fn a_theme_that_insists_on_itself_ends_at_the_limit() {
        let files = Files::default().with("a.yml", "extends: ./a.yml !important\n");

        let Err(Failure::Over(reason)) = found(&files, "a.yml", None) else {
            panic!("a theme without end is past a limit");
        };

        assert!(
            reason.ends_with("more than 32 files; raise the limit theme-files"),
            "{reason}"
        );
    }

    #[test]
    fn a_name_that_ships_is_the_shipped_theme_even_beside_a_file_of_it() {
        let files = Files::default()
            .with("t/me-theme.yml", "extends: default-sans\n")
            .with("t/default-sans-theme.yml", "base: {font-size: 99}\n");

        let found = found(&files, "me", Some("t")).unwrap();

        assert_eq!(number(&found, "base_font_size"), Some(10.5));
        assert_eq!(files.reads.borrow().len(), 1);
    }

    #[test]
    fn what_cannot_be_found_or_read_names_the_file_and_what_asked_for_it() {
        let files = Files::default()
            .with("t/me-theme.yml", "extends: gone\n")
            .with("broken.yml", "a: [1\n");

        let missing = found(&files, "me", Some("t")).unwrap_err();
        assert_eq!(
            missing,
            Failure::Unusable(
                "t/gone-theme.yml does not exist, which t/me-theme.yml extends".to_owned()
            )
        );
        let Failure::Unusable(broken) = found(&files, "broken.yml", None).unwrap_err() else {
            panic!("broken YAML is unusable");
        };
        assert!(broken.starts_with("broken.yml line "), "{broken}");
    }

    #[test]
    fn a_file_outside_the_root_stops() {
        let files = Files::default().with("me.yml", "extends: /outside/x.yml\n");

        assert!(matches!(
            found(&files, "me.yml", None),
            Err(Failure::Stop(DomainError::PathOutsideRoot { .. }))
        ));
    }

    #[test]
    fn a_file_too_large_is_past_a_limit_of_its_theme() {
        let files = Files::default().with("big.yml", &"a: 1\n".repeat(300_000));

        assert_eq!(
            found(&files, "big.yml", None).unwrap_err(),
            Failure::Over(
                "big.yml is larger than 1048576 bytes; raise the limit theme-file-size".to_owned()
            )
        );
    }

    #[test]
    fn a_theme_that_extends_nothing_begins_where_the_reference_begins() {
        let files = Files::default().with("me.yml", "heading: {font-family: Times-Roman}\n");

        let found = found(&files, "me.yml", None).unwrap();
        let text = |key| found.settings.value(key).map(Value::to_text);

        assert_eq!(number(&found, "base_font_size"), Some(12.0));
        assert_eq!(number(&found, "base_line_height"), Some(1.0));
        assert_eq!(text("base_text_align").as_deref(), Some("left"));
        assert_eq!(text("code_font_family").as_deref(), Some("Courier"));
        assert_eq!(
            text("sidebar_title_font_family").as_deref(),
            Some("Times-Roman")
        );
        assert_eq!(number(&found, "heading_h1_font_size"), None);
    }

    #[test]
    fn colours_are_quoted_as_the_reference_quotes_them() {
        for (line, expected) in [
            ("font-color: 000000", "font-color: '000000'"),
            ("  font_color: #333 # grey", "  font_color: '333'"),
            ("background-color: \"1e1e10\"", "background-color: '1e1e10'"),
            ("size: #abc", "size: 'abc'"),
            ("size: 123", "size: 123"),
            ("size: '123'", "size: 123"),
            ("font-color: null", "font-color: null"),
            ("font-color: 1234567", "font-color: 1234567"),
            ("font-color: 12", "font-color: 12"),
            ("font-color: '123\"", "font-color: '123\""),
            ("a b: 123", "a b: 123"),
            ("font-color:\t123", "font-color:\t123"),
        ] {
            assert_eq!(quote_colours(line), expected, "{line}");
        }
        assert_eq!(
            quote_colours("a: 1\r\nb_color: fff\r\n"),
            "a: 1\nb_color: 'fff'\n"
        );
    }

    #[test]
    fn steps_that_go_nowhere_are_left_out_of_a_path() {
        assert_eq!(
            normal(Path::new("t/./a/../b.yml")),
            PathBuf::from("t/b.yml")
        );
        assert_eq!(normal(Path::new("../b.yml")), PathBuf::from("../b.yml"));
        assert_eq!(normal(Path::new("/x/../b.yml")), PathBuf::from("/b.yml"));
    }
}
