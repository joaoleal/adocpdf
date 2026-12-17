//! Lists, and what it takes to keep each block in the item it belongs to.

use super::{Before, Head, MOST_GROUPS, Place, Placed, Reader};
use crate::reading::extent::{after_blank_lines, end_of_list, has_text, is_adjacent};
use crate::reading::item;
use crate::reading::line::{Line, Marker};

/// How a list ended.
#[derive(Default)]
pub(super) struct ListEnd<'src> {
    /// The line of the source it begins on, with what is declared about it.
    start: usize,
    /// The line of the source that the last list in it begins on.
    last_start: usize,
    /// Its marker and those of the lists at its end, outermost first.
    open: Vec<Marker<'src>>,
    /// Whether a page break is the last thing in it.
    has_page_break: bool,
    /// Whether its last item is a term with nothing after it.
    pub(super) is_bare: bool,
    /// Whether what comes next can be more of it.
    goes_on: bool,
}

impl<'src> Reader<'_, 'src> {
    /// Reads a list, and says where it ends and how.
    pub(super) fn list(
        &mut self,
        block: &Placed<'_, 'src>,
        marker: Marker<'src>,
        head: &Head<'_, 'src>,
        before: &Before<'src>,
    ) -> (usize, Before<'src>) {
        let Placed { lines, place, .. } = *block;
        if place.open.contains(&marker) {
            // It is all that is left, or the list around it would go on.
            self.attach(block, before);
            self.group(block, lines.len());
            return (lines.len(), Before::Other);
        }
        let is_under_text = matches!(before, Before::Nothing)
            && !head.has_entry
            && (place.is_text
                || !place.is_adjacent && place.open.len() == 1
                || !place.list.is_some_and(Marker::is_of_a_term));
        // A comment can take the place of an item's text.
        let is_below_comment = place.is_text && !block.is_text;
        match before {
            Before::List(_) if block.is_in_open_list() => {
                self.attach(block, before);
                if head.is_interrupted {
                    let end = end_of_list(lines, block.first, marker);
                    self.group(block, end);
                    return (end, Before::Other);
                }
            }
            Before::List(list) if list.goes_on_with(marker) => {}
            Before::List(list) if list.ends_at_page_break_in(marker) => {
                // The reference ends every list here. The author wrote it in
                // the item above, and it stays there.
                let outer = list.outer();
                let begins_outer = |line: &Line<'src>| outer.iter().any(|m| m.begins(line.text));
                let rest = lines.get(block.first..).unwrap_or_default();
                let end = (rest.iter().position(begins_outer)).map_or_else(
                    || end_of_list(lines, block.first, marker),
                    |at| block.first + at,
                );
                if self.enclose(block, list, list.last_start, place.items + outer.len()) {
                    self.changes.attach(block.number());
                }
                self.group(block, end);
                let list = ListEnd {
                    start: list.start,
                    open: outer.to_vec(),
                    goes_on: true,
                    ..ListEnd::default()
                };
                return (end, Before::List(list));
            }
            Before::List(list) if list.takes_in(marker, head, block) => {
                let end = end_of_list(lines, block.first, marker);
                self.group(block, end);
                return (end, Before::Other);
            }
            _ if head.is_interrupted => {
                // Right in an item, the parser would make a paragraph of it.
                let end = end_of_list(lines, block.first, marker);
                self.group(block, end);
                return (end, Before::Other);
            }
            _ if (head.declares || head.has_entry) && (!is_under_text || is_below_comment)
                || block.is_in_open_list() && self.changes.is_attached(block.number()) =>
            {
                self.attach(block, before);
            }
            _ => {}
        }
        self.items(block, marker)
    }

    /// Puts what is between the block and the line `end` in a block of its own,
    /// so that the parser does not take a list in it for the one around it.
    fn group(&mut self, block: &Placed<'_, 'src>, end: usize) {
        let Placed {
            lines,
            start,
            place,
            ..
        } = *block;
        let held = lines.get(start..end).unwrap_or_default();
        let Some(length) =
            (self.free_lengths.get(place.groups)).filter(|_| place.groups < MOST_GROUPS)
        else {
            self.report_too_deep(block);
            return;
        };
        let delimiter = "=".repeat(*length);
        self.attach(block, &Before::Nothing);
        self.changes.begin_group(block.number(), delimiter.clone());
        for line in held {
            if line.continues && line.is_blank() {
                // An item around it has acted on it, but the parser would do so
                // again.
                self.changes.blank(line.number);
            }
        }
        let place = Place {
            list: place.list,
            groups: place.groups + 1,
            ..place.inside()
        };
        self.blocks(held, &place);
        let last = (held.iter())
            .rfind(|line| !line.is_blank() || self.changes.is_part_of_a_block(line.number));
        let last = last.map_or_else(|| block.number(), |line| line.number);
        self.changes.end(last, delimiter);
    }

    fn report_too_deep(&mut self, block: &Placed<'_, 'src>) {
        if let Some(line) = block.lines.get(block.start) {
            let construct = "block inside too many lists to be set where it belongs";
            self.changes.report(construct.to_owned(), line);
        }
    }

    /// Reads the items of a list, and says where it ends and how.
    fn items(&mut self, block: &Placed<'_, 'src>, marker: Marker<'src>) -> (usize, Before<'src>) {
        let Placed { lines, place, .. } = *block;
        let mut open = place.open.clone();
        open.push(marker);
        let mut at = block.first;
        let mut last = Before::Other;
        let mut is_bare = false;
        // What the first line begins is an item, whatever goes on the list.
        while let Some(line) =
            (lines.get(at)).filter(|line| at == block.first || marker.begins(line.text))
        {
            let has_text = has_text(line.text);
            if line.text.trim_start().starts_with("//") {
                self.changes.mark_as_text(line.number);
            }
            let item = item::read(lines.get(at + 1..).unwrap_or_default(), marker, has_text);
            self.around_item(&item);
            let is_adjacent = is_adjacent(&item.lines);
            let place = Place {
                list: Some(marker),
                open: open.clone(),
                // A comment above it is no blank line to Asciidoctor.
                is_text: if marker.is_of_a_term() {
                    !has_text && item.lines.first().is_some_and(|line| !line.is_blank())
                } else {
                    is_adjacent
                },
                is_adjacent,
                groups: place.groups,
                items: place.items + 1,
                nesting: place.nesting + 1,
                has_sections: false,
            };
            last = self.blocks(&item.lines, &place);
            is_bare = match &last {
                // A comment in it leaves nothing after the term either.
                Before::Nothing => !has_text,
                Before::List(nested) => nested.is_bare,
                _ => false,
            };
            self.idle_continuation(&item, is_bare, place.groups > 0);
            at = after_blank_lines(lines, at + 1 + item.read);
            self.above_next_item(lines, at, marker, open.len() > 1);
        }
        let mut end = ListEnd {
            start: block.number(),
            last_start: block.number(),
            open: vec![marker],
            has_page_break: matches!(last, Before::PageBreak),
            is_bare,
            goes_on: false,
        };
        if let Before::List(last) = last {
            end.last_start = last.last_start;
            end.open.extend(last.open);
            end.has_page_break = last.has_page_break;
        }
        (at, Before::List(end))
    }

    /// Does what has to be done to the lines of an item that are in no block.
    fn around_item(&mut self, item: &item::Item<'src>) {
        for number in &item.unread {
            self.changes.drop(*number);
        }
        for number in &item.passed_on {
            // With a blank line above, it would be for the item around.
            self.changes.drop_blank_lines_above(*number);
        }
        self.leave_out_declarations(&item.undeclared);
    }

    /// Takes away a `+` at the end of an item where the parser would make
    /// something of it. `is_bare` says whether nothing is after a term there.
    fn idle_continuation(&mut self, item: &item::Item<'src>, is_bare: bool, is_in_group: bool) {
        let Some(number) = item.idle else {
            return;
        };
        let is_followed = item.is_frozen && self.changes.has_text_after(number);
        if is_in_group || is_followed {
            self.changes.blank(number);
        } else if !is_bare
            || !self.changes.is_followed(number)
            || self.changes.is_second_continuation(number)
        {
            self.changes.drop_idle(number);
        }
    }

    /// Takes away what would end the list before the item at `at`.
    fn above_next_item(
        &mut self,
        lines: &[Line<'src>],
        at: usize,
        marker: Marker<'src>,
        is_nested: bool,
    ) {
        let Some(next) = lines.get(at).filter(|next| marker.begins(next.text)) else {
            return;
        };
        let gap = lines.get(..at).unwrap_or_default().iter().rev();
        if (gap.take_while(|line| line.is_blank())).any(|line| line.continues)
            || self.changes.continuations_above(next.number) > 1
            || is_nested && self.changes.is_attached(next.number)
        {
            self.changes.drop_gap_above(next.number);
            self.changes.part(next.number);
        } else if is_nested {
            self.changes.keep_one_blank_line_above(next.number);
        }
    }

    /// Attaches a block to the item it is in, if it is in one.
    ///
    /// A list before it in the same item is put in a group, because the block
    /// would otherwise be attached to an item of that.
    pub(super) fn attach(&mut self, block: &Placed<'_, 'src>, before: &Before<'src>) {
        if !block.is_in_open_list() {
            return;
        }
        if let Before::List(list) = before
            && !self.enclose(block, list, list.start, block.place.items)
        {
            return;
        }
        self.changes.attach(block.number());
    }

    /// Puts what is between the line `from` of the source and the block in a
    /// group of its own, in an item that so many are around. If there are too
    /// many of them, says no.
    fn enclose(
        &mut self,
        block: &Placed<'_, 'src>,
        list: &ListEnd<'src>,
        from: usize,
        items: usize,
    ) -> bool {
        let Some(length) = self.free_lengths.get(MOST_GROUPS + items).copied() else {
            // The parser itself knows a `+` after a blank line for one that is
            // for the item around the last.
            let is_right = list.open.len() == 1 && !list.is_bare;
            if !is_right || !self.changes.is_detached(block.number()) {
                self.report_too_deep(block);
            }
            return false;
        };
        let mut above = block.lines.get(..block.start).unwrap_or_default().iter();
        let end = above.rfind(|line| {
            !line.is_blank() && line.text != "+" || self.changes.is_part_of_a_block(line.number)
        });
        let end = end.map_or(from, |line| line.number);
        let delimiter = "=".repeat(length);
        self.changes.attach(from);
        self.changes.begin_group(from, delimiter.clone());
        self.changes.end(end, delimiter);
        true
    }
}

impl<'src> ListEnd<'src> {
    /// Whether the parser would take a list with this marker after this one for
    /// more of it, or for something in it.
    fn takes_in(
        &self,
        marker: Marker<'src>,
        head: &Head<'_, 'src>,
        block: &Placed<'_, 'src>,
    ) -> bool {
        self.open.contains(&marker) || head.declares && (self.is_bare || !block.is_apart)
    }

    /// The markers of the lists around the last one in it.
    fn outer(&self) -> &[Marker<'src>] {
        self.open.split_last().map_or(&[], |(_, outer)| outer)
    }

    /// Whether an item with this marker is the next one of this list.
    fn goes_on_with(&self, marker: Marker<'src>) -> bool {
        self.goes_on && self.open.contains(&marker)
    }

    /// Whether a list with this marker is the last one in this, and ends with a
    /// page break.
    fn ends_at_page_break_in(&self, marker: Marker<'src>) -> bool {
        self.has_page_break && !self.outer().is_empty() && self.open.last() == Some(&marker)
    }
}
