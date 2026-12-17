//! Which lines belong to a list item.
//!
//! This is Asciidoctor's `read_lines_for_list_item`, step by step, because what
//! it decides follows from the order it looks at things in.

use super::line::{self, Line, Marker, delimiter, term};

/// The lines of one item, after the line its marker is on.
pub(super) struct Item<'src> {
    /// The lines, each as it is read inside the item.
    pub(super) lines: Vec<Line<'src>>,
    /// How many lines were read, with those that are in no block.
    pub(super) read: usize,
    /// A `+` at the end, which attaches nothing.
    pub(super) idle: Option<usize>,
    /// Whether two `+` in it made text of the second, after which nothing is
    /// attached to the item.
    pub(super) is_frozen: bool,
    /// Each `+` that says nothing.
    pub(super) unread: Vec<usize>,
    /// What is declared at its end, where Asciidoctor reads no more.
    pub(super) undeclared: Vec<Line<'src>>,
    /// Each `+` that the item around this one has acted on, though what comes
    /// after it is in this one.
    pub(super) passed_on: Vec<usize>,
}

/// Whether a `+` attaches the next block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Continuation {
    Inactive,
    Active,
    /// There were two, and the second is text.
    Frozen,
}

/// What to do after a line.
enum Next {
    GoOn,
    /// The item ended before the line.
    End,
}

/// Reads the item whose marker is on the line before `lines`.
pub(super) fn read<'src>(lines: &[Line<'src>], marker: Marker<'src>, has_text: bool) -> Item<'src> {
    let mut reader = Reader {
        lines,
        at: 0,
        marker,
        held: Vec::new(),
        continuation: Continuation::Inactive,
        is_in_nested_list: false,
        detached: None,
        has_text,
        unread: Vec::new(),
        undeclared: Vec::new(),
        passed_on: Vec::new(),
    };
    while let Some(line) = lines.get(reader.at).copied() {
        reader.at += 1;
        if marker.begins(line.text) || matches!(reader.line(line), Next::End) {
            reader.at -= 1;
            break;
        }
    }
    reader.finish()
}

struct Reader<'a, 'src> {
    lines: &'a [Line<'src>],
    at: usize,
    marker: Marker<'src>,
    held: Vec<Line<'src>>,
    continuation: Continuation,
    /// Whether a list inside the item has begun, which reads its own `+`.
    is_in_nested_list: bool,
    /// The last `+` after a blank line, which is for the item itself.
    detached: Option<usize>,
    /// Whether the item has any text. Only a term can be without.
    has_text: bool,
    unread: Vec<usize>,
    undeclared: Vec<Line<'src>>,
    passed_on: Vec<usize>,
}

impl<'src> Reader<'_, 'src> {
    fn line(&mut self, line: Line<'src>) -> Next {
        let line = Line {
            continues: line.continues || line.text == "+",
            ..line
        };
        if line.continues && line.is_blank() {
            self.passed_on.push(line.number);
        }
        let before = self.held.last().copied();
        if before.is_some_and(|before| before.continues) {
            if self.continuation == Continuation::Inactive {
                self.continuation = Continuation::Active;
                self.has_text = true;
                if !self.is_in_nested_list
                    && let Some(last) = self.held.last_mut()
                {
                    *last = last.acted_on();
                }
            }
            if line.continues {
                if self.continuation == Continuation::Frozen {
                    self.unread.push(line.number);
                } else {
                    self.continuation = Continuation::Frozen;
                    self.held.push(line);
                }
                return Next::GoOn;
            }
        }

        let is_active = self.continuation == Continuation::Active;
        if let Some((end, _)) = delimiter(line.text) {
            return self.delimited(line, end);
        }
        if self.marker.is_of_a_term() && !is_active && line::is_attribute_line(line.text) {
            return self.attributes_in_a_description_list();
        }
        if is_active && !line.is_blank() {
            self.attached(line);
            return Next::GoOn;
        }
        if before.is_some_and(|before| before.is_blank()) {
            return self.after_blank_line(line);
        }
        if line.continues {
            self.has_text = true;
            self.held.push(line);
            return Next::GoOn;
        }
        if !line.is_blank() {
            self.has_text = true;
        }
        self.text_or_list(line);
        Next::GoOn
    }

    /// A delimited block is in the item only if it is attached to it.
    fn delimited(&mut self, line: Line<'src>, end: &str) -> Next {
        if self.continuation != Continuation::Active {
            return Next::End;
        }
        self.held.push(line);
        while let Some(line) = self.take() {
            self.held.push(line);
            if line.text == end {
                break;
            }
        }
        self.continuation = Continuation::Inactive;
        Next::GoOn
    }

    /// An attribute list ends a description list, unless a list of another kind
    /// comes after it.
    fn attributes_in_a_description_list(&mut self) -> Next {
        let from = self.at - 1;
        while let Some(next) = self.lines.get(self.at) {
            if delimiter(next.text).is_some() {
                break;
            }
            if next.is_blank() || line::is_attribute_line(next.text) {
                self.at += 1;
                continue;
            }
            if Marker::of(next.text).is_some() && !self.marker.begins(next.text) {
                let attributes = self.lines.get(from..self.at).unwrap_or_default();
                self.held.extend_from_slice(attributes);
                return Next::GoOn;
            }
            break;
        }
        if self.at >= self.lines.len() {
            let attributes = self.lines.get(from..).unwrap_or_default();
            self.undeclared.extend_from_slice(attributes);
            return Next::GoOn;
        }
        self.at = from + 1;
        Next::End
    }

    /// The first line of what a `+` attaches.
    fn attached(&mut self, line: Line<'src>) {
        if line::is_indented(line.text) {
            self.literal(line);
        } else if line::is_block_title(line.text)
            || line::is_attribute_line(line.text)
            || line::is_attribute_entry(line.text)
        {
            self.held.push(line);
            return;
        } else {
            self.text_or_list(line);
        }
        self.continuation = Continuation::Inactive;
    }

    /// An indented paragraph, which is read without looking into it.
    fn literal(&mut self, first: Line<'src>) {
        self.held.push(first);
        while let Some(line) = self.lines.get(self.at).copied() {
            if line.is_blank()
                || line.text == "+"
                || self.marker.is_of_a_term() && self.marker.begins(line.text)
            {
                break;
            }
            self.held.push(line);
            self.at += 1;
        }
    }

    fn after_blank_line(&mut self, mut line: Line<'src>) -> Next {
        if line.is_blank() {
            let Some(next) = (self.lines.get(self.at..))
                .and_then(|lines| lines.iter().position(|line| !line.is_blank()))
            else {
                self.at = self.lines.len() + 1;
                return Next::End;
            };
            let blank = self.lines.get(self.at..self.at + next).unwrap_or_default();
            let passed_on = blank.iter().filter(|line| line.continues);
            self.passed_on.extend(passed_on.map(|line| line.number));
            self.at += next;
            line = self.take().unwrap_or(line);
            if self.marker.begins(line.text) {
                return Next::End;
            }
        }
        if line.text == "+" {
            self.detached = Some(self.held.len());
            self.held.push(Line {
                continues: true,
                ..line
            });
            return Next::GoOn;
        }
        if !self.has_text {
            let rest = self.lines.get(self.at..).unwrap_or_default();
            if line.text.starts_with("////")
                && delimiter(line.text).is_some()
                && rest.iter().any(|end| end.text == line.text)
            {
                // Asciidoctor takes the end of this comment for the beginning
                // of one, and so loses the rest of the document.
                return Next::End;
            }
            // The blank line is not one that divides, then.
            if !self.is_in_nested_list {
                self.held.pop();
            }
            self.held.push(line);
            self.has_text = true;
            return Next::GoOn;
        }
        if let Some(is_bare_term) = nests(line.text) {
            self.held.push(line);
            self.begin_nested_list(is_bare_term);
            return Next::GoOn;
        }
        if line::is_indented(line.text) {
            self.literal(line);
            return Next::GoOn;
        }
        Next::End
    }

    /// A line of text, or the first item of a list inside this one.
    fn text_or_list(&mut self, line: Line<'src>) {
        let nested = if self.is_in_nested_list {
            term(line.text).map(|(_, _, text)| text.is_empty())
        } else {
            nests(line.text)
        };
        if let Some(is_bare_term) = nested {
            self.begin_nested_list(is_bare_term);
        }
        self.held.push(line);
    }

    fn begin_nested_list(&mut self, is_bare_term: bool) {
        self.is_in_nested_list = true;
        if is_bare_term {
            self.has_text = false;
        }
    }

    fn take(&mut self) -> Option<Line<'src>> {
        let line = self.lines.get(self.at).copied()?;
        self.at += 1;
        Some(line)
    }

    fn finish(mut self) -> Item<'src> {
        if let Some(line) = self.detached.and_then(|at| self.held.get_mut(at)) {
            *line = line.acted_on();
        }
        let mut idle = None;
        while let Some(last) = self.held.last().copied() {
            if !last.continues && !last.is_blank() {
                break;
            }
            self.held.pop();
            if last.continues {
                idle = Some(last.number);
                break;
            }
        }
        let is_frozen = self.continuation == Continuation::Frozen;
        if is_frozen && idle.is_some() {
            let above = self.held.iter().rev().take_while(|line| line.is_blank());
            self.unread.extend(above.map(|line| line.number));
        }
        let last = self.held.last().map_or(0, |line| line.number);
        self.passed_on.retain(|number| *number < last);
        Item {
            is_frozen,
            unread: self.unread,
            undeclared: self.undeclared,
            passed_on: self.passed_on,
            lines: self.held,
            read: self.at.min(self.lines.len()),
            idle,
        }
    }
}

/// Whether the line begins an item of a list that can be inside another, and if
/// so whether it is a term with nothing after it.
fn nests(line: &str) -> Option<bool> {
    match Marker::of(line)? {
        Marker::Callout => None,
        Marker::Term(_) => term(line).map(|(_, _, text)| text.is_empty()),
        _ => Some(false),
    }
}
