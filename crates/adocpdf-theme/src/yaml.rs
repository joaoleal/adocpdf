//! Reading the YAML of a theme file.
//!
//! The parser is asked for events and not for values. What a plain word means
//! is decided here, by the rules of the library Asciidoctor PDF reads its themes
//! with, since two YAML libraries seldom agree on `no`, on `000000` or on
//! `1e3`, and a theme has to mean the same in both programs.

use std::collections::HashMap;
use std::rc::Rc;

use saphyr_parser::{Event, Parser, ScalarStyle};

use adocpdf_domain::limits::{ThemeLimits, raise};

use crate::value::Value;

/// The key that merges a map into the one it is in.
const MERGE: &str = "<<";

/// A part of a theme file, and the line it begins on.
///
/// What it is, is shared: an alias, and a merge of the map an alias names,
/// cost a pointer and not a copy, however much the part holds.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Node {
    pub(crate) line: usize,
    pub(crate) kind: Rc<Kind>,
}

/// What a part of a theme file is.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    /// One value.
    Scalar(Value),
    /// Several, in order.
    List(Vec<Node>),
    /// Keys, each with a value, in the order of the file.
    Map(Vec<(Rc<str>, Node)>),
}

impl Node {
    fn new(line: usize, kind: Kind) -> Self {
        Self {
            line,
            kind: Rc::new(kind),
        }
    }

    /// The node as a value. Keys inside a list mean nothing to a theme, and
    /// count as no value.
    pub(crate) fn to_value(&self) -> Value {
        match &*self.kind {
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
///
/// `limits` say how many events a file may be and how much text, of scalars
/// and keys, it may stand for, each counting what an alias repeats, and how
/// deep it may be nested.
pub(crate) fn read_within(text: &str, limits: &ThemeLimits) -> Result<Option<Node>, Unreadable> {
    let mut reader = Reader {
        open: Vec::new(),
        anchors: HashMap::new(),
        size: Size::default(),
        root: None,
        limits: *limits,
    };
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

/// [`read_within`] the default limits.
#[cfg(test)]
pub(crate) fn read(text: &str) -> Result<Option<Node>, Unreadable> {
    read_within(text, &ThemeLimits::default())
}

/// A list or a map whose end has not been read yet.
struct Open {
    line: usize,
    /// The number other parts of the file call it by, or zero.
    anchor: usize,
    /// How much of the file it stands for so far.
    size: Size,
    content: Content,
}

/// How much of a file a part stands for, counting what an alias repeats:
/// its events, and the bytes of its scalars and keys.
#[derive(Debug, Clone, Copy, Default)]
struct Size {
    events: usize,
    text: usize,
}

impl Size {
    const fn of_text(text: usize) -> Self {
        Self { events: 1, text }
    }

    const fn add(&mut self, other: Self) {
        self.events = self.events.saturating_add(other.events);
        self.text = self.text.saturating_add(other.text);
    }
}

/// What an open list or map holds.
enum Content {
    List(Vec<Node>),
    Map(Entries),
}

/// The entries of a map being read, in the order of the file, with where
/// each key is, and the key whose value comes next.
#[derive(Default)]
struct Entries {
    list: Vec<(Rc<str>, Node)>,
    /// Where each key is in `list`: a key given again is found without
    /// looking through every key before it.
    places: HashMap<Rc<str>, usize>,
    key: Option<Rc<str>>,
    /// Whether the key whose value comes next merges a map into this one.
    merging: bool,
}

impl Entries {
    /// Takes the value of the key read last: merges it in where the key is
    /// `<<` and the value is a map, or a list of maps written in place, as
    /// Psych does, and gives the key it otherwise. Psych merges an alias with
    /// `Hash#merge!`, which refuses a list, and keeps the key then.
    fn take(&mut self, node: Node, aliased: bool) {
        let key = self.key.take().unwrap_or_default();
        if !std::mem::take(&mut self.merging) {
            self.set(key, node);
            return;
        }
        match &*node.kind {
            Kind::Map(entries) => self.merge(entries),
            Kind::List(items)
                if !aliased && items.iter().all(|item| matches!(*item.kind, Kind::Map(_))) =>
            {
                // Each map wins over those after it.
                let mut merged = Self::default();
                for item in items.iter().rev() {
                    if let Kind::Map(entries) = &*item.kind {
                        merged.merge(entries);
                    }
                }
                self.merge(&merged.list);
            }
            _ => self.set(key, node),
        }
    }

    /// Gives each key of `entries` its value, in their order: a key there is
    /// already keeps its place, as in Ruby's `Hash#merge!`.
    fn merge(&mut self, entries: &[(Rc<str>, Node)]) {
        for (key, node) in entries {
            self.set(Rc::clone(key), node.clone());
        }
    }

    /// Gives `key` its value. The last of two values for a key counts, in the
    /// place of the first, as in the reference's `Hash`.
    fn set(&mut self, key: Rc<str>, node: Node) {
        if let Some(entry) = self
            .places
            .get(&key)
            .and_then(|&place| self.list.get_mut(place))
        {
            entry.1 = node;
        } else {
            self.places.insert(Rc::clone(&key), self.list.len());
            self.list.push((key, node));
        }
    }
}

/// Builds the tree without recursion, so depth is a number to check and not a
/// stack to overflow.
#[derive(Default)]
struct Reader {
    open: Vec<Open>,
    /// What has a name, and how much it stands for.
    anchors: HashMap<usize, (Node, Size)>,
    size: Size,
    root: Option<Node>,
    limits: ThemeLimits,
}

impl Reader {
    /// Takes one event, and says whether the document is over.
    fn take(&mut self, event: Event<'_>, line: usize) -> Result<bool, Unreadable> {
        match event {
            Event::Scalar(text, style, anchor, tag) => {
                let size = Size::of_text(text.len());
                self.count(size, line)?;
                if self.expects_key() {
                    let string =
                        tag.is_some_and(|tag| tag.is_yaml_core_schema() && tag.suffix == "str");
                    self.key(Rc::from(text.as_ref()), !string, size);
                } else {
                    let value = match style {
                        ScalarStyle::Plain => plain(&text),
                        _ => Value::Text(text.into_owned()),
                    };
                    let node = Node::new(line, Kind::Scalar(value));
                    self.place(node, anchor, size, false);
                }
            }
            Event::SequenceStart(anchor, _) => {
                self.begin(Content::List(Vec::new()), anchor, line)?;
            }
            Event::MappingStart(anchor, _) => {
                self.begin(Content::Map(Entries::default()), anchor, line)?;
            }
            Event::SequenceEnd | Event::MappingEnd => self.end(),
            Event::Alias(anchor) => self.repeat(anchor, line)?,
            Event::DocumentEnd => return Ok(true),
            _ => {}
        }
        Ok(false)
    }

    /// Adds to what the file stands for, which is where a file of a few lines
    /// that stands for billions of parts, or of bytes, is stopped.
    fn count(&mut self, size: Size, line: usize) -> Result<(), Unreadable> {
        self.size.add(size);
        if self.size.events > self.limits.events {
            return Err(Unreadable {
                line,
                reason: format!(
                    "it has more than {} parts; {}",
                    self.limits.events,
                    raise("theme-events")
                ),
            });
        }
        if self.size.text > self.limits.file_text {
            return Err(Unreadable {
                line,
                reason: format!(
                    "it stands for more than {} bytes of text once what its aliases name is \
                     repeated; {}",
                    self.limits.file_text,
                    raise("theme-file-text")
                ),
            });
        }
        Ok(())
    }

    fn begin(&mut self, content: Content, anchor: usize, line: usize) -> Result<(), Unreadable> {
        self.count(Size::of_text(0), line)?;
        if self.open.len() >= self.limits.depth {
            return Err(Unreadable {
                line,
                reason: format!(
                    "it is nested more than {} levels deep; {}",
                    self.limits.depth,
                    raise("theme-depth")
                ),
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
            size: Size::of_text(0),
            content,
        });
        Ok(())
    }

    fn end(&mut self) {
        if let Some(open) = self.open.pop() {
            let kind = match open.content {
                Content::List(items) => Kind::List(items),
                Content::Map(map) => Kind::Map(map.list),
            };
            self.place(Node::new(open.line, kind), open.anchor, open.size, false);
        }
    }

    fn repeat(&mut self, anchor: usize, line: usize) -> Result<(), Unreadable> {
        // An alias inside the very thing it names has nothing to repeat yet.
        let Some((node, size)) = self.anchors.get(&anchor).cloned() else {
            return Err(Unreadable {
                line,
                reason: "it repeats something that is not complete".to_owned(),
            });
        };
        self.count(size, line)?;
        match &*node.kind {
            // An alias has no tag, so Psych merges where its text is `<<`.
            Kind::Scalar(value) if self.expects_key() => {
                self.key(Rc::from(value.to_text()), true, size);
            }
            _ => self.place(Node { line, ..node }, 0, size, true),
        }
        Ok(())
    }

    /// Whether what comes next is the key of an entry.
    fn expects_key(&self) -> bool {
        matches!(
            self.open.last(),
            Some(Open {
                content: Content::Map(Entries { key: None, .. }),
                ..
            })
        )
    }

    /// Takes `text` as the key whose value comes next. `merges` says it may
    /// be a merge key: one without a tag saying it is a string.
    fn key(&mut self, text: Rc<str>, merges: bool, size: Size) {
        if let Some(Open {
            content: Content::Map(map),
            size: open,
            ..
        }) = self.open.last_mut()
        {
            map.merging = merges && &*text == MERGE;
            map.key = Some(text);
            open.add(size);
        }
    }

    /// Puts a complete node where it belongs. `aliased` says it came through
    /// an alias.
    fn place(&mut self, node: Node, anchor: usize, size: Size, aliased: bool) {
        if anchor != 0 {
            self.anchors.insert(anchor, (node.clone(), size));
        }
        let Some(parent) = self.open.last_mut() else {
            self.root = Some(node);
            return;
        };
        parent.size.add(size);
        match &mut parent.content {
            Content::List(items) => items.push(node),
            Content::Map(map) => map.take(node, aliased),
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

    /// The entries of `node`, which is a map.
    fn map_of(node: &Node) -> Vec<(Rc<str>, Node)> {
        let Kind::Map(entries) = &*node.kind else {
            panic!("expected a map, not {node:?}");
        };
        entries.clone()
    }

    /// The entries of a file that is one map, as values.
    fn entries(text: &str) -> Vec<(String, Value)> {
        map_of(&read(text).unwrap().unwrap())
            .into_iter()
            .map(|(key, node)| (key.to_string(), node.to_value()))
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

    /// How long reading `text` takes.
    fn time_to_read(text: &str) -> std::time::Duration {
        let started = std::time::Instant::now();
        assert!(read(text).unwrap().is_some());
        started.elapsed()
    }

    /// Compared with the same keys in small maps, so that the test measures
    /// how the time grows and not how fast the machine is.
    #[test]
    fn a_map_of_many_keys_is_read_as_fast_as_many_small_maps() {
        let keys = 49_000;
        let (mut flat, mut spread) = (String::new(), String::new());
        for key in 0..keys {
            let _ = writeln!(flat, "k{key}: 1");
            if key % 100 == 0 {
                let _ = writeln!(spread, "m{key}:");
            }
            let _ = writeln!(spread, "  k{key}: 1");
        }

        let (flat, spread) = (time_to_read(&flat), time_to_read(&spread));

        assert!(
            flat < spread * 4 + std::time::Duration::from_millis(100),
            "49,000 keys in one map took {flat:?}, in maps of 100 {spread:?}"
        );
    }

    #[test]
    fn a_node_knows_its_line() {
        let entries = map_of(&read("a: 1\n\nb:\n  c: 2").unwrap().unwrap());
        let inner = map_of(&entries[1].1);
        assert_eq!((entries[0].1.line, inner[0].1.line), (1, 4));
    }

    #[test]
    fn an_alias_repeats_what_it_names() {
        assert_eq!(
            entries("a: &x [1, 2]\nb: *x")[1].1,
            Value::List(vec![Value::Number(1.0), Value::Number(2.0)])
        );
    }

    /// The map under `y` in `text`, as values.
    fn under_y(text: &str) -> Vec<(String, Value)> {
        let entries = map_of(&read(text).unwrap().unwrap());
        let (_, y) = entries.into_iter().find(|(key, _)| &**key == "y").unwrap();
        map_of(&y)
            .into_iter()
            .map(|(key, node)| (key.to_string(), node.to_value()))
            .collect()
    }

    fn number(key: &str, value: f64) -> (String, Value) {
        (key.to_owned(), Value::Number(value))
    }

    /// Each expectation is what Psych, in the pinned container, reads.
    #[test]
    fn a_merge_key_merges_as_psych_merges() {
        for (text, expected) in [
            (
                "x: &x {a: 1, b: 1}\ny: {a: 2, <<: *x, c: 3}",
                vec![number("a", 1.0), number("b", 1.0), number("c", 3.0)],
            ),
            (
                "x: &x {a: 1, b: 1}\ny: {<<: *x, a: 2}",
                vec![number("a", 2.0), number("b", 1.0)],
            ),
            (
                "x: &x {a: 1}\nz: &z {a: 9, q: 1}\ny: {<<: [*x, *z], b: 2}",
                vec![number("a", 1.0), number("q", 1.0), number("b", 2.0)],
            ),
            (
                "x: &x {a: 1}\ny: {\"<<\": *x, b: 2}",
                vec![number("a", 1.0), number("b", 2.0)],
            ),
            (
                "y: {<<: {a: 1}, b: 2}",
                vec![number("a", 1.0), number("b", 2.0)],
            ),
            (
                "k: &k '<<'\nx: &x {a: 1}\ny: {*k : *x, b: 2}",
                vec![number("a", 1.0), number("b", 2.0)],
            ),
        ] {
            assert_eq!(under_y(text), expected, "{text}");
        }
    }

    #[test]
    fn a_merge_key_without_a_map_is_a_key() {
        let merge = |value: Value| ("<<".to_owned(), value);
        for (text, expected) in [
            (
                "y: {<<: word, b: 2}",
                vec![merge(text("word")), number("b", 2.0)],
            ),
            (
                "s: &s [1]\ny: {<<: *s, b: 2}",
                vec![
                    merge(Value::List(vec![Value::Number(1.0)])),
                    number("b", 2.0),
                ],
            ),
            (
                "x: &x {a: 1}\ny: {!!str <<: *x, b: 2}",
                vec![merge(Value::Null), number("b", 2.0)],
            ),
            (
                "x: &x {a: 1}\nl: &l [*x]\ny: {<<: *l, b: 2}",
                vec![merge(Value::List(vec![Value::Null])), number("b", 2.0)],
            ),
            (
                "x: &x {a: 1}\ny: {<<: [*x, 3], b: 2}",
                vec![
                    merge(Value::List(vec![Value::Null, Value::Number(3.0)])),
                    number("b", 2.0),
                ],
            ),
        ] {
            assert_eq!(under_y(text), expected, "{text}");
        }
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
    fn a_file_that_stands_for_more_than_4_mib_of_text_is_refused_quickly() {
        let mut file = format!("e: &e '{}'\nm: &m {{", "x".repeat(100_000));
        let keys: Vec<String> = (0..300).map(|key| format!("k{key}: *e")).collect();
        let _ = writeln!(file, "{}}}", keys.join(", "));
        for repeat in 0..160 {
            let _ = writeln!(file, "x{repeat}: *m");
        }
        let started = std::time::Instant::now();

        let error = read(&file).unwrap_err();

        assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
        assert!(
            error.reason.contains("more than 4194304 bytes"),
            "{error:?}"
        );
        assert_eq!(error.line, 2, "the first alias past the limit");
    }

    #[test]
    fn an_alias_shares_what_it_names() {
        let entries = map_of(&read("a: &a [1, 2]\nb: *a").unwrap().unwrap());

        assert!(Rc::ptr_eq(&entries[0].1.kind, &entries[1].1.kind));
        assert_eq!(entries[1].1.line, 2, "the alias has a line of its own");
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
