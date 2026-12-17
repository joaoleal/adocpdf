//! Where each block of the source begins and ends for Asciidoctor, and what the
//! parser needs to see there to agree.
//!
//! This follows Asciidoctor's `next_block`, as far as it takes to know where
//! lists, items and the paragraphs in them end.

mod lists;

use std::collections::BTreeSet;
use std::ops::Range;

use self::lists::ListEnd;
use super::changes::Changes;
use super::comments::{begins_no_comment, looks_like_a_comment};
use super::extent::{
    after_blank_lines, begins_indented, end_of_comment, end_of_delimited, end_of_entry,
    header_length, is_counted, is_idle, is_note_or_quote, least_indentation,
};
use super::line::{self, Holds, Line, Marker, delimiter};
use super::style::{
    self, holds_items_as_text, is_code_style, is_paragraph_style, makes_another_of_text,
};

/// How many groups can be inside one another, of either kind. The parser stops
/// reading at a depth of 32 blocks, and each of these takes two or three.
const MOST_GROUPS: usize = 8;

/// How many blocks inside one another are looked into. It is more than the
/// parser reads.
const MOST_NESTING: usize = 64;

/// Reads the blocks of a whole document.
pub(super) fn read<'src>(lines: &[Line<'src>], changes: &mut Changes<'src>) {
    let mut reader = Reader {
        free_lengths: free_lengths(lines),
        changes,
    };
    let body = lines.get(header_length(lines)..).unwrap_or_default();
    let place = Place {
        has_sections: true,
        ..Place::default()
    };
    reader.blocks(body, &place);
}

/// Where the blocks being read are.
#[derive(Debug, Clone, Default)]
struct Place<'src> {
    /// The list that Asciidoctor has them in an item of.
    list: Option<Marker<'src>>,
    /// The lists the parser has them in an item of, outermost first. It is
    /// empty where a group is around them.
    open: Vec<Marker<'src>>,
    /// Whether the first of them is the text of the item.
    is_text: bool,
    /// Whether the first of them is right under the marker.
    is_adjacent: bool,
    /// Whether a heading begins a section.
    has_sections: bool,
    /// How many lists were put in a group around them.
    groups: usize,
    /// How many items are around them.
    items: usize,
    /// How many blocks are around them.
    nesting: usize,
}

impl Place<'_> {
    /// The inside of a block that is here.
    fn inside(&self) -> Self {
        Self {
            groups: self.groups,
            items: self.items,
            nesting: self.nesting + 1,
            ..Self::default()
        }
    }
}

/// A block among the others in its place.
#[derive(Clone, Copy)]
struct Placed<'a, 'src> {
    lines: &'a [Line<'src>],
    /// Where what is declared about it begins.
    start: usize,
    /// Its first line.
    first: usize,
    /// Whether a blank line is above it, or a `+` that was acted on.
    is_apart: bool,
    /// Whether it is the text of an item.
    is_text: bool,
    place: &'a Place<'src>,
}

impl<'a, 'src> Placed<'a, 'src> {
    /// The lines that declare something about it.
    fn declared(&self) -> &'a [Line<'src>] {
        (self.lines.get(self.start..self.first)).unwrap_or_default()
    }

    /// The number of the line where what is declared about it begins.
    fn number(&self) -> usize {
        self.lines.get(self.start).map_or(0, |line| line.number)
    }

    /// Whether it is in an item of a list, for the parser as well.
    fn is_in_open_list(&self) -> bool {
        !self.place.open.is_empty()
    }
}

/// What is declared about a block on the lines above it.
#[derive(Default)]
struct Head<'a, 'src> {
    /// The line it begins on.
    from: usize,
    style: Option<&'src str>,
    /// How far it asks to be indented.
    indent: Option<usize>,
    /// Its titles, of which only the last is set.
    titles: Vec<&'a Line<'src>>,
    /// Whether anything is.
    declares: bool,
    /// Whether an attribute is set in an item before the block.
    has_entry: bool,
    /// Whether one is set after something is declared.
    is_interrupted: bool,
}

/// What a block is, as far as its first line says.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Is {
    Heading,
    List,
    /// A break or a macro, all of it on one line.
    Line,
    Other,
}

impl Is {
    /// What it is called in a report, if the parser would read it as text
    /// because of the style.
    fn misread_with(self, style: &str) -> Option<&'static str> {
        let is_text = matches!(style, "quote" | "comment") || style::ADMONITIONS.contains(&style);
        match self {
            Self::Heading if is_text || matches!(style, "literal" | "verse") => Some("section"),
            Self::List if is_text => Some("list"),
            Self::Line if is_text => Some("block"),
            _ => None,
        }
    }
}

/// What the block before was, for the sake of the one after it.
enum Before<'src> {
    Nothing,
    Other,
    PageBreak,
    List(ListEnd<'src>),
}

struct Reader<'a, 'src> {
    changes: &'a mut Changes<'src>,
    /// Lengths that no line of `=` in the source has, one for each group that
    /// can be inside another.
    free_lengths: Vec<usize>,
}

impl<'src> Reader<'_, 'src> {
    /// Reads blocks one after the other, and says what the last one was.
    fn blocks(&mut self, lines: &[Line<'src>], place: &Place<'src>) -> Before<'src> {
        let mut at = 0;
        let mut is_text = place.is_text;
        let mut before = Before::Nothing;
        if place.nesting > MOST_NESTING {
            return before;
        }
        loop {
            let from = at;
            at = after_blank_lines(lines, at);
            let is_apart = at > from;
            is_text &= !is_apart;
            let is_divider = place.open.is_empty() && matches!(before, Before::List(_));
            let start = self.comments(lines, at, place.open.is_empty(), is_divider);
            let above = lines.iter().take(from).rev();
            let blank = above.take_while(|line| line.is_blank()).count();
            let gap = from - blank..start;
            if !is_divider {
                self.join_continuation(lines, gap.clone(), place);
            }
            at = start;
            let head = self.head(lines, &mut at, &mut is_text, !place.open.is_empty());
            if at >= lines.len() {
                self.end_of_blocks(lines, gap, place, &before);
                return before;
            }
            let block = Placed {
                lines,
                start: head.from,
                first: at,
                is_apart,
                is_text,
                place,
            };
            is_text = false;
            let end;
            (end, before) = self.block(&block, &head, &before);
            // No block is without a line, so this ends whatever is in it.
            at = end.max(at + 1);
        }
    }

    /// Reads one block, and says where it ends and what it was.
    fn block(
        &mut self,
        block: &Placed<'_, 'src>,
        head: &Head<'_, 'src>,
        before: &Before<'src>,
    ) -> (usize, Before<'src>) {
        let Placed {
            lines,
            first,
            place,
            ..
        } = *block;
        let text = lines.get(first).map_or("", |line| line.text);
        let is_heading = line::is_heading(text)
            && (place.has_sections || matches!(head.style, Some("discrete" | "float")));
        let marker = Marker::of(text);
        let is = if is_heading {
            Is::Heading
        } else if marker.is_some() {
            Is::List
        } else if !block.is_text && line::is_whole_block(text) {
            Is::Line
        } else {
            Is::Other
        };
        if head.style == Some("comment") && begins_no_comment(text) {
            let first = lines.get(first).map_or(0, |line| line.number);
            self.changes.begin_no_comment(first);
        }
        self.leave_out_styles(block, head, is);
        self.leave_out_titles(block, head, is);
        if let Before::List(list) = before {
            self.divide_from(list, block, marker.is_some());
        }
        if head.style == Some("comment")
            && is == Is::Other
            && !begins_no_comment(text)
            && place.is_adjacent
            && matches!(before, Before::Nothing)
        {
            return (self.leave_out_comment(block), Before::Nothing);
        }
        if delimiter(text).is_some() {
            self.attach(block, before);
            return (self.delimited(block, head.style), Before::Other);
        }
        if let Some(style) = head.style.filter(|style| is_code_style(style))
            && is != Is::Heading
            && (style != "comment" || is == Is::Other)
        {
            self.attach(block, before);
            return (self.code(block, style, head.indent), Before::Other);
        }
        if matches!(is, Is::Heading | Is::Line) {
            self.attach(block, before);
            let before = if text == "<<<" {
                Before::PageBreak
            } else {
                Before::Other
            };
            return (first + 1, before);
        }
        if let Some(marker) = marker {
            return self.list(block, marker, head, before);
        }
        (self.paragraph(block, head, before), Before::Other)
    }

    /// Ends a list above the block where the parser would go on with it: after a
    /// term with nothing after it, unless all that comes is another item.
    fn divide_from(&mut self, list: &ListEnd<'src>, block: &Placed<'_, 'src>, is_list: bool) {
        let sets_an_attribute =
            (block.lines.get(block.start)).is_some_and(|line| line::is_attribute_entry(line.text));
        if list.is_bare && !block.is_in_open_list() && (!is_list || sets_an_attribute) {
            self.changes.divide(block.number());
        }
    }

    /// Takes away a `[comment]` with what it makes a comment of, and says where
    /// that ends. Under the marker of an item it is no block, and what comes
    /// next can still be the item's text.
    fn leave_out_comment(&mut self, block: &Placed<'_, 'src>) -> usize {
        let Placed { lines, first, .. } = *block;
        let end = match lines.get(first).and_then(|line| delimiter(line.text)) {
            Some((end, _)) => (end_of_delimited(lines, first, end) + 1).min(lines.len()),
            None => end_of_paragraph(block, false),
        };
        // A `+` above it attaches nothing.
        self.changes.drop_gap_above(block.number());
        for line in lines.get(block.start..end).unwrap_or_default() {
            self.changes.drop(line.number);
        }
        end
    }

    /// Accounts for what is declared at the end of `lines`, where there is no
    /// block for it. What is above it is in `gap`.
    fn end_of_blocks(
        &mut self,
        lines: &[Line<'src>],
        gap: Range<usize>,
        place: &Place<'src>,
        before: &Before<'src>,
    ) {
        let declared = lines.get(gap.end..).unwrap_or_default();
        let above = lines.get(gap).unwrap_or_default();
        let is_left_out = |line: &Line<'_>| {
            line.is_blank()
                || line::is_line_comment(line.text)
                || line::is_attribute_line(line.text)
        };
        // The parser would go on with it behind the term.
        let is_under_a_term =
            matches!(before, Before::Nothing) && place.list.is_some_and(Marker::is_of_a_term);
        if !place.open.is_empty()
            && place.groups == 0
            && !above.iter().any(|line| line.continues)
            && !is_under_a_term
            && declared.iter().all(is_left_out)
            && (lines.last().and_then(|last| self.changes.text_after(last)))
                .is_some_and(|next| delimiter(next).is_none())
        {
            // The parser does it, and says what they ask for.
            return;
        }
        self.leave_out_declarations(declared);
        if !place.open.is_empty() {
            self.leave_out_entries(declared);
        } else if let Some((at, entry)) =
            (declared.iter().enumerate()).find(|(_, line)| line::is_attribute_entry(line.text))
            && (at > 0 || matches!(before, Before::List(list) if list.is_bare))
        {
            // It would be text right under what is there before.
            match before {
                Before::List(list) if list.is_bare => self.changes.divide(entry.number),
                _ => self.changes.part(entry.number),
            }
        }
        for line in above.iter().chain(declared) {
            if line.continues {
                self.changes.drop(line.number);
            }
        }
    }

    /// Moves past the comments from `at` on, and takes them away, or the parser
    /// would attach them instead of what comes next, and count twice in what is
    /// right under them. After a list they divide it from what comes next, and
    /// stay, apart from that.
    fn comments(
        &mut self,
        lines: &[Line<'src>],
        mut at: usize,
        is_at_top: bool,
        is_divider: bool,
    ) -> usize {
        let from = at;
        let mut is_apart = false;
        while let Some(end) = end_of_comment(lines, at) {
            let text = lines.get(at).map_or("", |line| line.text);
            let is_kept = is_divider || is_at_top && !line::is_line_comment(text);
            for line in lines.get(at..end).unwrap_or_default() {
                if !is_kept {
                    self.changes.drop(line.number);
                }
            }
            if is_kept
                && let Some((delimiter, _)) = delimiter(text)
                && let Some(last) = lines.last().filter(|_| end == lines.len())
                && (end == at + 1 || last.text != delimiter)
            {
                // It goes on to the end of what it is in, and no further.
                self.changes.end(last.number, delimiter.to_owned());
            }
            at = after_blank_lines(lines, end);
            is_apart |= !is_kept && !line::is_line_comment(text);
        }
        if (is_apart || is_divider && at > from)
            && let Some(line) = lines.get(at)
        {
            self.changes.part(line.number);
        }
        at
    }

    /// Takes away what stands between a `+` and what it attaches.
    fn join_continuation(&mut self, lines: &[Line<'src>], gap: Range<usize>, place: &Place<'src>) {
        let is_last = gap.end >= lines.len();
        let gap = lines.get(gap).unwrap_or_default();
        let is_nothing = is_last
            && (gap.iter().any(|line| !line.is_blank())
                || gap.iter().filter(|line| line.continues).count() > 1);
        let first = gap.iter().position(|line| line.continues);
        let attaches = gap.iter().rposition(|line| line.continues);
        for (at, line) in gap.iter().enumerate() {
            let is_between = first.is_some_and(|first| at >= first) && Some(at) != attaches;
            let is_idle = is_between || line.continues && is_nothing;
            if is_idle && !place.open.is_empty() && line.is_blank() {
                self.changes.drop(line.number);
            }
        }
    }

    /// Takes away what is declared about a block that does not come.
    fn leave_out_declarations(&mut self, lines: &[Line<'src>]) {
        for line in lines {
            if line::is_attribute_line(line.text) || line::is_block_title(line.text) {
                self.changes.drop(line.number);
                let construct = format!("{:?}, with no block after it", line.text);
                self.changes.report(construct, line);
            }
        }
    }

    /// Takes away the attributes set at the end of an item, which Asciidoctor
    /// sets with the block after them, and so not at all.
    fn leave_out_entries(&mut self, declared: &[Line<'src>]) {
        for (at, line) in declared.iter().enumerate() {
            if line::is_attribute_entry(line.text) {
                for line in declared
                    .get(at..end_of_entry(declared, at))
                    .unwrap_or_default()
                {
                    self.changes.drop(line.number);
                }
                let construct = format!("{:?}, with no block after it", line.text);
                self.changes.report(construct, line);
            }
        }
    }

    /// Takes away the styles that the block has in vain, but that would make a
    /// paragraph of it to the parser.
    fn leave_out_styles(&mut self, block: &Placed<'_, 'src>, head: &Head<'_, 'src>, is: Is) {
        let Some(of) = is.misread_with(head.style.unwrap_or_default()) else {
            return;
        };
        for line in block.declared() {
            if let Some(style) = line::style_of(line.text) {
                self.changes.declare_nothing(line.number);
                (self.changes).report(format!("{of} style {style:?}"), line);
            }
        }
    }

    /// Reports the titles that the block does not have: all but the last, and
    /// that too where it cannot have any.
    fn leave_out_titles(&mut self, block: &Placed<'_, 'src>, head: &Head<'_, 'src>, is: Is) {
        let is_break = || (block.lines.get(block.first)).is_some_and(|l| line::is_break(l.text));
        let has_title = is != Is::Heading && !(is == Is::Line && is_break());
        let titles = head.titles.iter().rev().skip(usize::from(has_title));
        for title in titles.rev() {
            self.report_title(title);
        }
    }

    fn report_title(&mut self, line: &Line<'src>) {
        let title = line.text.strip_prefix('.').unwrap_or(line.text);
        self.changes.report(format!("title {title:?}"), line);
    }

    /// Reads what is declared about the next block, and moves past it.
    fn head<'a>(
        &mut self,
        lines: &'a [Line<'src>],
        at: &mut usize,
        is_text: &mut bool,
        is_in_item: bool,
    ) -> Head<'a, 'src> {
        let mut head = Head {
            from: *at,
            ..Head::default()
        };
        while let Some(line) = lines.get(*at) {
            let text = line.text;
            head.has_entry |= is_in_item && line::is_attribute_entry(text);
            if let Some(end) = end_of_comment(lines, *at) {
                for line in lines.get(*at..end).unwrap_or_default() {
                    self.changes.drop(line.number);
                }
                if *is_text && !line::is_line_comment(text) {
                    // In the text of an item this is the block that was meant.
                    self.leave_out_declarations(lines.get(head.from..*at).unwrap_or_default());
                    head = Head {
                        from: after_blank_lines(lines, end),
                        ..Head::default()
                    };
                    *is_text = false;
                    if let Some(next) = lines.get(head.from) {
                        self.changes.part(next.number);
                    }
                }
                *at = end;
            } else if line::is_attribute_line(text) {
                head.style = line::style_of(text).or(head.style);
                head.indent = line::indent_of(text).or(head.indent);
                head.declares = true;
                *at += 1;
            } else if *is_text {
                break;
            } else if line::is_block_title(text) {
                head.titles.push(line);
                head.declares = true;
                *at += 1;
            } else if line::is_attribute_entry(text) {
                head.is_interrupted |= is_in_item && head.declares;
                *at = end_of_entry(lines, *at);
            } else {
                break;
            }

            let next = after_blank_lines(lines, *at);
            if (head.declares || head.has_entry)
                && let (Some(last), Some(next)) = (lines.get(*at - 1), lines.get(next))
            {
                // What a `+` here attaches is what is declared already, or
                // what comes after the attribute.
                for number in last.number + 1..next.number {
                    self.changes.drop(number);
                }
                if head.has_entry
                    && next.number > last.number + 1
                    && Marker::of(next.text).is_some()
                    && head.titles.is_empty()
                    && !head.style.is_some_and(is_code_style)
                {
                    self.changes.part(next.number);
                }
            }
            *at = next;
        }
        head
    }

    /// Reads a delimited block, and says where it ends.
    fn delimited(&mut self, block: &Placed<'_, 'src>, style: Option<&str>) -> usize {
        let Placed {
            lines,
            first,
            place,
            ..
        } = *block;
        let text = lines.get(first).map_or("", |line| line.text);
        let Some((end, holds)) = delimiter(text) else {
            return first;
        };
        let is_table = line::begins_table(text);
        if is_table && !block.is_apart && !block.is_in_open_list() {
            // The parser would take it for more of the text above it.
            self.changes.part(block.number());
        }
        let last = end_of_delimited(lines, first, end);
        let inside = lines.get(first + 1..last).unwrap_or_default();
        let is_comment = text.starts_with("//") || text == "--" && style == Some("comment");
        if style::holds_with(holds, text, style) == Holds::Blocks {
            self.blocks(inside, &place.inside());
        } else if !is_table && !is_comment {
            self.keep_comments_as_code(inside);
        }
        if last < lines.len() {
            return last + 1;
        }
        if let Some(last) = lines.last() {
            // So that it does not go on after the item, and the parser keeps
            // all that is in it.
            self.changes.end(last.number, end.to_owned());
        }
        last
    }

    /// Keeps the parser from finding a comment in code, where it would leave the
    /// `\` of each directive after it.
    fn keep_comments_as_code(&mut self, lines: &[Line<'src>]) {
        for line in lines {
            if looks_like_a_comment(line.text) {
                self.changes.mark_as_text(line.number);
            }
        }
    }

    /// Reads a paragraph that is declared to be code, verse or a comment. The
    /// first two go on to a blank line or a `+`, and a comment also ends where
    /// other paragraphs do.
    ///
    /// The parser looks into it for attributes, and for items, so it is given
    /// the delimited block that is the same.
    fn code(&mut self, block: &Placed<'_, 'src>, style: &str, indent: Option<usize>) -> usize {
        let Placed { lines, first, .. } = *block;
        let is_comment = style == "comment";
        let end = if is_comment {
            end_of_paragraph(block, false)
        } else {
            (lines.iter().enumerate().skip(first + 1))
                .find(|(_, line)| line.is_blank() || line.text == "+")
                .map_or(lines.len(), |(at, _)| at)
        };
        let fence = match style {
            "comment" => '/',
            "literal" => '.',
            "verse" => '_',
            _ => '-',
        };
        let text = lines.get(first..end).unwrap_or_default();
        if !is_comment {
            self.keep_comments_as_code(text);
        }
        if let Some(indent) = indent {
            let by = least_indentation(text).saturating_sub(indent);
            for line in text {
                self.changes.outdent(line.number, by);
            }
        }
        // The parser knows nothing of `subs` in a delimited verse.
        let has_subs = || (block.declared().iter()).any(|line| line.text.contains("subs="));
        let is_misread = || {
            text.iter().any(|line| !line::is_plain(line.text))
                || begins_indented(text)
                || self.is_directly_followed(text)
        };
        if style == "verse" && has_subs() {
            for line in text.iter().filter(|line| !line::is_plain(line.text)) {
                self.changes.keep_item_as_text(line);
            }
        } else if style != "verse" || is_misread() {
            self.changes.fence(text, fence);
        }
        if let Some(line) = text.first().filter(|_| style == "verse") {
            // No line of a verse keeps its indentation when it is mapped, and
            // neither should this one.
            self.changes
                .outdent(line.number, line::indentation(line.text));
        }
        // Asciidoctor has then read the blank line too, and takes the next
        // block to be right under this one.
        let has_read_on = !is_comment && lines.get(end).is_some_and(Line::is_blank);
        end + usize::from(has_read_on)
    }

    /// Reads a paragraph, indented or not, and says where it ends.
    fn paragraph(
        &mut self,
        block: &Placed<'_, 'src>,
        head: &Head<'_, 'src>,
        before: &Before<'src>,
    ) -> usize {
        let Placed {
            lines,
            first,
            place,
            ..
        } = *block;
        let looks_for_items = !head.style.is_some_and(holds_items_as_text);
        let end = end_of_paragraph(block, looks_for_items);
        let text = lines.get(first..end).unwrap_or_default();
        let is_folded =
            block.is_text || !block.is_apart && place.list.is_some_and(Marker::is_of_a_term);
        if begins_indented(text) && !is_folded && !head.style.is_some_and(is_paragraph_style) {
            self.attach(block, before);
            self.literal(text, lines.get(end..).unwrap_or_default(), place);
            return end;
        }

        self.keep_as_text(block, text, head);
        // After a comment it is read as any paragraph is, and can be another block.
        let is_another = place.is_text && !block.is_text && is_note_or_quote(text);
        let is_item_text = matches!(before, Before::Nothing)
            && place.is_adjacent
            && !is_another
            && !head.style.is_some_and(holds_items_as_text);
        if is_item_text {
            // It is more of the item's text, which nothing is declared about.
            self.changes.drop_gap_above(block.number());
            self.changes.join(block.number());
            self.leave_out_declarations(block.declared());
            self.leave_out_entries(block.declared());
            for line in text.iter().filter(|line| Marker::of(line.text).is_some()) {
                // With a blank line above, Asciidoctor looks for no item in it.
                self.changes.keep_item_as_text(line);
            }
        } else {
            self.attach(block, before);
        }
        // The parser makes a literal paragraph of what is not the item's first
        // text, and counts twice in the lines below that.
        // It also looks for nothing in one that is indented and has a style.
        let is_code = begins_indented(text) && head.style.is_some_and(makes_another_of_text);
        let is_counted = is_counted(text) && (is_folded || begins_indented(text));
        if is_counted || is_code || is_folded && !is_item_text {
            for line in text.iter().filter(|line| line::is_indented(line.text)) {
                if line::is_plain(line.text) {
                    let indentation = line::indentation(line.text);
                    self.changes.outdent(line.number, indentation);
                } else if is_counted {
                    self.changes.mark_as_text(line.number);
                }
            }
        }
        if place.list.is_some()
            && !(block.is_text && place.is_adjacent)
            && let Some(last) = text.last()
            && (self.changes.text_after(last)).is_some_and(|text| Marker::of(text).is_some())
        {
            // The parser ends a paragraph there only if it is an item's text.
            self.changes.part(last.number + 1);
        }
        end
    }

    /// Keeps the parser from taking lines of a paragraph for something else.
    fn keep_as_text(
        &mut self,
        block: &Placed<'_, 'src>,
        text: &[Line<'src>],
        head: &Head<'_, 'src>,
    ) {
        // Asciidoctor leaves no comment out of an indented paragraph, not even
        // of one that it adds to the text on the line of a term.
        let has_comments = begins_indented(text)
            && head.style.is_none()
            && !block.is_text
            && !block.is_apart
            && block.place.list.is_some_and(Marker::is_of_a_term);
        for line in text.iter().filter(|line| line::is_line_comment(line.text)) {
            if has_comments {
                self.changes.keep_comment(line.number);
            } else {
                // It would count twice in the lines around it.
                self.changes.drop(line.number);
            }
        }
        let holds_items = head.style.is_some_and(makes_another_of_text);
        for line in text {
            if holds_items
                && Marker::of(line.text).is_some_and(|marker| block.place.open.contains(&marker))
            {
                self.changes.mark_as_text(line.number);
            }
        }
        let sets_nothing = head.declares || block.is_text;
        match text.first() {
            Some(line) if line.text == "+" => {
                self.changes.set_as_text(line.number);
                if !block.is_in_open_list() && !block.is_apart && !head.declares {
                    self.changes.part(line.number);
                }
            }
            // It would begin a section, wherever this is, or declare something.
            Some(line)
                if line::is_heading(line.text)
                    || sets_nothing
                        && (line::is_block_title(line.text)
                            || line::is_attribute_entry(line.text)) =>
            {
                self.changes.mark_as_text(line.number);
            }
            _ => {}
        }
    }

    /// Whether something is right under these lines that is not a `+`.
    fn is_directly_followed(&self, text: &[Line<'src>]) -> bool {
        (text.last()).is_some_and(|last| self.changes.text_after(last).is_some())
    }

    /// Puts an indented paragraph in the delimited block that is the same, if
    /// the parser would not end it there, or not keep its indentation, or would
    /// count twice in it. After it, `rest` is in the same place.
    fn literal(&mut self, text: &[Line<'src>], rest: &[Line<'src>], place: &Place<'src>) {
        let least = least_indentation(text);
        let is_uneven = (text.first()).is_some_and(|line| line::indentation(line.text) != least);
        let is_followed = || {
            self.is_directly_followed(text)
                || rest
                    .first()
                    .is_some_and(|line| !line.is_blank() && line.text != "+")
                || rest.len() > 1 && is_idle(rest)
        };
        let holds_items = || (text.iter().skip(1)).any(|line| Marker::of(line.text).is_some());
        if is_uneven || is_counted(text) || place.list.is_some() && (is_followed() || holds_items())
        {
            for line in text {
                self.changes.outdent(line.number, least);
            }
            self.changes.fence(text, '.');
        }
    }
}

/// Lengths of five or more that no line of `=` has.
fn free_lengths(lines: &[Line<'_>]) -> Vec<usize> {
    let taken: BTreeSet<usize> = (lines.iter().map(|line| line.text))
        .filter(|text| text.starts_with("====") && text.chars().all(|c| c == '='))
        .map(str::len)
        .collect();
    (5..)
        .filter(|length| !taken.contains(length))
        .take(2 * MOST_GROUPS)
        .collect()
}

/// Where a paragraph ends.
fn end_of_paragraph(block: &Placed<'_, '_>, looks_for_items: bool) -> usize {
    let ends_at_list = looks_for_items && block.place.list.is_some() && !block.is_apart;
    (block.lines.iter().enumerate().skip(block.first + 1))
        .find(|(_, line)| {
            line.is_blank()
                || line.text == "+"
                || line::interrupts(line.text)
                || ends_at_list && Marker::of(line.text).is_some()
        })
        .map_or(block.lines.len(), |(at, _)| at)
}
