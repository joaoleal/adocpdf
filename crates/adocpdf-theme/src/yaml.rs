//! Reading the YAML of a theme file.
//!
//! The parser is asked for events and not for values. What a plain word means
//! is decided here, by the rules of the library Asciidoctor PDF reads its themes
//! with, since two YAML libraries seldom agree on `no`, on `000000` or on
//! `1e3`, and a theme has to mean the same in both programs.

use std::collections::HashMap;

use saphyr_parser::{Event, Parser, ScalarStyle};

use crate::value::Value;

/// How many events a file may be, counting what an alias repeats.
const MAX_EVENTS: usize = 100_000;

/// How deep a file may be nested.
const MAX_DEPTH: usize = 64;

/// A part of a theme file, and the line it begins on.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Node {
    pub(crate) line: usize,
    pub(crate) kind: Kind,
}

/// What a part of a theme file is.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    /// One value.
    Scalar(Value),
    /// Several, in order.
    List(Vec<Node>),
    /// Keys, each with a value, in the order of the file.
    Map(Vec<(String, Node)>),
}

impl Node {
    /// The node as a value. Keys inside a list mean nothing to a theme, and
    /// count as no value.
    pub(crate) fn to_value(&self) -> Value {
        match &self.kind {
            Kind::Scalar(value) => value.clone(),
            Kind::List(items) => Value::List(items.iter().map(Self::to_value).collect()),
            Kind::Map(_) => Value::Null,
        }
    }
}

/// Why a file could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Unreadable {
    /// The line it stopped at.
    pub(crate) line: usize,
    /// What was wrong there.
    pub(crate) reason: String,
}

/// Reads `text` as one YAML document. A file with nothing in it has none.
///
/// # Errors
///
/// Returns [`Unreadable`] when the text is not YAML, or is larger or deeper
/// than a theme has any use for.
pub(crate) fn read(text: &str) -> Result<Option<Node>, Unreadable> {
    let mut reader = Reader::default();
    for event in Parser::new_from_str(text) {
        let (event, span) = event.map_err(|error| Unreadable {
            line: error.marker().line(),
            reason: error.info().to_owned(),
        })?;
        let line = span.start.line();
        if reader.take(event, line)? {
            break;
        }
    }
    Ok(reader.root)
}

/// A list or a map whose end has not been read yet.
struct Open {
    line: usize,
    /// The number other parts of the file call it by, or zero.
    anchor: usize,
    /// How many events it has taken so far.
    events: usize,
    content: Content,
}

/// What an open list or map holds.
enum Content {
    List(Vec<Node>),
    /// The entries, and the key whose value comes next.
    Map(Vec<(String, Node)>, Option<String>),
}

/// Builds the tree without recursion, so depth is a number to check and not a
/// stack to overflow.
#[derive(Default)]
struct Reader {
    open: Vec<Open>,
    /// What has a name, and how many events it stands for.
    anchors: HashMap<usize, (Node, usize)>,
    events: usize,
    root: Option<Node>,
}

impl Reader {
    /// Takes one event, and says whether the document is over.
    fn take(&mut self, event: Event<'_>, line: usize) -> Result<bool, Unreadable> {
        match event {
            Event::Scalar(text, style, anchor, _) => {
                self.count(1, line)?;
                if self.expects_key() {
                    self.key(text.into_owned());
                } else {
                    let value = match style {
                        ScalarStyle::Plain => plain(&text),
                        _ => Value::Text(text.into_owned()),
                    };
                    let kind = Kind::Scalar(value);
                    self.place(Node { line, kind }, anchor, 1);
                }
            }
            Event::SequenceStart(anchor, _) => {
                self.begin(Content::List(Vec::new()), anchor, line)?;
            }
            Event::MappingStart(anchor, _) => {
                self.begin(Content::Map(Vec::new(), None), anchor, line)?;
            }
            Event::SequenceEnd | Event::MappingEnd => self.end(),
            Event::Alias(anchor) => self.repeat(anchor, line)?,
            Event::DocumentEnd => return Ok(true),
            _ => {}
        }
        Ok(false)
    }

    /// Adds to the count of events, which is where a file of a few lines that
    /// stands for billions of them is stopped.
    fn count(&mut self, events: usize, line: usize) -> Result<(), Unreadable> {
        self.events = self.events.saturating_add(events);
        if self.events > MAX_EVENTS {
            return Err(Unreadable {
                line,
                reason: format!("it has more than {MAX_EVENTS} parts"),
            });
        }
        Ok(())
    }

    fn begin(&mut self, content: Content, anchor: usize, line: usize) -> Result<(), Unreadable> {
        self.count(1, line)?;
        if self.open.len() >= MAX_DEPTH {
            return Err(Unreadable {
                line,
                reason: format!("it is nested more than {MAX_DEPTH} levels deep"),
            });
        }
        if self.expects_key() {
            return Err(Unreadable {
                line,
                reason: "a key must be one word".to_owned(),
            });
        }
        self.open.push(Open {
            line,
            anchor,
            events: 1,
            content,
        });
        Ok(())
    }

    fn end(&mut self) {
        if let Some(open) = self.open.pop() {
            let kind = match open.content {
                Content::List(items) => Kind::List(items),
                Content::Map(entries, _) => Kind::Map(entries),
            };
            let line = open.line;
            self.place(Node { line, kind }, open.anchor, open.events);
        }
    }

    fn repeat(&mut self, anchor: usize, line: usize) -> Result<(), Unreadable> {
        // An alias inside the very thing it names has nothing to repeat yet.
        let Some((node, events)) = self.anchors.get(&anchor).cloned() else {
            return Err(Unreadable {
                line,
                reason: "it repeats something that is not complete".to_owned(),
            });
        };
        self.count(events, line)?;
        match node.kind {
            Kind::Scalar(value) if self.expects_key() => self.key(value.to_text()),
            kind => self.place(Node { line, kind }, 0, events),
        }
        Ok(())
    }

    /// Whether what comes next is the key of an entry.
    fn expects_key(&self) -> bool {
        matches!(
            self.open.last(),
            Some(Open {
                content: Content::Map(_, None),
                ..
            })
        )
    }

    fn key(&mut self, text: String) {
        if let Some(Open {
            content: Content::Map(_, key),
            events,
            ..
        }) = self.open.last_mut()
        {
            *key = Some(text);
            *events += 1;
        }
    }

    /// Puts a complete node where it belongs.
    fn place(&mut self, node: Node, anchor: usize, size: usize) {
        if anchor != 0 {
            self.anchors.insert(anchor, (node.clone(), size));
        }
        let Some(parent) = self.open.last_mut() else {
            self.root = Some(node);
            return;
        };
        parent.events += size;
        match &mut parent.content {
            Content::List(items) => items.push(node),
            Content::Map(entries, key) => {
                let key = key.take().unwrap_or_default();
                // The last of two values for a key counts, in the place of the
                // first.
                match entries.iter_mut().find(|(name, _)| *name == key) {
                    Some((_, value)) => *value = node,
                    None => entries.push((key, node)),
                }
            }
        }
    }
}

/// What a word without quotation marks means.
fn plain(text: &str) -> Value {
    match text.to_ascii_lowercase().as_str() {
        "" | "~" | "null" => return Value::Null,
        "yes" | "true" | "on" => return Value::Bool(true),
        "no" | "false" | "off" => return Value::Bool(false),
        _ => {}
    }
    number(text).map_or_else(|| Value::Text(text.to_owned()), Value::Number)
}

/// The number `text` stands for in YAML 1.1, where it is one.
fn number(text: &str) -> Option<f64> {
    let (sign, digits) = match text.as_bytes().first()? {
        b'-' => (-1.0, text.get(1..)?),
        b'+' => (1.0, text.get(1..)?),
        _ => (1.0, text),
    };
    let first = *digits.as_bytes().first()?;
    if !(first.is_ascii_digit() || first == b'.') {
        return None;
    }
    let bare: String = digits
        .chars()
        .filter(|letter| !matches!(letter, '_' | ','))
        .collect();
    let magnitude = if bare.contains('.') {
        decimal(&bare)?
    } else if let Some(hex) = bare.strip_prefix("0x") {
        whole(hex, 16)?
    } else if let Some(binary) = bare.strip_prefix("0b") {
        whole(binary, 2)?
    } else if bare.len() > 1 && bare.starts_with('0') {
        whole(&bare, 8)?
    } else {
        whole(&bare, 10)?
    };
    Some(sign * magnitude)
}

/// A whole number, where every digit is one of that base.
fn whole(digits: &str, base: u32) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    digits.chars().try_fold(0.0, |total, digit| {
        let value = digit.to_digit(base)?;
        Some(f64::from(base).mul_add(total, f64::from(value)))
    })
}

/// A number with a point in it. An exponent needs a sign, as in YAML 1.1.
fn decimal(text: &str) -> Option<f64> {
    let (mantissa, exponent) = text
        .split_once(['e', 'E'])
        .map_or((text, None), |(mantissa, exponent)| {
            (mantissa, Some(exponent))
        });
    let is_digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    let (before, after) = mantissa.split_once('.')?;
    if !is_digits(before) || !is_digits(after) || (before.is_empty() && after.is_empty()) {
        return None;
    }
    if let Some(exponent) = exponent {
        let digits = exponent.strip_prefix(['+', '-'])?;
        if digits.is_empty() || !is_digits(digits) {
            return None;
        }
    }
    text.parse().ok().filter(|value: &f64| value.is_finite())
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::*;

    /// The entries of a file that is one map, as values.
    fn entries(text: &str) -> Vec<(String, Value)> {
        let Kind::Map(entries) = read(text).unwrap().unwrap().kind else {
            panic!("expected a map in {text:?}");
        };
        entries
            .into_iter()
            .map(|(key, node)| (key, node.to_value()))
            .collect()
    }

    fn scalar(text: &str) -> Value {
        entries(&format!("key: {text}")).remove(0).1
    }

    fn text(value: &str) -> Value {
        Value::Text(value.to_owned())
    }

    /// The expected values are what the Ruby of the pinned container reads.
    #[test]
    fn plain_words_mean_what_they_mean_to_the_reference() {
        for (word, expected) in [
            ("~", Value::Null),
            ("", Value::Null),
            ("NULL", Value::Null),
            ("no", Value::Bool(false)),
            ("On", Value::Bool(true)),
            ("12", Value::Number(12.0)),
            ("-12.5", Value::Number(-12.5)),
            (".5", Value::Number(0.5)),
            ("5.", Value::Number(5.0)),
            ("1_000", Value::Number(1000.0)),
            ("000000", Value::Number(0.0)),
            ("010", Value::Number(8.0)),
            ("0x1F", Value::Number(31.0)),
            ("0b101", Value::Number(5.0)),
            ("1.5e+3", Value::Number(1500.0)),
            ("1.5e3", text("1.5e3")),
            ("428BCA", text("428BCA")),
            ("099", text("099")),
            ("1,000", Value::Number(1000.0)),
            ("-0x10", Value::Number(-16.0)),
            ("1e3", text("1e3")),
            ("1.2.3", text("1.2.3")),
            ("_1", text("_1")),
            ("y", text("y")),
            ("0.5in", text("0.5in")),
            (".", text(".")),
            ("$base_font_size * 2", text("$base_font_size * 2")),
            ("'12'", text("12")),
            ("\"\\u2009%s\"", text("\u{2009}%s")),
        ] {
            assert_eq!(scalar(word), expected, "{word}");
        }
    }

    #[test]
    fn keys_keep_the_order_of_the_file() {
        assert_eq!(
            entries("b: 1\na: 2\nb: 3"),
            [
                ("b".to_owned(), Value::Number(3.0)),
                ("a".to_owned(), Value::Number(2.0))
            ]
        );
    }

    #[test]
    fn a_node_knows_its_line() {
        let Kind::Map(entries) = read("a: 1\n\nb:\n  c: 2").unwrap().unwrap().kind else {
            panic!("expected a map");
        };
        let Kind::Map(inner) = &entries[1].1.kind else {
            panic!("expected a map under b");
        };
        assert_eq!((entries[0].1.line, inner[0].1.line), (1, 4));
    }

    #[test]
    fn an_alias_repeats_what_it_names() {
        assert_eq!(
            entries("a: &x [1, 2]\nb: *x")[1].1,
            Value::List(vec![Value::Number(1.0), Value::Number(2.0)])
        );
    }

    #[test]
    fn a_file_with_nothing_in_it_is_no_document() {
        assert_eq!(read(""), Ok(None));
        assert_eq!(read("# only a comment\n"), Ok(None));
    }

    #[test]
    fn what_is_not_yaml_says_where_it_stops() {
        let error = read("a: 1\nb: [1, 2\nc: 3\n").unwrap_err();
        assert!(error.line >= 2, "{error:?}");
        assert!(!error.reason.is_empty());
    }

    #[test]
    fn a_short_file_that_stands_for_billions_of_values_is_refused() {
        let mut bomb = "a0: &a0 [x, x, x, x, x, x, x, x, x]\n".to_owned();
        for level in 1..10 {
            let previous = format!("*a{}", level - 1);
            let items = [previous.as_str(); 9].join(", ");
            let _ = writeln!(bomb, "a{level}: &a{level} [{items}]");
        }
        assert!(read(&bomb).unwrap_err().reason.contains("more than"));
    }

    #[test]
    fn a_file_nested_too_deep_is_refused() {
        let deep = format!("a: {}{}", "[".repeat(65), "]".repeat(65));
        assert!(read(&deep).unwrap_err().reason.contains("levels deep"));
    }

    #[test]
    fn an_alias_inside_what_it_names_is_refused() {
        assert!(read("a: &a [*a]").is_err());
    }
}
