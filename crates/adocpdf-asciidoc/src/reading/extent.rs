//! Where things in the source begin and end.

use super::item;
use super::line::{self, Line, Marker, delimiter, term};
use super::style::ADMONITIONS;

/// How many lines the document's header has.
pub(super) fn header_length(lines: &[Line<'_>]) -> usize {
    let mut at = after_blank_lines(lines, 0);
    while let Some(line) = lines.get(at)
        && (line::is_line_comment(line.text)
            || line::is_attribute_entry(line.text)
            || line::is_attribute_line(line.text))
    {
        at = after_blank_lines(lines, at + 1);
    }
    if !(lines.get(at)).is_some_and(|line| line.text.starts_with("= ")) {
        return 0;
    }
    let rest = lines.get(at..).unwrap_or_default();
    at + rest.iter().take_while(|line| !line.is_blank()).count()
}

/// Where the first line from `at` on is that is not blank.
pub(super) fn after_blank_lines(lines: &[Line<'_>], at: usize) -> usize {
    let blank = lines.iter().skip(at).take_while(|line| line.is_blank());
    (at + blank.count()).min(lines.len())
}

/// Where the comment at `at` ends, if one is there.
pub(super) fn end_of_comment(lines: &[Line<'_>], at: usize) -> Option<usize> {
    let text = lines.get(at)?.text;
    if line::is_line_comment(text) {
        return Some(at + 1);
    }
    let (end, _) = delimiter(text).filter(|_| text.starts_with("////"))?;
    Some((end_of_delimited(lines, at, end) + 1).min(lines.len()))
}

/// Where the attribute entry at `at` ends, which can go on after a line.
pub(super) fn end_of_entry(lines: &[Line<'_>], mut at: usize) -> usize {
    while (lines.get(at)).is_some_and(|line| line.text.ends_with([' ', '\\', '+']))
        && (lines.get(at))
            .is_some_and(|line| [" \\", " +"].iter().any(|end| line.text.ends_with(end)))
        && (lines.get(at + 1)).is_some_and(|line| !line.is_blank())
    {
        at += 1;
    }
    at + 1
}

/// The line that ends the delimited block that begins at `at`, or where there
/// are no more.
pub(super) fn end_of_delimited(lines: &[Line<'_>], at: usize, end: &str) -> usize {
    (lines.iter().enumerate().skip(at + 1))
        .find(|(_, line)| line.text == end)
        .map_or(lines.len(), |(at, _)| at)
}

/// Where a list ends that begins at `at`.
pub(super) fn end_of_list<'src>(
    lines: &[Line<'src>],
    mut at: usize,
    marker: Marker<'src>,
) -> usize {
    while let Some(line) = lines.get(at) {
        let rest = lines.get(at + 1..).unwrap_or_default();
        let item = item::read(rest, marker, has_text(line.text));
        at = after_blank_lines(lines, at + 1 + item.read);
        if !(lines.get(at)).is_some_and(|next| marker.begins(next.text)) {
            break;
        }
    }
    at
}

/// Whether the item that begins on this line has text on it. Only a term can be
/// without.
pub(super) fn has_text(line: &str) -> bool {
    !matches!(Marker::of(line), Some(Marker::Term(_)))
        || term(line).is_none_or(|(_, _, text)| !text.is_empty())
}

/// Whether what an item holds begins right under its marker.
pub(super) fn is_adjacent(lines: &[Line<'_>]) -> bool {
    (lines.iter().find(|line| !line::is_line_comment(line.text)))
        .is_some_and(|line| !line.is_blank())
}

/// The indentation that all of the lines have.
pub(super) fn least_indentation(lines: &[Line<'_>]) -> usize {
    (lines.iter().map(|line| line::indentation(line.text)))
        .min()
        .unwrap_or(0)
}

/// Whether no block comes in these lines, which are then left out.
pub(super) fn is_idle(lines: &[Line<'_>]) -> bool {
    let mut at = 0;
    while let Some(line) = lines.get(at) {
        at = if let Some(end) = end_of_comment(lines, at) {
            end
        } else if line.is_blank()
            || line.text == "+"
            || line::is_attribute_line(line.text)
            || line::is_block_title(line.text)
            || line::is_attribute_entry(line.text)
        {
            at + 1
        } else {
            return false;
        };
    }
    true
}

/// Whether a counter goes on in these lines.
pub(super) fn is_counted(lines: &[Line<'_>]) -> bool {
    lines.iter().any(|line| line.text.contains("{counter"))
}

/// Whether the first of these lines is indented.
pub(super) fn begins_indented(lines: &[Line<'_>]) -> bool {
    (lines.first()).is_some_and(|line| line::is_indented(line.text))
}

/// Whether the paragraph says itself that it is a note or a quotation.
pub(super) fn is_note_or_quote(lines: &[Line<'_>]) -> bool {
    let mut said = (lines.iter().map(|line| line.text)).filter(|text| !line::is_line_comment(text));
    let Some(first) = said.next() else {
        return false;
    };
    let is_note = first
        .split_once(':')
        .is_some_and(|(label, text)| ADMONITIONS.contains(&label) && text.starts_with([' ', '\t']));
    let (last, above) = (said.next_back(), said.next_back().unwrap_or(first));
    let is_quote = first.starts_with('"')
        && above.ends_with('"')
        && last.is_some_and(|last| last.starts_with("-- "));
    is_note || is_quote || first.starts_with("> ")
}
