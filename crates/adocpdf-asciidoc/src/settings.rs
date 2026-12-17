//! The settings a document's header makes for itself, over its theme's.
//!
//! Asciidoctor PDF has attributes for some of them and only theme keys for the
//! rest, so those go by the theme key's name with hyphens in it.

use std::fmt::Display;

use adocpdf_core::document::InlineText;
use adocpdf_core::settings::{AuthorTemplate, Contact, Setting, StartAt, TitlePage};
use asciidoc_parser::document::{Header, InterpretedValue};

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

    // The page number is all there is in a footer, so leaving out either
    // leaves out both.
    if header.is_set("nofooter") || header.is_unset("pagenums") {
        settings.push(Setting::FooterShown(false));
    } else if header.is_unset("nofooter") {
        settings.push(Setting::FooterShown(true));
    }

    (settings, refused)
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
