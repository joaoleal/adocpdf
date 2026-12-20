//! What a document would cost to parse, judged from its lines before it is.
//!
//! The parser keeps every attribute reference it replaces as text, and its
//! memory grows with the attribute entries in the body (asciidoc-parser#1463),
//! so a short document can cost gigabytes before the mapper sees a block. The
//! parser has no hook to count or stop either, so both are judged here from
//! the lines alone.
//!
//! The judgement must never count less than the parser takes, or the bound is
//! gone, and must not refuse a document for braces or entry lines that only
//! quote code. So it counts a reference only by what its name could be set
//! to, and an entry or a reference only where the parser could read one. It
//! follows the parser's preprocessor exactly, and its blocks as far as lines
//! show them; where it could part from the parser, it stops leaving anything
//! out and counts every line at the most it could cost. A property test holds
//! it to never counting less than the parser.

use std::collections::{BTreeMap, BTreeSet};

/// How many attribute entries a document may have.
///
/// The parser's memory grows with the attributes defined times the entries
/// after a block: 2,000 take about 400 MB.
pub(crate) const MOST_ENTRIES: usize = 2_000;

/// The longest value the parser gives an attribute from an entry in its secure
/// mode, as Asciidoctor does: `max-attribute-value-size`.
const LONGEST_VALUE: usize = 4_096;

/// How many times, at most, the parser keeps the text of a heading, a block
/// title, an attribute line or a header line: for the block, for what refers
/// to it and, for a header, in attributes.
const HEADING_COPIES: usize = 8;

/// How many times the parser reads a cell of AsciiDoc.
const CELL_COPIES: usize = 2;

/// The longest a counter can be.
const COUNTER_VALUE: usize = 20;

/// The attributes the parser sets from the header, as long as a header line
/// at most. Those of second and later authors end in `_` and a number.
const HEADER_NAMES: [&str; 11] = [
    "doctitle",
    "author",
    "authors",
    "authorinitials",
    "firstname",
    "middlename",
    "lastname",
    "email",
    "revnumber",
    "revdate",
    "revremark",
];

/// Why a document costs too much to parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TooCostly {
    /// More than [`MOST_ENTRIES`] attribute entries.
    Entries(usize),
    /// Its references could add more than the limit `reference-estimate`.
    Referred,
}

/// What a document could cost, counted from its lines.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Count {
    /// The attribute entries the parser could read, each as often as it
    /// could read it.
    pub(crate) entries: usize,
    /// The bytes that references could add to the text.
    pub(crate) referred: usize,
}

/// The length of the value of each attribute the parser has set before the
/// document begins, by its name in lower case, and nothing for one it has not.
pub(crate) type Baseline<'b> = &'b dyn Fn(&str) -> Option<usize>;

/// Judges a document from its lines, and gives the bytes its references
/// could add.
///
/// # Errors
///
/// [`TooCostly`] naming the first limit the document passes: the fixed one
/// of entries, or `most_referred`, the bytes of text references may add,
/// which the parser holds about three bytes for each.
pub(crate) fn judge(
    source: &str,
    baseline: Baseline<'_>,
    most_referred: usize,
) -> Result<usize, TooCostly> {
    let count = count(source, baseline);
    if count.entries > MOST_ENTRIES {
        Err(TooCostly::Entries(count.entries))
    } else if count.referred > most_referred {
        Err(TooCostly::Referred)
    } else {
        Ok(count.referred)
    }
}

/// Counts what a document could cost.
pub(crate) fn count(source: &str, baseline: Baseline<'_>) -> Count {
    let lines: Vec<&str> = source.lines().collect();
    let names = Names::of(&lines, baseline);
    let (content, unsure_from) = preprocessed(&lines, &names);
    Scan::default().of(&content, unsure_from, &names)
}

/// What each name could be set to, as far as any line of the document says.
/// Names are kept in lower case, as the parser keeps them.
struct Names<'b> {
    /// The longest value any line could give each name.
    values: BTreeMap<String, usize>,
    /// The names some line could unset.
    unset: BTreeSet<String>,
    /// The longest a header attribute could be.
    header: usize,
    baseline: Baseline<'b>,
}

impl<'b> Names<'b> {
    fn of(lines: &[&str], baseline: Baseline<'b>) -> Self {
        let mut names = Self {
            values: BTreeMap::new(),
            unset: BTreeSet::new(),
            header: header_length(lines),
            baseline,
        };
        // The entry whose value goes on to the next line, and its length so far.
        let mut continued: Option<(String, usize)> = None;
        for line in lines {
            names.inline_settings(line);
            let (name, so_far, value) = if let Some((name, so_far)) = continued.take() {
                (name, so_far, *line)
            } else if let Some(entry) = entry(line) {
                if entry.unset {
                    names.unset.insert(entry.name.to_lowercase());
                    continue;
                }
                (entry.name.to_lowercase(), 0, entry.value)
            } else {
                continue;
            };
            let length = so_far
                .saturating_add(names.stands_for(value))
                .min(LONGEST_VALUE);
            names.give(&name, length);
            continued = value.ends_with('\\').then_some((name, length));
        }
        names
    }

    /// Notes what `{set:…}` and `{counter:…}` in a line could set.
    fn inline_settings(&mut self, line: &str) {
        for (kind, rest) in braced(line) {
            let (name, value) = rest.split_once(':').unwrap_or((rest, ""));
            match (kind, name.strip_suffix('!')) {
                ("set", Some(name)) => {
                    self.unset.insert(name.to_lowercase());
                }
                ("set", None) => self.give(&name.to_lowercase(), value.len()),
                _ => self.give(&name.to_lowercase(), value.len().max(COUNTER_VALUE)),
            }
        }
    }

    fn give(&mut self, name: &str, length: usize) {
        let longest = self.values.entry(name.to_owned()).or_default();
        *longest = (*longest).max(length);
    }

    /// The longest value a reference to `name` could stand for, if anything
    /// could set it.
    fn value(&self, name: &str) -> Option<usize> {
        let name = name.to_lowercase();
        let header = is_header(&name).then(|| {
            HEADER_NAMES
                .iter()
                .filter_map(|name| self.values.get(*name))
                .fold(self.header, |longest, &length| longest.max(length))
        });
        [
            self.values.get(&name).copied(),
            header,
            (self.baseline)(&name),
        ]
        .into_iter()
        .flatten()
        .max()
    }

    /// Whether `name` is certainly not set wherever a conditional asks.
    fn surely_unset(&self, name: &str) -> bool {
        is_name(name) && !name.contains("doctype") && self.value(name).is_none()
    }

    /// Whether `name` is certainly set wherever a conditional asks.
    fn surely_set(&self, name: &str) -> bool {
        let name = name.to_lowercase();
        is_name(&name)
            && !name.contains("doctype")
            && (self.baseline)(&name).is_some()
            && !self.unset.contains(&name)
    }

    /// The bytes some text could stand for once its references are replaced.
    fn stands_for(&self, text: &str) -> usize {
        let mut length = 0_usize;
        let mut rest = text;
        while let Some(open) = rest.find('{') {
            length = length.saturating_add(open);
            rest = &rest[open..];
            let Some(close) = rest.find('}') else {
                break;
            };
            let name = &rest[1..close];
            let value = is_name(name).then(|| self.value(name)).flatten();
            length = length.saturating_add(value.unwrap_or(close + 1));
            rest = &rest[close + 1..];
        }
        length.saturating_add(rest.len())
    }

    /// The bytes the references in a line could add to it.
    fn growth(&self, line: &str) -> usize {
        self.stands_for(line).saturating_sub(line.len())
    }
}

/// The longest line that could be a document title, an author line or a
/// revision line: each line that begins like a title, and the two after it
/// before a blank one. Every such line is taken, not only the first, so a
/// title the parser finds is never missed.
fn header_length(lines: &[&str]) -> usize {
    let mut longest = 0;
    for (at, line) in lines.iter().enumerate() {
        if line.starts_with("= ") || line.starts_with("# ") {
            let following = lines
                .get(at + 1..)
                .unwrap_or_default()
                .iter()
                .take_while(|line| !line.trim().is_empty())
                .take(2);
            longest = following.fold(longest.max(line.len()), |l, line| l.max(line.len()));
        }
    }
    longest
}

/// The `{set:…}`, `{counter:…}` and `{counter2:…}` in a line: the kind and
/// what follows it inside the braces.
fn braced(line: &str) -> impl Iterator<Item = (&str, &str)> {
    line.split('{').skip(1).filter_map(|piece| {
        let inside = piece.split('}').next()?;
        let (kind, rest) = inside.split_once(':')?;
        matches!(kind, "set" | "counter" | "counter2").then_some((kind, rest))
    })
}

/// Whether the parser sets `name`, in lower case, from the header.
fn is_header(name: &str) -> bool {
    let base = name
        .rsplit_once('_')
        .filter(|(_, number)| number.chars().all(|c| c.is_ascii_digit()))
        .map_or(name, |(base, _)| base);
    HEADER_NAMES.contains(&base)
}

/// A line that has the form of an attribute entry.
struct Entry<'s> {
    name: &'s str,
    value: &'s str,
    unset: bool,
}

/// The entry a line has the form of: `:name:`, `:!name:` or `:name!:`, then
/// the end of the line or a space.
fn entry(line: &str) -> Option<Entry<'_>> {
    let rest = line.strip_prefix(':')?;
    let (rest, before) = rest
        .strip_prefix('!')
        .map_or((rest, false), |rest| (rest, true));
    let (name, after) = rest.split_once(':')?;
    let (name, behind) = name
        .strip_suffix('!')
        .map_or((name, false), |name| (name, true));
    let spaced = after.chars().next().is_none_or(char::is_whitespace);
    (is_name(name) && spaced).then_some(Entry {
        name,
        value: after.trim(),
        unset: before || behind,
    })
}

/// Whether a word could be the name of an attribute.
fn is_name(name: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    name.starts_with(word) && name.chars().all(|c| word(c) || c == '-')
}

/// What a conditional does with its lines, as far as can be told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    /// Certainly leaves them out.
    Out,
    /// Certainly keeps them.
    In,
    /// Could do either.
    Unsure,
}

/// A line the preprocessor takes as a conditional: the parser's
/// `^(\\)?(ifdef|ifndef|ifeval|endif)::([^\[]*)\[(.*)\]$`.
struct Directive<'s> {
    /// What it stands for if escaped: the line without its backslash.
    escaped: Option<&'s str>,
    keyword: &'s str,
    target: &'s str,
    content: &'s str,
}

fn directive(line: &str) -> Option<Directive<'_>> {
    let (escaped, rest) = line
        .strip_prefix('\\')
        .map_or((None, line), |rest| (Some(rest), rest));
    let (keyword, rest) = rest.split_once("::")?;
    if !matches!(keyword, "ifdef" | "ifndef" | "ifeval" | "endif") {
        return None;
    }
    let (target, rest) = rest.split_once('[')?;
    let content = rest.strip_suffix(']')?;
    Some(Directive {
        escaped,
        keyword,
        target,
        content,
    })
}

/// What an `ifdef` or `ifndef` on `target` does, as far as can be told.
/// Whichever of `,` and `+` comes first joins the names, as in the parser.
fn outcome(keyword: &str, target: &str, names: &Names<'_>) -> Outcome {
    let any = match (target.find(','), target.find('+')) {
        (Some(comma), Some(plus)) => comma < plus,
        (comma, _) => comma.is_some(),
    };
    let parts: Vec<&str> = target.split(if any { ',' } else { '+' }).collect();
    let set = |name: &&str| names.surely_set(name);
    let unset = |name: &&str| names.surely_unset(name);
    let (defined, undefined) = if any {
        (parts.iter().any(set), parts.iter().all(unset))
    } else {
        (parts.iter().all(set), parts.iter().any(unset))
    };
    let (keep, out) = if keyword == "ifndef" {
        (undefined, defined)
    } else {
        (defined, undefined)
    };
    match (out, keep) {
        (true, _) => Outcome::Out,
        (false, true) => Outcome::In,
        (false, false) => Outcome::Unsure,
    }
}

/// What the preprocessor does with a conditional.
enum Step<'s> {
    /// Leaves a line of text.
    Text(&'s str),
    /// Leaves nothing.
    Nothing,
    /// Could do more than one thing.
    Unsure,
}

/// Follows a conditional as the preprocessor does, given whether it is
/// leaving lines out and the conditionals open, by target and whether each
/// leaves its lines out.
fn step<'s>(
    directive: &Directive<'s>,
    skipping: bool,
    open: &mut Vec<(&'s str, bool)>,
    names: &Names<'_>,
) -> Step<'s> {
    if let Some(text) = directive.escaped {
        return if skipping {
            Step::Nothing
        } else {
            Step::Text(text)
        };
    }
    let one_line = directive.keyword != "ifeval" && !directive.content.is_empty();
    if directive.keyword == "endif" {
        let closes = open
            .last()
            .is_some_and(|(target, _)| directive.target.is_empty() || *target == directive.target);
        if directive.content.is_empty() && closes {
            open.pop();
        }
        return Step::Nothing;
    }
    if skipping {
        if !one_line {
            open.push((directive.target, true));
        }
        return Step::Nothing;
    }
    let outcome = match directive.keyword {
        "ifeval" => Outcome::Unsure,
        keyword => outcome(keyword, directive.target, names),
    };
    match (outcome, one_line) {
        (Outcome::Unsure, _) => Step::Unsure,
        (Outcome::Out, true) => Step::Nothing,
        (Outcome::In, true) => Step::Text(directive.content),
        (out, false) => {
            open.push((directive.target, out == Outcome::Out));
            Step::Nothing
        }
    }
}

/// The lines the parser reads once its preprocessor has run, as it runs it:
/// a conditional is followed except in a comment block, and the lines one
/// certainly leaves out are left out.
///
/// Also the first of those lines from which it cannot be told which lines
/// the parser has: at a conditional whose outcome is not certain, or at an
/// attribute line that could be a `[comment]` style, which the preprocessor
/// follows too. From there every line is kept, conditionals as text.
fn preprocessed<'s>(lines: &[&'s str], names: &Names<'_>) -> (Vec<&'s str>, usize) {
    let mut kept = Vec::with_capacity(lines.len());
    let mut comment: Option<&str> = None;
    let mut open: Vec<(&str, bool)> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if let Some(delimiter) = comment {
            kept.push(*line);
            if *line == delimiter {
                comment = None;
            }
            continue;
        }
        let skipping = open.last().is_some_and(|(_, skipping)| *skipping);
        let unsure = if let Some(directive) = directive(line) {
            match step(&directive, skipping, &mut open, names) {
                Step::Text(text) => {
                    kept.push(text);
                    false
                }
                Step::Nothing => false,
                Step::Unsure => true,
            }
        } else if skipping {
            false
        } else if line.starts_with('[') && line.contains("comment") {
            true
        } else {
            if is_delimiter(line, &['/']) {
                comment = Some(line);
            }
            kept.push(line);
            false
        };
        if unsure {
            let from = kept.len();
            kept.extend(lines.get(at..).unwrap_or_default().iter().copied());
            return (kept, from);
        }
    }
    (kept, usize::MAX)
}

/// A walk of the preprocessed lines, block by block, as far as lines show.
#[derive(Default)]
struct Scan<'s> {
    count: Count,
    /// Whether the line is where a block could begin. Only an empty line, the
    /// start, a closed verbatim block, and attribute and title lines keep it
    /// so: wherever the parser could be in a paragraph, a delimiter is not
    /// taken to open a block.
    at_start: bool,
    /// Whether an attribute line before the block names its substitutions.
    subs: bool,
    /// The line that opened the table the walk is in. The walk does not follow
    /// cells, so inside a table nothing is left out.
    table: Option<&'s str>,
    /// How many of the lines to come could be the author or revision line
    /// of a title above them.
    under_title: usize,
    /// Where each block holding others that the walk is in ends, innermost
    /// last.
    limits: Vec<usize>,
    /// Whether the walk can no longer tell the blocks the parser finds.
    unsure: bool,
}

impl<'s> Scan<'s> {
    fn of(mut self, content: &[&'s str], unsure_from: usize, names: &Names<'_>) -> Count {
        self.at_start = true;
        let closers = Closers::of(content);
        let mut at = 0;
        while let Some(line) = content.get(at) {
            self.unsure |= at >= unsure_from;
            if self.unsure {
                self.anywhere(line, names);
                at += 1;
                continue;
            }
            self.enclose(line, at, &closers);
            at += 1;
            if let Some(end) = self.verbatim(line, at - 1, &closers) {
                // A verbatim block replaces references only where its
                // attribute lines name its substitutions.
                if self.subs && !line.starts_with("////") {
                    let inside = content.get(at..end).unwrap_or_default().iter();
                    let grown =
                        inside.fold(0, |sum: usize, line| sum.saturating_add(names.growth(line)));
                    self.count.referred = self.count.referred.saturating_add(grown);
                }
                at = end + 1;
                self.at_start = true;
                self.subs = false;
            } else {
                self.line(line, names);
            }
        }
        self.count
    }

    /// Counts a line as what it could be wherever it is: an entry read in a
    /// cell, or text kept as often as a heading's in a cell.
    fn anywhere(&mut self, line: &str, names: &Names<'_>) {
        // A conditional on one line may stand for what is in its brackets.
        let line = directive(line)
            .filter(|directive| directive.keyword != "ifeval" && !directive.content.is_empty())
            .map_or(line, |directive| directive.content);
        if entry(line).is_some() {
            self.count.entries += CELL_COPIES;
        } else {
            let grown = names
                .growth(line)
                .saturating_mul(HEADING_COPIES * CELL_COPIES);
            self.count.referred = self.count.referred.saturating_add(grown);
        }
    }

    /// Keeps the ends of the blocks that hold others the line at `at` is in.
    ///
    /// Such a block ends at the first line that matches its delimiter, and a
    /// verbatim block inside it cannot run past that. Every line of the form
    /// is taken to open one, wherever it is, so no end is missed.
    fn enclose(&mut self, line: &str, at: usize, closers: &Closers<'_>) {
        if self.limits.last() == Some(&at) {
            self.limits.pop();
        } else if is_compound_delimiter(line.trim_end()) {
            let end = closers.next(line.trim_end(), at, self.limits.last().copied());
            self.limits.extend(end);
        }
    }

    /// The index of the line that closes the verbatim block the line at `at`
    /// opens, if it opens one: a listing, literal, comment or passthrough
    /// delimiter, or a fence, where a block could begin, outside a table,
    /// and closed further down, before the end of any block it is in, by a
    /// line that matches it once trailing spaces are dropped. One never
    /// closed is not left out.
    fn verbatim(&self, line: &str, at: usize, closers: &Closers<'_>) -> Option<usize> {
        let line = line.trim_end();
        if !self.at_start || self.table.is_some() {
            return None;
        }
        let closing = if line.starts_with("```") {
            "```"
        } else if is_delimiter(line, &['-', '.', '/', '+']) {
            line
        } else {
            return None;
        };
        closers.next(closing, at, self.limits.last().copied())
    }

    fn line(&mut self, line: &'s str, names: &Names<'_>) {
        if line.is_empty() {
            // Attribute lines carry over blank lines to the block they are for.
            self.at_start = true;
            self.under_title = 0;
            return;
        }
        let trimmed = line.trim_end();
        if trimmed.starts_with("```") || is_delimiter(trimmed, &['-', '.', '/', '+']) {
            // A delimiter the walk does not take as opening a block could
            // open one for the parser, and then which delimiter closes what
            // is no longer known.
            self.unsure = true;
        }
        if let Some(opened) = self.table {
            if line == opened {
                self.table = None;
            }
        } else if is_table_delimiter(line) {
            self.table = Some(line);
        }
        let in_table = if self.table.is_some() { CELL_COPIES } else { 1 };
        if entry(line).is_some() {
            // What its value adds is counted with what the name could stand for.
            self.count.entries += in_table;
            self.at_start = false;
            return;
        }
        let copies = if self.under_title > 0 || line.starts_with(['=', '#', '.', '[']) {
            self.under_title = self.under_title.saturating_sub(1);
            HEADING_COPIES
        } else {
            1
        };
        if line.starts_with("= ") || line.starts_with("# ") {
            self.under_title = 2;
        }
        let grown = names.growth(line).saturating_mul(copies * in_table);
        self.count.referred = self.count.referred.saturating_add(grown);
        if is_attribute_line(line) {
            // An attribute line can end a paragraph, so one that names
            // substitutions counts wherever it is.
            self.subs |= line.contains("subs");
        } else if !(self.at_start && is_title(line)) {
            self.at_start = false;
            self.subs = false;
        }
    }
}

/// Where each line that could close a block is, so finding the close never
/// walks the rest of the document again.
struct Closers<'s>(BTreeMap<&'s str, Vec<usize>>);

impl<'s> Closers<'s> {
    fn of(content: &[&'s str]) -> Self {
        let mut closers: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (at, line) in content.iter().enumerate() {
            let line = line.trim_end();
            if line == "```"
                || is_delimiter(line, &['-', '.', '/', '+'])
                || is_compound_delimiter(line)
            {
                closers.entry(line).or_default().push(at);
            }
        }
        Self(closers)
    }

    /// The first line after `at`, and before `before` if given, that is
    /// `closing` once trailing spaces are dropped.
    fn next(&self, closing: &str, at: usize, before: Option<usize>) -> Option<usize> {
        let places = self.0.get(closing)?;
        let next = *places.get(places.partition_point(|&place| place <= at))?;
        before.is_none_or(|before| next < before).then_some(next)
    }
}

/// Whether a line delimits a block that holds others: an example, sidebar or
/// quote, or an open block.
fn is_compound_delimiter(line: &str) -> bool {
    line == "--" || is_delimiter(line, &['=', '*', '_'])
}
/// Whether a line is four or more of one of `marks`, and nothing else.
fn is_delimiter(line: &str, marks: &[char]) -> bool {
    let mut chars = line.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    marks.contains(&first) && line.len() >= 4 && line.chars().all(|c| c == first)
}

/// Whether a line could open or close a table. Taken loosely, so the walk is
/// never outside a table the parser is in.
fn is_table_delimiter(line: &str) -> bool {
    let line = line.trim_end();
    let mut chars = line.chars();
    matches!(chars.next(), Some('|' | '!' | ',' | ':'))
        && line.len() >= 4
        && chars.all(|c| c == '=')
}

/// Whether a line is a block attribute line or anchor, taken narrowly.
fn is_attribute_line(line: &str) -> bool {
    let Some(inside) = line
        .strip_prefix('[')
        .and_then(|line| line.strip_suffix(']'))
    else {
        return false;
    };
    match inside.chars().next() {
        None => true,
        Some('[') => inside
            .strip_prefix('[')
            .and_then(|anchor| anchor.strip_suffix(']'))
            .is_some_and(|anchor| anchor.starts_with(|c: char| c.is_alphabetic() || c == '_')),
        Some(first) => first.is_alphanumeric() || matches!(first, '#' | '.' | '%' | '_'),
    }
}

/// Whether a line is a block title, taken narrowly.
fn is_title(line: &str) -> bool {
    line.strip_prefix('.')
        .and_then(|rest| rest.chars().next())
        .is_some_and(|first| !first.is_whitespace() && first != '.')
}

#[cfg(test)]
mod tests;
