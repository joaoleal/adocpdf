//! What the parser has to see to settle conditionals as Asciidoctor does.
//!
//! It settles them line by line, before it knows what block a line is in. So it
//! can take a line for the beginning of a comment, in which it settles none, or
//! for an attribute that a conditional asks for, and be wrong.

use std::collections::BTreeMap;

use super::extent::{end_of_delimited, has_text, header_length};
use super::item;
use super::line::{self, Holds, Line, Marker, delimiter};
use super::lines_of;
use super::style::{holds_with, is_code_style};

/// A source in which the parser finds the comments and the attributes that
/// Asciidoctor does, and what was done to it for that. Lines are counted from
/// one.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Commented {
    pub(crate) text: String,
    /// The lines of the text that are not in the source, in order.
    added: Vec<usize>,
    /// The lines of the source that the text has something else for, and what
    /// each says if it is left.
    hidden: BTreeMap<usize, String>,
}

/// The lines of the source that are left once its conditionals are settled, and
/// what each says then.
pub(crate) type Settled = BTreeMap<usize, String>;

/// Where a line is.
#[derive(Debug)]
struct Place<'src> {
    /// The lines that are left, and which of them is the next.
    lines: Vec<Line<'src>>,
    at: usize,
    /// The blocks around it that hold others, outermost first. The first is the
    /// document.
    open: Vec<Open<'src>>,
    within: Within<'src>,
    /// What was declared above the comment that this is in, and still is after
    /// it.
    declared: Option<Within<'src>>,
    /// Whether what is declared here is about the text of an item, above which
    /// nothing sets an attribute.
    is_item_text: bool,
    /// Whether Asciidoctor sees with it that the item is over.
    ended_item: bool,
}

/// A block that holds others.
#[derive(Debug)]
struct Open<'src> {
    /// The line that ends it, and which of the lines that are left that is.
    end: Option<&'src str>,
    ends_at: usize,
    /// Where the item ends that is being read in it, if one is.
    item: Option<usize>,
    /// Whether that is a term with its text.
    is_of_a_term: bool,
    /// Whether what comes after the item is being read already.
    is_past_item: bool,
}

/// What a line is in, apart from blocks that hold others.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Within<'src> {
    /// Where a block can begin.
    #[default]
    Other,
    /// In a paragraph.
    Text,
    /// Under the marker of an item that has text on its line.
    Item,
    /// Under the marker of one that has none, whose text is still to come.
    EmptyItem,
    /// Between what is declared about a block and the block, with its style.
    Declared(Option<&'src str>),
    /// In a paragraph that is a comment.
    Comment,
    /// In a paragraph of code.
    Code,
    /// In a block that ends with this line, and whether that is a comment.
    Block(&'src str, bool),
}

impl Commented {
    /// The parser has a comment from a `[comment]` to the next blank line, and
    /// from one `////` to the next. To Asciidoctor a `[comment]` makes one of
    /// nothing but a paragraph, which can end before that, or an open block,
    /// and in code neither says anything.
    ///
    /// It has an attribute wherever a blank line is above one, and nowhere else.
    /// Under a heading or a block it is one too, and in code it never is. In any
    /// other block it is set only after all of the conditionals there.
    ///
    /// A line that a conditional leaves out is in no block and ends none. Which
    /// lines those are is in `settled`, if it is known.
    pub(crate) fn of(source: &str, settled: Option<&Settled>) -> Self {
        let mut commented = Self::default();
        let mut held_back = Vec::new();
        let written = lines_of(source);
        let header = header_length(&written);
        let mut place = Place::before(left_of(&written, settled));
        for (number, line) in (1..).zip(source.lines()) {
            let is_directive = line::is_conditional(line);
            let read = place.take(number);
            if read.is_none() && !is_directive {
                commented.write(line);
                continue;
            }
            let before = place.within;
            // What is left of a conditional was settled before the attribute.
            let is_settled = is_directive && read.is_some() && place.ended_item;
            if !place.is_held_back() && !is_settled && !held_back.is_empty() {
                commented.set(number, std::mem::take(&mut held_back));
                // The parser forgets it at the blank line.
                commented.go_on_with_comment(number, before);
            }
            let mut instead = None;
            if let Some(read) = read.filter(|_| number > header) {
                if let Some(end) = place.missing_above(read) {
                    commented.add(number, end);
                }
                let is_held_back = place.is_held_back() && place.is_entry(read);
                let is_inside = place.is_inside();
                place.follow(read);
                if is_held_back {
                    held_back.push(read);
                    instead = Some("-");
                } else if is_inside && looks_like_a_comment(read) {
                    instead = Some("-");
                } else {
                    instead = (before.hidden_as(read, place.within))
                        .filter(|text| !is_directive || *text == "-");
                }
                if instead.is_some() {
                    commented.hidden.insert(number, read.to_owned());
                }
            }
            match (instead, line.split_once('[')) {
                // The condition is still to be settled.
                (Some(text), Some((asked, _))) if is_directive => {
                    commented.write(&format!("{asked}[{text}]"));
                }
                _ => commented.write(instead.unwrap_or(line)),
            }
            if place.is_inside() {
                continue;
            }
            let declared = Within::Declared(Some("comment"));
            let is_still_declared = before == declared
                && (is_directive || line::is_attribute_entry(line))
                || matches!(before, Within::Block(_, true));
            if is_still_declared && place.within == declared {
                // The parser forgets what is declared above one of these.
                commented.go_on_with_comment(number + 1, declared);
            } else if is_directive && before == declared && place.within == Within::Comment {
                // And does not know that the paragraph has begun.
                commented.go_on_with_comment(number + 1, place.within);
            }
        }
        commented
    }

    fn write(&mut self, line: &str) {
        self.text.push_str(line);
        self.text.push('\n');
    }

    /// Adds a line above a line of the source.
    fn add(&mut self, number: usize, line: &str) {
        self.added.push(number + self.added.len());
        self.write(line);
    }

    /// Sets the attributes above a line of the source.
    fn set(&mut self, number: usize, entries: Vec<&str>) {
        for entry in entries {
            self.add(number, "");
            self.add(number, entry);
        }
    }

    /// Declares a comment once more above a line of the source, if one is
    /// declared there or its paragraph goes on.
    fn go_on_with_comment(&mut self, number: usize, within: Within<'_>) {
        let is_in_paragraph = within == Within::Comment;
        if is_in_paragraph || within == Within::Declared(Some("comment")) {
            self.add(number, "[comment]");
        }
        if is_in_paragraph {
            self.add(number, "-");
        }
    }

    /// The line of the source that a line of the text is. There is none for a
    /// line that was added.
    pub(crate) fn origin_of(&self, line: usize) -> Option<usize> {
        let above = self.added.partition_point(|added| *added < line);
        (self.added.get(above) != Some(&line)).then(|| line - above)
    }

    /// What this line of the source says, if the text has something else for it.
    pub(crate) fn hidden(&self, line: usize) -> Option<&str> {
        self.hidden.get(&line).map(String::as_str)
    }
}

/// The lines that are in the document once its conditionals are settled, or all
/// that could be if that is not known yet.
fn left_of<'src>(written: &[Line<'src>], settled: Option<&'src Settled>) -> Vec<Line<'src>> {
    let left = |line: &Line<'src>| {
        let left = settled.and_then(|settled| settled.get(&(line.number + 1)));
        let text = if line::is_conditional(line.text) {
            left?.trim_end()
        } else {
            (settled.is_none() || left.is_some()).then_some(line.text)?
        };
        Some(Line { text, ..*line })
    };
    written.iter().filter_map(left).collect()
}

impl Within<'_> {
    /// What the parser has to see instead of a line between here and `after`,
    /// so that it does not take it for what it is not.
    fn hidden_as(self, line: &str, after: Self) -> Option<&'static str> {
        let is_declared = self == Self::Declared(Some("comment"));
        let is_hidden = match (self, after) {
            // In a comment block too, which the parser does not know for one if
            // a blank line is above it.
            (Self::Code | Self::Block(..), Self::Code | Self::Block(..)) => {
                looks_like_a_comment(line) || line::is_attribute_entry(line)
            }
            (Self::Text | Self::EmptyItem, Self::Text) => line::is_attribute_entry(line),
            (_, Self::Comment) => is_declared && line.starts_with('\\'),
            _ => false,
        };
        if is_hidden {
            Some("-")
        } else {
            // The comment is still to come, which the parser forgets.
            (is_declared && (line.is_empty() || line::is_line_comment(line))).then_some("[]")
        }
    }
}

impl<'src> Place<'src> {
    /// The place before all of the lines.
    fn before(lines: Vec<Line<'src>>) -> Self {
        Self {
            open: vec![Open {
                end: None,
                ends_at: lines.len(),
                item: None,
                is_of_a_term: false,
                is_past_item: false,
            }],
            lines,
            at: 0,
            within: Within::Other,
            declared: None,
            is_item_text: false,
            ended_item: false,
        }
    }

    /// Goes to the line with this number, if it is left.
    fn take(&mut self, number: usize) -> Option<&'src str> {
        let line = self.lines.get(self.at)?;
        if line.number + 1 != number {
            return None;
        }
        let text = line.text;
        self.ended_item = false;
        let is_past = |open: &Open<'_>| {
            !open.is_past_item && open.item.is_some_and(|end| end <= self.at) && !text.is_empty()
        };
        if let Some(around) = self.open.iter().position(is_past) {
            // Whatever is open in an item ends with it.
            self.open.truncate(around + 1);
            self.within = Within::Other;
            self.is_item_text = false;
        }
        for open in &mut self.open {
            let is_past = open.item.is_some_and(|end| end <= self.at) && !text.is_empty();
            open.is_past_item |= is_past;
            // Below a term, Asciidoctor looks behind what is declared there for
            // what it is about before it ends the item.
            if is_past && !(open.is_of_a_term && line::is_attribute_line(text)) {
                open.item = None;
                open.is_past_item = false;
                self.ended_item = true;
            }
        }
        self.at += 1;
        Some(text)
    }

    /// Whether Asciidoctor settles the conditionals further down before it sets
    /// an attribute here, which it does in a block and in an item.
    fn is_held_back(&self) -> bool {
        self.open.len() > 1 || self.open.iter().any(|open| open.item.is_some())
    }

    /// Whether this is in a block or an item, where Asciidoctor settles every
    /// conditional before it looks for comments.
    fn is_inside(&self) -> bool {
        self.open.len() > 1
            || (self.open.iter()).any(|open| open.item.is_some() && !open.is_past_item)
    }

    /// Whether the line sets an attribute if it is one that could.
    fn is_entry(&self, line: &str) -> bool {
        matches!(
            self.within,
            Within::Other | Within::Declared(_) | Within::Item
        ) && !self.is_item_text
            && line::is_attribute_entry(line)
            && !line.ends_with('\\')
    }

    fn is_in_item(&self) -> bool {
        self.open.last().is_some_and(|open| open.item.is_some())
    }

    /// What the parser has to have above this line: what ends a comment that is
    /// over, or a blank line for it to look for an attribute.
    fn missing_above(&self, line: &str) -> Option<&'src str> {
        if self.is_inside() {
            return None;
        }
        match self.within {
            Within::Declared(Some("comment")) => {
                let is_entry = !self.is_item_text && line::is_attribute_entry(line);
                (begins_no_comment(line) || is_entry).then_some("")
            }
            Within::Comment => (line == "+" || line::interrupts(line)).then_some(""),
            Within::Other | Within::Declared(_) if !self.is_held_back() => {
                line::is_attribute_entry(line).then_some("")
            }
            _ => None,
        }
    }

    /// Moves past a line.
    fn follow(&mut self, line: &'src str) {
        if let Some(ended) = self.open.iter().position(|open| open.end == Some(line)) {
            self.open.truncate(ended);
            self.within = Within::Other;
            self.is_item_text = false;
            return;
        }
        let is_over = line.is_empty() || line == "+";
        let is_item_text = self.is_item_text;
        self.is_item_text &= !is_over || self.awaits_item_text(line);
        self.within = match self.within {
            Within::Block(end, _) if line == end => self.declared.take().unwrap_or_default(),
            Within::EmptyItem if line.is_empty() => return,
            Within::EmptyItem if line::is_attribute_entry(line) || line::is_block_title(line) => {
                Within::Text
            }
            Within::Item if line::is_attribute_entry(line) => return,
            Within::Code | Within::Comment | Within::Text if line.is_empty() => Within::Other,
            Within::Block(..) => return,
            Within::EmptyItem if line::is_line_comment(line) => return,
            Within::Declared(_)
                if line == "+" && self.is_in_item() && !self.is_below_a_continuation() =>
            {
                return;
            }
            Within::Declared(style) if line == "+" => self.begin(line, style),
            _ if line == "+" && !self.is_in_item() => Within::Text,
            Within::Code | Within::Comment | Within::Text if is_over => Within::Other,
            // It attaches what comes next. A second one is text.
            Within::Item | Within::EmptyItem | Within::Other
                if line == "+" && !self.is_below_a_continuation() =>
            {
                Within::Other
            }
            Within::Code => return,
            Within::Text if self.begins_item(line) => self.begin(line, None),
            Within::Comment | Within::Text if !line::interrupts(line) => {
                // What comes after this is the next block in the item.
                self.is_item_text &= line::is_line_comment(line);
                return;
            }
            Within::Declared(style) if line::is_attribute_line(line) => {
                Within::Declared(line::style_of(line).or(style))
            }
            Within::Declared(None) if is_item_text && line::is_attribute_entry(line) => {
                Within::Text
            }
            Within::Declared(style) if is_item_text && line::is_attribute_entry(line) => {
                self.begin(line, style)
            }
            Within::Declared(_) if line::is_above_block(line) && !line.starts_with("////") => {
                return;
            }
            Within::Declared(style) => {
                let declared = self.within;
                let begun = self.begin(line, style);
                let is_comment = matches!(begun, Within::Block(..)) && line.starts_with("//");
                self.declared = is_comment.then_some(declared);
                begun
            }
            _ if line::is_attribute_line(line) => Within::Declared(line::style_of(line)),
            _ => self.begin(line, None),
        };
    }

    /// Whether the text of an item can still come after this blank line or `+`.
    fn awaits_item_text(&self, line: &str) -> bool {
        match self.within {
            Within::EmptyItem => line != "+",
            Within::Declared(_) => true,
            _ => false,
        }
    }

    /// Whether a `+` is right above the line that was taken.
    fn is_below_a_continuation(&self) -> bool {
        let above = self.at.checked_sub(2).and_then(|at| self.lines.get(at));
        above.is_some_and(|above| above.text == "+")
    }

    /// Whether an item begins here in what looks like a paragraph: one of the
    /// list that the paragraph is in.
    fn begins_item(&self, line: &str) -> bool {
        self.is_in_item() && Marker::of(line).is_some()
    }

    /// What the line is in that follows the first line of a block.
    fn begin(&mut self, line: &'src str, style: Option<&str>) -> Within<'src> {
        let is_comment = style == Some("comment");
        self.is_item_text = false;
        if let Some((end, holds)) = delimiter(line) {
            if holds_with(holds, line, style) == Holds::Lines {
                let is_comment = line.starts_with("//") || is_comment && line == "--";
                return Within::Block(end, is_comment);
            }
            let around = self.open.last().map_or(self.lines.len(), |open| {
                open.item
                    .map_or(open.ends_at, |item| item.min(open.ends_at))
            });
            let inside = self.lines.get(..around).unwrap_or_default();
            self.open.push(Open {
                end: Some(end),
                ends_at: end_of_delimited(inside, self.at - 1, end),
                item: None,
                is_of_a_term: false,
                is_past_item: false,
            });
            return Within::Other;
        }
        match style {
            Some("comment") if !begins_no_comment(line) => Within::Comment,
            Some(style) if !is_comment && is_code_style(style) && !line::is_heading(line) => {
                Within::Code
            }
            _ if line::is_heading(line)
                || line::is_whole_block(line)
                || line::is_above_block(line) =>
            {
                Within::Other
            }
            _ => Marker::of(line).map_or(Within::Text, |marker| self.begin_item(line, marker)),
        }
    }

    /// Finds where the item ends that begins on this line, unless it is in one
    /// that is being read already.
    fn begin_item(&mut self, line: &'src str, marker: Marker<'src>) -> Within<'src> {
        let has_text = has_text(line);
        if let Some(open) = self.open.last_mut()
            && open.item.is_none()
        {
            let rest = self.lines.get(self.at..open.ends_at).unwrap_or_default();
            open.is_of_a_term = marker.is_of_a_term();
            open.item = Some(self.at + item::read(rest, marker, has_text).read);
        }
        self.is_item_text = !(marker.is_of_a_term() && has_text);
        match (marker.is_of_a_term(), has_text) {
            (true, true) => Within::Item,
            (_, false) => Within::EmptyItem,
            _ => Within::Text,
        }
    }
}

/// Whether the parser takes the line for the beginning of a comment wherever it
/// is.
pub(super) fn looks_like_a_comment(line: &str) -> bool {
    line::style_of(line) == Some("comment")
        || line.starts_with("////") && line.chars().all(|character| character == '/')
}

/// Whether the block that begins on this line is none that a style can make a
/// comment of.
pub(super) fn begins_no_comment(line: &str) -> bool {
    line::is_heading(line)
        || line::is_whole_block(line)
        || Marker::of(line).is_some()
        || line != "--" && delimiter(line).is_some() && !line.starts_with("//")
}
