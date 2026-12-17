//! A document's attributes at one point in it.
//!
//! The parser answers questions about a document's attributes with what they
//! are at its end, and most are read long before that: the header settles the
//! doctype and the table of contents, and a heading is numbered by what holds
//! where it stands. So the entries are followed here, in order.

use std::collections::BTreeMap;

use asciidoc_parser::document::{Attribute, Header, InterpretedValue, RevisionLine, TocMode};
use asciidoc_parser::parser::ModificationContext;
use asciidoc_parser::{HasSpan, Parser};

/// The attributes a document has mentioned so far. Names differing only in
/// case are one name.
#[derive(Debug, Clone, Default)]
pub(crate) struct Attributes(BTreeMap<String, Option<String>>);

impl Attributes {
    /// What the header leaves behind, its revision line included.
    pub(crate) fn of_header(header: &Header<'_>) -> Self {
        let mut attributes = Self::default();
        let mut revision = header.revision_line();

        for entry in header.attributes() {
            // The line and the entries say the same things, and the later of
            // the two is the one that counts.
            if let Some(line) =
                revision.take_if(|line| line.span().byte_offset() < entry.span().byte_offset())
            {
                attributes.read_revision(line);
            }
            attributes.read(entry);
        }
        if let Some(line) = revision {
            attributes.read_revision(line);
        }
        if let Some(separator) = separator_above_title(header) {
            attributes
                .0
                .entry("title-separator".to_owned())
                .or_insert_with(|| Some(separator.to_owned()));
        }
        attributes
    }

    /// Takes in one attribute entry.
    pub(crate) fn read(&mut self, entry: &Attribute<'_>) {
        let value = match entry.value() {
            InterpretedValue::Value(value) => Some(value.clone()),
            InterpretedValue::Set => Some(String::new()),
            InterpretedValue::Unset => None,
        };
        self.0.insert(name_of(entry), value);
    }

    fn read_revision(&mut self, line: &RevisionLine<'_>) {
        for (name, value) in [
            ("revnumber", line.revnumber()),
            ("revdate", Some(line.revdate())),
            ("revremark", line.revremark()),
        ] {
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                self.0.insert(name.to_owned(), Some(value.to_owned()));
            }
        }
    }

    /// The attribute's value, which may be empty, if it is set.
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.0.get(name)?.as_deref()
    }

    /// The attribute's value, if it is set to something.
    pub(crate) fn value(&self, name: &str) -> Option<&str> {
        self.get(name).filter(|value| !value.is_empty())
    }

    /// The attribute's value, or `default` where the document never mentions
    /// it. One that is unset or left empty asks for nothing.
    pub(crate) fn value_or<'a>(&'a self, name: &str, default: &'a str) -> Option<&'a str> {
        if self.0.contains_key(name) {
            self.value(name)
        } else {
            Some(default)
        }
    }

    /// The deepest level whose sections show their numbers. What does not
    /// begin with a number counts as none, as it does for Asciidoctor.
    pub(crate) fn levels_numbered(&self) -> usize {
        self.get("sectnumlevels").map_or(3, |levels| {
            usize::try_from(leading_number(levels)).unwrap_or(0)
        })
    }

    /// Sets `parser` up with the attributes as they are.
    pub(crate) fn hand_over(&self, parser: Parser) -> Parser {
        let anywhere = ModificationContext::Anywhere;
        self.0
            .iter()
            .fold(parser, |parser, (name, value)| match value {
                Some(value) => parser.with_intrinsic_attribute(name, value, anywhere),
                None => parser.with_intrinsic_attribute_bool(name, false, anywhere),
            })
    }

    /// Whether the document sets the attribute, to anything or nothing.
    pub(crate) fn is_set(&self, name: &str) -> bool {
        self.get(name).is_some()
    }

    /// Whether the document unsets the attribute in so many words.
    pub(crate) fn is_unset(&self, name: &str) -> bool {
        matches!(self.0.get(name), Some(None))
    }

    /// Where the table of contents goes, by the rule the parser applies to
    /// the same attributes. It is at the top unless something says otherwise.
    ///
    /// A page has no column beside it, so a side column is at the top, as it
    /// is for Asciidoctor PDF.
    pub(crate) fn toc_mode(&self) -> TocMode {
        let toc = match (self.is_set("toc2"), self.get("toc")) {
            (true, _) => "left",
            (false, Some(toc)) => toc.trim(),
            (false, None) => return TocMode::Disabled,
        };
        let placement = if self.is_unset("toc-placement") {
            "macro"
        } else {
            self.get("toc-placement").map_or("auto", str::trim)
        };
        let position = if placement == "auto" {
            self.get("toc-position").map_or("", str::trim)
        } else {
            placement
        };

        match if position.is_empty() { toc } else { position } {
            "preamble" => TocMode::Preamble,
            "macro" => TocMode::Macro,
            _ => TocMode::Auto,
        }
    }
}

/// The separator named in an attribute list above the document's title, which
/// is another way to set the `title-separator` attribute.
///
/// The parser does not say there was one, so it is taken from what stands
/// between the two parts it divided the title into. It names the default
/// separator in vain, and one that is not in the title is not found.
fn separator_above_title<'a>(header: &'a Header<'_>) -> Option<&'a str> {
    let separator = header
        .title()?
        .strip_prefix(header.main_title()?)?
        .strip_suffix(header.subtitle()?)?
        .strip_suffix(' ')?;
    (separator != ":").then_some(separator)
}

/// The name an entry sets or unsets, in the one case it is compared in.
pub(crate) fn name_of(entry: &Attribute<'_>) -> String {
    entry.name().data().to_lowercase()
}

/// A number the way Asciidoctor reads one: the digits a value begins with, or
/// zero.
pub(crate) fn leading_number(value: &str) -> i64 {
    let value = value.trim_start();
    let digits = value.strip_prefix(['-', '+']).unwrap_or(value);
    let end = digits
        .find(|character: char| !character.is_ascii_digit())
        .unwrap_or(digits.len());
    let number = digits
        .get(..end)
        .filter(|digits| !digits.is_empty())
        .map_or(0, |digits| digits.parse().unwrap_or(i64::MAX));

    if value.starts_with('-') {
        -number
    } else {
        number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_the_digits_a_value_begins_with() {
        for (value, expected) in [
            ("3", 3),
            (" 2x", 2),
            ("+4", 4),
            ("-1", -1),
            ("abc", 0),
            ("", 0),
            ("99999999999999999999", i64::MAX),
        ] {
            assert_eq!(leading_number(value), expected, "{value:?}");
        }
    }
}
