//! The settings a document's header makes for itself, over its theme's.
//!
//! Asciidoctor PDF has attributes for some of them and only theme keys for the
//! rest, so those go by the theme key's name with hyphens in it.

use std::fmt::Display;

use adocpdf_core::document::InlineText;
use adocpdf_core::settings::{AuthorTemplate, Contact, Setting, StartAt, TitlePage};
use adocpdf_domain::error::SourceLocation;
use adocpdf_domain::ports::{Asked, ThemeRequest};
use asciidoc_parser::document::{Attribute, Header, InterpretedValue};

use crate::attributes::{Attributes, name_of};
use crate::inline::map_plain_text;

/// Something a header asked for that cannot be given, and the attribute it
/// asked with.
pub(crate) struct Refusal {
    pub(crate) construct: String,
    pub(crate) name: &'static str,
}

/// The theme keys that are also attributes here, in the order they are read: a
/// template for one kind of author after the one for all of them.
const KEYS: [(&str, Key); 10] = [
    ("title-page-authors-content", Key::Template(&EVERY_CONTACT)),
    (
        "title-page-authors-content-name-only",
        Key::Template(&[Contact::Unknown]),
    ),
    (
        "title-page-authors-content-with-email",
        Key::Template(&[Contact::Email]),
    ),
    (
        "title-page-authors-content-with-url",
        Key::Template(&[Contact::Url]),
    ),
    (
        "title-page-authors-delimiter",
        Key::Text(Setting::AuthorsDelimiter),
    ),
    (
        "title-page-authors-display",
        Key::Display(Setting::AuthorsShown),
    ),
    (
        "title-page-revision-delimiter",
        Key::Text(Setting::RevisionDelimiter),
    ),
    (
        "title-page-revision-display",
        Key::Display(Setting::RevisionShown),
    ),
    (
        "page-numbering-start-at",
        Key::Place(Setting::PagesCountedFrom),
    ),
    ("running-content-start-at", Key::Place(Setting::FooterFrom)),
];

const EVERY_CONTACT: [Contact; 3] = [Contact::Unknown, Contact::Email, Contact::Url];

/// What a key's value is, and the setting it makes.
#[derive(Clone, Copy)]
enum Key {
    Template(&'static [Contact]),
    Text(fn(InlineText) -> Setting),
    Display(fn(bool) -> Setting),
    Place(fn(StartAt) -> Setting),
}

impl Key {
    /// The settings `value` makes, or why it makes none.
    fn read(self, value: &str) -> Result<Vec<Setting>, String> {
        // An attribute's value is kept as it is written, references and all.
        let text = map_plain_text(value).text;
        match self {
            Self::Template(contacts) => {
                let template = AuthorTemplate::parse(&text.plain_text()).map_err(reason)?;
                Ok(contacts
                    .iter()
                    .map(|contact| Setting::AuthorTemplate(*contact, template.clone()))
                    .collect())
            }
            Self::Text(setting) => Ok(vec![setting(with_last_space(text, value))]),
            Self::Display(setting) => match value {
                "block" => Ok(vec![setting(true)]),
                "none" => Ok(vec![setting(false)]),
                _ => Err("expected block or none".to_owned()),
            },
            Self::Place(setting) => Ok(vec![setting(StartAt::parse(value).map_err(reason)?)]),
        }
    }
}

/// `text` with the space `value` ends in, which reading it as the end of a
/// line drops. A delimiter is never at the end of one.
fn with_last_space(text: InlineText, value: &str) -> InlineText {
    if value.ends_with("&#32;") {
        InlineText::new(format!("{} ", text.plain_text()))
    } else {
        text
    }
}

fn reason(error: impl Display) -> String {
    error.to_string()
}

/// Reads every setting a header makes, and what it asks for in vain.
pub(crate) fn read(header: &Attributes, book: bool) -> (Vec<Setting>, Vec<Refusal>) {
    let mut settings = Vec::new();
    let mut refused = Vec::new();

    match header.get("title-page") {
        // The attribute has no value that turns one off. The theme key has
        // this one.
        Some("false") => settings.push(Setting::TitlePage(TitlePage::Never)),
        Some(_) => settings.push(Setting::TitlePage(TitlePage::Always)),
        None if !header.is_unset("title-page") => {}
        None if book => refused.push(Refusal {
            construct: r#"attribute "title-page" unset in a book"#.to_owned(),
            name: "title-page",
        }),
        None => settings.push(Setting::TitlePage(TitlePage::ForBooks)),
    }

    for (name, key) in KEYS {
        // Unset, it leaves the choice to the theme.
        let Some(value) = header.get(name) else {
            continue;
        };
        match key.read(value) {
            Ok(made) => settings.extend(made),
            Err(reason) => refused.push(Refusal {
                construct: format!("attribute {name:?} with value {value:?} ({reason})"),
                name,
            }),
        }
    }

    (settings, refused)
}

/// What the header asks of the document's theme, where `location` says where an
/// attribute stands.
pub(crate) fn of_the_theme(
    header: &Attributes,
    location: impl Fn(&str) -> SourceLocation,
) -> ThemeRequest {
    let asked = |name| {
        header.get(name).map(|value| Asked {
            value: value.to_owned(),
            location: location(name),
        })
    };
    ThemeRequest {
        page_size: asked("pdf-page-size"),
        page_layout: asked("pdf-page-layout"),
        page_margin: asked("pdf-page-margin"),
        text_alignment: asked("text-align"),
        theme: asked("pdf-theme"),
        themes_dir: asked("pdf-themesdir"),
        fonts_dir: asked("pdf-fontsdir"),
        media: asked("media"),
        language: asked("lang"),
        ..ThemeRequest::default()
    }
}

/// The attributes in whose value the theme puts the document's directory in
/// the place of `{docdir}`.
pub(crate) const WITH_DOCDIR: [&str; 3] = ["pdf-fontsdir", "pdf-theme", "pdf-themesdir"];

/// Whether the document shows a footer, if it says.
///
/// The page number is all there is in one, so leaving out either leaves out
/// both.
pub(crate) fn shows_footer(attributes: &Attributes) -> Option<bool> {
    if attributes.is_set("nofooter") || attributes.is_unset("pagenums") {
        return Some(false);
    }
    attributes.is_unset("nofooter").then_some(true)
}

/// The attributes that mean nothing after the header, beside those of
/// [`KEYS`]: what they decide is decided by then.
const SETTLED: [&str; 17] = [
    "doctype",
    "notitle",
    "pdf-fontsdir",
    "pdf-page-layout",
    "pdf-page-margin",
    "pdf-page-size",
    "pdf-theme",
    "pdf-themesdir",
    "preface-title",
    "showtitle",
    "text-align",
    "title-page",
    "toc",
    "toc2",
    "toc-placement",
    "toc-position",
    "toclevels",
];

/// Whether the attribute called `name` is read in the header and nowhere else.
pub(crate) fn is_settled_by_the_header(name: &str) -> bool {
    SETTLED.contains(&name) || KEYS.iter().any(|(key, _)| *key == name)
}

/// What Asciidoctor PDF takes an attribute for, about the pages, the outline or
/// the theme, and nothing here does.
///
/// `media` picks the theme where the document names none. `print` does
/// nothing more there but print the address of a link after its text, and
/// links are reported each on its own; `prepress` does more, and is
/// reported saying what (see [`PREPRESS`]).
const UNHONOURED: [&str; 8] = [
    "back-cover-image",
    "front-cover-image",
    "hyphens",
    "media",
    "outline",
    "outline-title",
    "outlinelevels",
    "pdf-folio-placement",
];

/// How the names of more of them begin: those that are theme keys here, and
/// those there is a family of.
const UNHONOURED_FAMILIES: [&str; 7] = [
    "page-background-",
    "page-foreground-",
    "page-numbering-",
    "pdf-page-",
    "running-content-",
    "title-logo-",
    "title-page-",
];

/// What of `:media: prepress` is not done.
const PREPRESS: &str = "attribute \"media\" with value \"prepress\" (no blank page is added so \
                        that a chapter begins on a right-hand page, and pages do not alternate \
                        their inner and outer margins)";

/// What to report of an attribute that asks for something nothing here acts
/// on, or nothing where it asks for nothing of the kind.
pub(crate) fn unhonoured(entry: &Attribute<'_>) -> Option<String> {
    if !goes_unhonoured(entry) {
        return None;
    }
    let name = name_of(entry);
    Some(match entry.value() {
        InterpretedValue::Value(value) if name == "media" && value == "prepress" => {
            PREPRESS.to_owned()
        }
        _ => format!("attribute {name:?}"),
    })
}

/// Whether an attribute asks for something that nothing here acts on.
fn goes_unhonoured(entry: &Attribute<'_>) -> bool {
    let name = name_of(entry);
    let asked = match entry.value() {
        InterpretedValue::Unset => false,
        // What Asciidoctor PDF does when nobody asks, and what is done here
        // of print.
        InterpretedValue::Value(value) => {
            !(name == "media" && matches!(value.as_str(), "screen" | "print"))
        }
        InterpretedValue::Set => true,
    };
    asked
        && !is_settled_by_the_header(&name)
        && (UNHONOURED.contains(&name.as_str())
            || UNHONOURED_FAMILIES
                .iter()
                .any(|family| name.starts_with(family)))
}

/// Whether `header` says its title is not to be shown. It has two attributes
/// to say it with, each the other's opposite, and the last one counts.
pub(crate) fn hides_title(header: &Header<'_>) -> bool {
    header
        .attributes()
        .rev()
        .find_map(|entry| {
            let unset = matches!(entry.value(), InterpretedValue::Unset);
            match name_of(entry).as_str() {
                "notitle" => Some(!unset),
                "showtitle" => Some(unset),
                _ => None,
            }
        })
        .unwrap_or(false)
}
