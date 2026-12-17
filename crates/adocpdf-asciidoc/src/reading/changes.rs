//! What is done to the lines of the source before it is parsed.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use adocpdf_domain::error::SourceLocation;
use adocpdf_domain::ports::SkippedConstruct;

use super::Reading;
use super::line::{self, Line, Marker};

/// What is done to one line.
#[derive(Debug, Default)]
struct Change {
    before: Vec<Added>,
    after: Vec<String>,
    is_dropped: bool,
    /// What it is text in spite of.
    text: Option<Text>,
    /// How much of its indentation it loses.
    outdent: usize,
}

/// What the parser would take a line for that is text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Text {
    Continuation,
    /// What would be a term, or a comment, which can look like one too.
    Term,
    Other,
}

/// A line that is not in the source.
#[derive(Debug, PartialEq, Eq)]
enum Added {
    Blank,
    Plus,
    /// What begins a group.
    Group(String),
    /// What begins another block.
    Fence(String),
}

/// What is done to a source, line by line.
#[derive(Debug)]
pub(super) struct Changes<'src> {
    lines: Vec<Line<'src>>,
    of_lines: BTreeMap<usize, Change>,
    skipped: Vec<SkippedConstruct>,
    /// The lines that a block begins on which has a `[comment]` in vain.
    no_comments: BTreeSet<usize>,
    /// How long a fence of each character has to be.
    fences: BTreeMap<char, usize>,
}

impl<'src> Changes<'src> {
    /// None yet, to these lines.
    pub(super) fn to(lines: Vec<Line<'src>>) -> Self {
        Self {
            lines,
            of_lines: BTreeMap::new(),
            skipped: Vec::new(),
            no_comments: BTreeSet::new(),
            fences: BTreeMap::new(),
        }
    }

    fn change(&mut self, number: usize) -> &mut Change {
        self.of_lines.entry(number).or_default()
    }

    fn text(&self, number: usize) -> Option<&'src str> {
        self.lines.get(number).map(|line| line.text)
    }

    /// What the source has on the line after `line`, if it is neither blank nor
    /// a `+`.
    pub(super) fn text_after(&self, line: &Line<'src>) -> Option<&'src str> {
        let after = self.lines.iter().skip(line.number + 1);
        after
            .filter(|line| line.text.is_empty() || !self.is_dropped(line.number))
            .map(|line| line.text)
            .next()
            .filter(|text| !matches!(*text, "" | "+"))
    }

    fn is_dropped(&self, number: usize) -> bool {
        (self.of_lines.get(&number)).is_some_and(|change| change.is_dropped)
    }

    /// Whether the line was found to be in a block, though it is only a `+`.
    pub(super) fn is_part_of_a_block(&self, number: usize) -> bool {
        (self.of_lines.get(&number)).is_some_and(|change| {
            change.text == Some(Text::Continuation)
                || change.after.iter().any(|line| !line.is_empty())
        })
    }

    /// Whether the source has anything after the line.
    pub(super) fn is_followed(&self, number: usize) -> bool {
        let mut after = self.lines.iter().skip(number + 1);
        after.any(|line| !line.is_blank())
    }

    /// Whether the line after this one is not blank.
    pub(super) fn has_text_after(&self, number: usize) -> bool {
        self.text(number + 1).is_some_and(|text| !text.is_empty())
    }

    /// Whether a `+` attaches the block that begins on this line.
    pub(super) fn is_attached(&self, number: usize) -> bool {
        let is_added =
            (self.of_lines.get(&number)).is_some_and(|change| change.before.contains(&Added::Plus));
        let mut above = self.lines.get(..number).unwrap_or_default().iter();
        let above = above.rfind(|line| !line.is_blank() && !self.is_dropped(line.number));
        is_added
            || above.is_some_and(|line| {
                let change = self.of_lines.get(&line.number);
                line.text == "+"
                    && !change.is_some_and(|change| change.text == Some(Text::Continuation))
            })
    }

    /// Whether a `+` with a blank line above it is above this line.
    pub(super) fn is_detached(&self, number: usize) -> bool {
        let above = |of: usize| of.checked_sub(1).and_then(|above| self.text(above));
        above(number) == Some("+") && number.checked_sub(1).and_then(above) == Some("")
    }

    /// Takes the line away, and a blank line that was put where it is.
    pub(super) fn drop(&mut self, number: usize) {
        let change = self.change(number);
        change.is_dropped = true;
        change.after.retain(|added| !added.is_empty());
    }

    /// Puts an attribute list where the line is that declares nothing.
    pub(super) fn declare_nothing(&mut self, number: usize) {
        let change = self.change(number);
        change.is_dropped = true;
        change.after.insert(0, "[]".to_owned());
    }

    /// How many `+` are right above a line, with no more than blank lines in
    /// between.
    pub(super) fn continuations_above(&self, number: usize) -> usize {
        let above = self.lines.get(..number).unwrap_or_default().iter().rev();
        above
            .take_while(|line| {
                matches!(line.text, "" | "+") && !self.is_part_of_a_block(line.number)
                    || self.is_dropped(line.number)
            })
            .filter(|line| line.text == "+")
            .count()
    }

    /// Takes away the blank lines right above a line.
    pub(super) fn drop_blank_lines_above(&mut self, number: usize) {
        self.drop_above(number, str::is_empty);
    }

    /// Takes away the blank lines and each `+` right above a line.
    pub(super) fn drop_gap_above(&mut self, number: usize) {
        self.drop_above(number, |text| matches!(text, "" | "+"));
    }

    fn drop_above(&mut self, number: usize, is_dropped: fn(&str) -> bool) {
        let above = self.lines.get(..number).unwrap_or_default().iter().rev();
        let dropped = above
            .take_while(|line| {
                is_dropped(line.text) && !self.is_part_of_a_block(line.number)
                    || self.is_dropped(line.number)
            })
            .count();
        for number in number - dropped..number {
            self.join(number);
            self.drop(number);
        }
    }

    /// Takes away all but one of the blank lines right above a line.
    pub(super) fn keep_one_blank_line_above(&mut self, number: usize) {
        if let Some(above) = number.checked_sub(1)
            && self.text(above) == Some("")
        {
            self.drop_blank_lines_above(above);
        }
    }

    /// Puts a blank line where the line is.
    pub(super) fn blank(&mut self, number: usize) {
        let change = self.change(number);
        if !change.is_dropped {
            change.is_dropped = true;
            change.after.insert(0, String::new());
        }
    }

    /// Takes away a `+` at the end of an item, where the parser would make more
    /// of it than Asciidoctor.
    pub(super) fn drop_idle(&mut self, number: usize) {
        if !self.has_text_after(number) || number == 0 || self.is_second_continuation(number) {
            self.drop(number);
        }
    }

    /// Whether a `+` is right above the line.
    pub(super) fn is_second_continuation(&self, number: usize) -> bool {
        (number.checked_sub(1)).is_some_and(|above| self.text(above) == Some("+"))
    }

    /// Makes text of a `+`. The parser takes it for a continuation wherever it
    /// is by itself on a line, and then attaches nothing after it.
    pub(super) fn set_as_text(&mut self, number: usize) {
        self.change(number).text = Some(Text::Continuation);
    }

    /// Keeps the parser from taking a term for a comment. An indented line is
    /// never one to Asciidoctor.
    pub(super) fn mark_as_text(&mut self, number: usize) {
        self.change(number).text.get_or_insert(Text::Other);
    }

    /// Makes text of what would begin an item.
    pub(super) fn keep_item_as_text(&mut self, line: &Line<'_>) {
        if matches!(Marker::of(line.text), Some(Marker::Term(_))) {
            self.change(line.number).text = Some(Text::Term);
        } else {
            self.mark_as_text(line.number);
        }
    }

    /// Makes text of a comment, which may have what ends a term in it.
    pub(super) fn keep_comment(&mut self, number: usize) {
        self.change(number).text = Some(Text::Term);
    }

    /// Says that a `[comment]` is above a block that it makes no comment of,
    /// which the parser does not know where it looks for directives.
    pub(super) fn begin_no_comment(&mut self, number: usize) {
        self.no_comments.insert(number);
    }

    /// Puts a blank line above a line.
    pub(super) fn part(&mut self, number: usize) {
        self.change(number).before.push(Added::Blank);
    }

    /// Leaves out the blank lines that were to be put above a line.
    pub(super) fn join(&mut self, number: usize) {
        let before = &mut self.change(number).before;
        before.retain(|added| !matches!(added, Added::Blank));
    }

    /// Puts a comment above a line, which ends a list even where its last term
    /// has nothing after it yet.
    pub(super) fn divide(&mut self, number: usize) {
        let fence = || Added::Fence("////".to_owned());
        let divider = [Added::Blank, fence(), fence(), Added::Blank];
        self.change(number).before.extend(divider);
    }

    /// Puts a `+` right above a line, if none is there, and takes away whatever
    /// blank line or other `+` is.
    pub(super) fn attach(&mut self, number: usize) {
        let above = self.lines.get(..number).unwrap_or_default().iter().rev();
        let gap: Vec<usize> = above
            .take_while(|line| {
                let change = self.of_lines.get(&line.number);
                matches!(line.text, "" | "+") && !self.is_part_of_a_block(line.number)
                    || change.is_some_and(|change| change.is_dropped)
            })
            .map(|line| line.number)
            .collect();
        for number in gap {
            self.drop(number);
        }
        let before = &mut self.change(number).before;
        before.retain(|added| *added != Added::Blank);
        if !before.contains(&Added::Plus) {
            before.push(Added::Plus);
        }
    }

    /// Takes so much of its indentation away from the line.
    pub(super) fn outdent(&mut self, number: usize, by: usize) {
        self.change(number).outdent = by;
    }

    /// Begins a group above a line.
    pub(super) fn begin_group(&mut self, number: usize, delimiter: String) {
        let before = &mut self.change(number).before;
        before.retain(|added| *added != Added::Blank);
        before.push(Added::Group(delimiter));
    }

    /// A delimiter of `character` that is no line of the source, so that it
    /// ends neither what is around it nor what is in it.
    fn free_fence(&mut self, character: char) -> String {
        let lines = &self.lines;
        let length = self.fences.entry(character).or_insert_with(|| {
            let runs = lines.iter().map(|line| line.text.trim_start());
            let taken: BTreeSet<usize> = runs
                .filter(|text| text.chars().all(|c| c == character))
                .map(str::len)
                .collect();
            (4..=taken.len() + 4)
                .find(|length| !taken.contains(length))
                .unwrap_or(4)
        });
        character.to_string().repeat(*length)
    }

    /// Puts lines of `character` around `lines`.
    pub(super) fn fence(&mut self, lines: &[Line<'src>], character: char) {
        let fence = self.free_fence(character);
        if let (Some(first), Some(last)) = (lines.first(), lines.last()) {
            (self.change(first.number).before).push(Added::Fence(fence.clone()));
            self.end(last.number, fence);
        }
    }

    /// Ends a block below the line.
    pub(super) fn end(&mut self, number: usize, delimiter: String) {
        self.change(number).after.push(delimiter);
    }

    /// Reports what is in the line and will not be set.
    pub(super) fn report(&mut self, construct: String, line: &Line<'_>) {
        let location = SourceLocation::new(one_based(line.number), 1);
        self.skipped.push(SkippedConstruct {
            construct,
            location,
        });
    }

    /// Writes the source out with the changes made.
    pub(super) fn write(self, source: &'src str) -> Reading<'src> {
        let mut reading = Reading {
            text: Cow::Borrowed(source),
            origins: Vec::new(),
            groups: BTreeSet::new(),
            skipped: self.skipped,
            mark: None,
        };
        if self.of_lines.is_empty() && self.no_comments.is_empty() {
            return reading;
        }
        let mut written = Written {
            text: String::with_capacity(source.len() + source.len() / 8),
            origins: Vec::new(),
            mark: free_name(source),
            is_marked: false,
            is_unread: false,
        };
        let unchanged = Change::default();
        for (number, line) in source.lines().enumerate() {
            let change = self.of_lines.get(&number).unwrap_or(&unchanged);
            for added in &change.before {
                written.line(added.as_str(), number, 0);
                if matches!(added, Added::Group(_)) {
                    (reading.groups).insert(one_based(written.origins.len() - 1));
                }
            }
            written.is_unread |= self.no_comments.contains(&number);
            if change.text == Some(Text::Term) {
                let text = line::without_terms(line.trim_start(), &format!("{{{}}}", written.mark));
                written.marked(&text, number, 0);
            } else if change.text.is_some() {
                written.marked(line.trim_start(), number, 0);
            } else if !change.is_dropped {
                let rest = line.get(change.outdent..).unwrap_or(line);
                written.source_line(rest, number, line.len() - rest.len());
            }
            for added in &change.after {
                written.line(added, number, 0);
            }
        }
        reading.text = Cow::Owned(written.text);
        reading.origins = written.origins;
        reading.mark = written.is_marked.then_some(written.mark);
        reading
    }
}

/// The source as far as it is written out.
struct Written {
    text: String,
    origins: Vec<(u32, u32)>,
    mark: String,
    is_marked: bool,
    /// Whether the parser does not look for directives here, because of a
    /// `[comment]` with no blank line after it yet.
    is_unread: bool,
}

impl Written {
    /// Writes a line of the source, which lost so many characters at its start.
    fn source_line(&mut self, line: &str, number: usize, lost: usize) {
        match line
            .strip_prefix('\\')
            .filter(|rest| line::is_directive(rest))
        {
            // Nothing takes the `\` away here.
            Some(directive) if lost == 0 && self.is_unread => self.marked(directive, number, 0),
            // It is none where it is indented, escaped or not.
            Some(_) if lost > 0 => self.marked(line, number, lost),
            None if lost > 0 && line::is_directive(line) => self.marked(line, number, lost),
            _ => self.line(line, number, lost),
        }
    }

    /// Writes a line that is nothing but text.
    fn marked(&mut self, line: &str, number: usize, lost: usize) {
        self.is_marked = true;
        self.line(&format!("{{{}}}{line}", self.mark), number, lost);
    }

    fn line(&mut self, line: &str, number: usize, lost: usize) {
        self.is_unread &= !line.is_empty();
        self.text.push_str(line);
        self.text.push('\n');
        let lost = u32::try_from(lost).unwrap_or(0);
        self.origins.push((one_based(number), lost));
    }
}

impl Added {
    fn as_str(&self) -> &str {
        match self {
            Self::Blank => "",
            Self::Plus => "+",
            Self::Group(line) | Self::Fence(line) => line,
        }
    }
}

/// A name for an attribute that the source says nothing of.
fn free_name(source: &str) -> String {
    const NAME: &str = "textmark";
    let source = source.to_lowercase();
    let taken: BTreeSet<u64> = (source.match_indices(NAME))
        .filter_map(|(at, _)| {
            let after = source.get(at + NAME.len()..)?;
            let digits = after.trim_start_matches(|c: char| c.is_ascii_digit());
            after.strip_suffix(digits)?.parse().ok()
        })
        .collect();
    let free = (0..).zip(&taken).find(|(number, taken)| number != *taken);
    let free = free.map_or(taken.len() as u64, |(number, _)| number);
    format!("{NAME}{free}")
}

/// The number of a line as a person counts.
fn one_based(number: usize) -> u32 {
    u32::try_from(number + 1).unwrap_or(u32::MAX)
}
