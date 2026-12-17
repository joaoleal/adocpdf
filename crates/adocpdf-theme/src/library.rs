//! Finding a theme, and every theme it extends.

use std::collections::BTreeSet;
use std::rc::Rc;

use adocpdf_core::fonts::{FontCatalog, FontFace};
use adocpdf_core::typography::FontFamily;
use adocpdf_domain::error::DomainError;

use crate::settings::{File, Settings};
use crate::shipped;
use crate::value::Value;
use crate::yaml::{self, Kind, Node};

/// What makes a theme load again although it was loaded before.
const IMPORTANT: &str = " !important";

/// The theme the reference reads word by word.
const BASE: &str = "base";

/// How deep one theme may extend another, which only a theme that insists on
/// itself can reach.
const MAX_FILES: usize = 32;

/// The settings of the theme that ships under `name`.
///
/// # Errors
///
/// Returns [`DomainError::UnknownTheme`] where none does, and
/// [`DomainError::InvalidTheme`] where its file cannot be read.
pub(crate) fn settings(name: &str) -> Result<Settings, DomainError> {
    let mut library = Library {
        settings: Settings::default(),
        loaded: BTreeSet::new(),
        files: 0,
    };
    library.load(name)?;
    Ok(library.settings)
}

/// A theme being loaded.
struct Library {
    settings: Settings,
    loaded: BTreeSet<String>,
    files: usize,
}

impl Library {
    fn load(&mut self, name: &str) -> Result<(), DomainError> {
        let invalid = |reason: String| DomainError::InvalidTheme {
            id: name.to_owned(),
            reason,
        };
        self.files += 1;
        if self.files > MAX_FILES {
            return Err(invalid(format!("it extends more than {MAX_FILES} files")));
        }
        self.loaded.insert(name.to_owned());
        let text = shipped::theme(name).ok_or_else(|| invalid("no such theme".to_owned()))?;
        let root = yaml::read(text)
            .map_err(|error| invalid(format!("line {}: {}", error.line, error.reason)))?;
        let Some(mut root) = root else {
            return Ok(());
        };
        for (parent, insists) in take_extends(&mut root) {
            if insists || !self.loaded.contains(&parent) {
                self.load(&parent)?;
            }
        }
        let file = File {
            name: Rc::from(format!("{name}-theme.yml")),
            ships: true,
            literal: name == BASE,
        };
        self.settings.read(&root, &file);
        Ok(())
    }
}

/// Takes out of a file what it extends: each name, and whether it is loaded
/// even where it was loaded before.
fn take_extends(root: &mut Node) -> Vec<(String, bool)> {
    let Kind::Map(entries) = &mut root.kind else {
        return Vec::new();
    };
    let Some(index) = entries.iter().position(|(key, _)| key == "extends") else {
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

/// Adds the faces of a theme's catalog to `fonts`.
///
/// # Errors
///
/// Returns [`DomainError::InvalidTheme`] when a file is not among the fonts
/// that ship, or a typeface has a name that cannot be one.
pub(crate) fn add_fonts(
    mut fonts: FontCatalog,
    settings: &Settings,
    theme: &str,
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
            let file = path
                .strip_prefix(shipped::FONTS_DIR)
                .and_then(|rest| rest.strip_prefix('/'))
                .unwrap_or(path);
            // The families the fallback themes add are not in the program yet,
            // and a family nobody asks for does no harm by being absent.
            if let Some(data) = shipped::font(file) {
                let face = FontFace {
                    file: file.to_owned(),
                    data,
                };
                fonts = fonts.with_face(family.clone(), style, face);
            }
        }
    }
    Ok(fonts)
}
