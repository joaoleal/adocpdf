//! What a document would cost to parse, judged from its lines before it is.
//!
//! The parser keeps every attribute reference it replaces as text, and its
//! memory grows with the attribute entries in the body (asciidoc-parser#1463),
//! so a short document can cost gigabytes before the mapper sees a block. Both
//! are bounded here from the lines alone. Every count is an upper bound: lines
//! under a conditional or in a verbatim block are counted as if they were read.

use std::collections::BTreeMap;

/// How many lines of a document may have the form of an attribute entry.
///
/// The parser's memory grows with the attributes defined times the entries
/// after a block: 2,000 take about 400 MB.
pub(crate) const MOST_ENTRIES: usize = 2_000;

/// How many bytes of text a document's attribute references may stand for at
/// most, judged before parsing. The parser holds about three bytes for each.
pub(crate) const MOST_REFERRED: usize = 16 << 20;

/// The longest value the parser gives an attribute in its secure mode, as
/// Asciidoctor does: `max-attribute-value-size`.
const LONGEST_VALUE: usize = 4_096;

/// The attributes the parser defines for characters, none longer than this.
const CHARACTER_ATTRIBUTES: [&str; 31] = [
    "amp",
    "apos",
    "asterisk",
    "backslash",
    "backtick",
    "blank",
    "brvbar",
    "caret",
    "cpp",
    "cxx",
    "deg",
    "empty",
    "endsb",
    "gt",
    "ldquo",
    "lsquo",
    "lt",
    "nbsp",
    "plus",
    "pp",
    "quot",
    "rdquo",
    "rsquo",
    "sp",
    "startsb",
    "tilde",
    "two-colons",
    "two-semicolons",
    "vbar",
    "wj",
    "zwsp",
];

/// The longest value of an attribute in [`CHARACTER_ATTRIBUTES`], with room.
const CHARACTER_VALUE: usize = 16;

/// Why a document costs too much to parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TooCostly {
    /// More lines than [`MOST_ENTRIES`] have the form of an attribute entry.
    Entries(usize),
    /// Its references could stand for more than [`MOST_REFERRED`] bytes.
    Referred,
}

/// Judges a document from its lines.
///
/// # Errors
///
/// [`TooCostly`] naming the first limit the document passes.
pub(crate) fn judge(source: &str) -> Result<(), TooCostly> {
    // Header attributes such as `doctitle` and `author` are as long as the
    // header line they come from, which the secure mode does not shorten.
    let header = source
        .lines()
        .take_while(|line| !line.trim().is_empty())
        .map(str::len)
        .max()
        .unwrap_or(0);
    let unknown = LONGEST_VALUE.max(header);
    let mut values: BTreeMap<&str, usize> = BTreeMap::new();
    let mut entries = 0_usize;
    let mut referred = 0_usize;
    // The entry whose value goes on to the next line, and its length so far.
    let mut continued: Option<(&str, usize)> = None;
    for line in source.lines() {
        if let Some((name, so_far)) = continued.take() {
            let length = so_far.saturating_add(stands_for(line, &values, unknown));
            let length = length.min(LONGEST_VALUE);
            let longest = values.entry(name).or_default();
            *longest = (*longest).max(length);
            continued = line.ends_with('\\').then_some((name, length));
        } else if let Some((name, value)) = entry(line) {
            entries += 1;
            let length = stands_for(value, &values, unknown).min(LONGEST_VALUE);
            let longest = values.entry(name).or_default();
            *longest = (*longest).max(length);
            continued = value.ends_with('\\').then_some((name, length));
        } else {
            let grown = stands_for(line, &values, unknown).saturating_sub(line.len());
            referred = referred.saturating_add(grown);
        }
    }
    if entries > MOST_ENTRIES {
        return Err(TooCostly::Entries(entries));
    }
    if referred > MOST_REFERRED {
        return Err(TooCostly::Referred);
    }
    Ok(())
}

/// The bytes some text could stand for once its references are replaced.
fn stands_for(text: &str, values: &BTreeMap<&str, usize>, unknown: usize) -> usize {
    let mut length = 0_usize;
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        length = length.saturating_add(open);
        rest = &rest[open..];
        let Some(close) = rest.find('}') else {
            break;
        };
        let name = &rest[1..close];
        length = length.saturating_add(if is_name(name) {
            value_of(name, values, unknown)
        } else {
            close + 1
        });
        rest = &rest[close + 1..];
    }
    length.saturating_add(rest.len())
}

/// The longest value a reference to `name` could stand for.
fn value_of(name: &str, values: &BTreeMap<&str, usize>, unknown: usize) -> usize {
    match values.get(name) {
        Some(&length) => length,
        None if CHARACTER_ATTRIBUTES.contains(&name) => CHARACTER_VALUE,
        None => unknown,
    }
}

/// The name and value of a line that has the form of an attribute entry:
/// `:name:`, `:!name:` or `:name!:`, then the end of the line or a space.
fn entry(line: &str) -> Option<(&str, &str)> {
    let rest = line.strip_prefix(':')?;
    let rest = rest.strip_prefix('!').unwrap_or(rest);
    let (name, after) = rest.split_once(':')?;
    let name = name.strip_suffix('!').unwrap_or(name);
    let spaced = after.chars().next().is_none_or(char::is_whitespace);
    (is_name(name) && spaced).then_some((name, after.trim()))
}

/// Whether a word could be the name of an attribute.
fn is_name(name: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    name.starts_with(word) && name.chars().all(|c| word(c) || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_is_a_name_between_colons_then_a_space_or_nothing() {
        assert_eq!(entry(":a: b"), Some(("a", "b")));
        assert_eq!(entry(":!a:"), Some(("a", "")));
        assert_eq!(entry(":a-b!:"), Some(("a-b", "")));
        assert_eq!(entry(":a:b"), None);
        assert_eq!(entry("::"), None);
        assert_eq!(entry(":-a: b"), None);
        assert_eq!(entry("a: b"), None);
    }

    #[test]
    fn a_reference_stands_for_the_longest_value_its_name_was_given() {
        let values = BTreeMap::from([("a", 100)]);
        assert_eq!(stands_for("x{a}y", &values, 4_096), 102);
        assert_eq!(stands_for("{nbsp}", &values, 4_096), CHARACTER_VALUE);
        assert_eq!(stands_for("{b}", &values, 5_000), 5_000);
        assert_eq!(stands_for("{a b} {", &values, 4_096), 7);
        assert_eq!(stands_for("{counter:n}", &values, 4_096), 11);
    }

    #[test]
    fn a_value_built_of_references_is_no_longer_than_the_parser_allows() {
        let source = format!(
            ":a: {}\n:b: {}\n\n{}\n",
            "x".repeat(4_000),
            "{a}".repeat(10),
            "{b}".repeat(5_000)
        );
        assert_eq!(judge(&source), Err(TooCostly::Referred));
        let source = format!(
            ":a: {}\n:b: {}\n\n{}\n",
            "x".repeat(4_000),
            "{a}".repeat(10),
            "{b}".repeat(4_000)
        );
        assert_eq!(judge(&source), Ok(()));
    }

    #[test]
    fn a_value_continued_on_later_lines_is_as_long_as_all_of_them() {
        let line = "x".repeat(1_000);
        let value = format!("{line} \\\n").repeat(4);
        let source = format!(":a: {value}{line}\n\n{}\n", "{a}".repeat(5_000));
        assert_eq!(judge(&source), Err(TooCostly::Referred));
    }

    #[test]
    fn entries_are_counted_wherever_they_are() {
        let source = ":a: b\n".repeat(MOST_ENTRIES + 1);
        assert_eq!(judge(&source), Err(TooCostly::Entries(MOST_ENTRIES + 1)));
        assert_eq!(judge(&":a: b\n".repeat(MOST_ENTRIES)), Ok(()));
    }
}
