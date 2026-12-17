//! What a single line says to Asciidoctor, as its regular expressions have it.

/// One line of the source, without the space at its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Line<'src> {
    /// What it says where it is read, which is nothing for a `+` that an item
    /// around it has already acted on.
    pub(super) text: &'src str,
    /// Which line of the source it is, from zero.
    pub(super) number: usize,
    /// Whether it is a list continuation, acted on or not.
    pub(super) continues: bool,
}

impl Line<'_> {
    pub(super) fn is_blank(&self) -> bool {
        self.text.is_empty()
    }

    /// The line where the `+` it was has been acted on.
    pub(super) fn acted_on(self) -> Self {
        Line {
            text: "",
            continues: true,
            ..self
        }
    }
}

/// What every item of a list begins with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Marker<'src> {
    /// These characters, as with `*` or `..`.
    Exactly(&'src str),
    /// A number and a stop.
    Number,
    /// A small letter and a stop.
    Letter,
    /// A capital letter and a stop.
    Capital,
    /// A small roman numeral and a parenthesis.
    Numeral,
    /// A capital roman numeral and a parenthesis.
    CapitalNumeral,
    /// A number in angle brackets.
    Callout,
    /// A term, and then these characters.
    Term(&'src str),
}

impl<'src> Marker<'src> {
    /// The marker of the item that `line` begins, if it does.
    pub(super) fn of(line: &'src str) -> Option<Self> {
        Self::before_text(line).or_else(|| {
            let (_, marker, _) = term(line)?;
            Some(Self::Term(marker))
        })
    }

    /// The marker of any item but one of a description list.
    fn before_text(line: &'src str) -> Option<Self> {
        let (first, _) = line
            .trim_start_matches([' ', '\t'])
            .split_once([' ', '\t'])?;
        let all = |text: &str, is_it: fn(char) -> bool| !text.is_empty() && text.chars().all(is_it);
        if matches!(first, "-" | "\u{2022}") || all(first, |c| c == '*') || all(first, |c| c == '.')
        {
            return Some(Self::Exactly(first));
        }
        if let Some(number) = first.strip_suffix('.') {
            let mut letters = number.chars();
            return match (letters.next(), letters.next()) {
                _ if all(number, |c| c.is_ascii_digit()) => Some(Self::Number),
                (Some('a'..='z'), None) => Some(Self::Letter),
                (Some('A'..='Z'), None) => Some(Self::Capital),
                _ => None,
            };
        }
        if let Some(numeral) = first.strip_suffix(')') {
            return if !all(numeral, |c| "IVXivx".contains(c)) {
                None
            } else if numeral.starts_with(|c: char| c.is_ascii_lowercase()) {
                Some(Self::Numeral)
            } else {
                Some(Self::CapitalNumeral)
            };
        }
        let callout = line.split([' ', '\t']).next()?;
        let callout = callout.strip_prefix('<')?.strip_suffix('>')?;
        (callout == "." || all(callout, |c| c.is_ascii_digit())).then_some(Self::Callout)
    }

    /// Whether `line` begins an item of the list that has this marker.
    pub(super) fn begins(self, line: &'src str) -> bool {
        match self {
            Self::Term(marker) => ends_a_term(line, marker),
            _ => Self::before_text(line) == Some(self),
        }
    }

    pub(super) fn is_of_a_term(self) -> bool {
        matches!(self, Self::Term(_))
    }
}

/// The markers that a term can have after it, the longest first.
const TERM_MARKERS: [&str; 4] = ["::::", ":::", "::", ";;"];

/// The term `line` begins with, the marker after it and the text after that.
pub(super) fn term(line: &str) -> Option<(&str, &str, &str)> {
    terms(line).next()
}

/// Whether `line` has a term with exactly this `marker` after it.
///
/// This and [`term`] look in the same places, and differ only in what
/// Asciidoctor has them differ in: a line can go on a list though it would
/// begin one with another marker.
fn ends_a_term(line: &str, marker: &str) -> bool {
    terms(line).any(|(term, found, _)| found == marker && (marker == ";;" || !term.ends_with(':')))
}

/// Everything in `line` that could be a term, with the marker after it and the
/// text after that.
fn terms(line: &str) -> impl Iterator<Item = (&str, &str, &str)> {
    let line = if is_line_comment(line) { "" } else { line };
    let line = line.trim_start_matches([' ', '\t']);
    let has_before = |(at, _): &(usize, &str)| *at > 0;
    let places = line.match_indices([':', ';']).filter(has_before);
    places.filter_map(move |(at, _)| {
        let (term, rest) = line.split_at_checked(at)?;
        TERM_MARKERS.iter().find_map(|marker| {
            let text = rest.strip_prefix(marker)?;
            let is_marker = text.is_empty() || text.starts_with([' ', '\t']);
            is_marker.then_some((term, *marker, text.trim()))
        })
    })
}

/// The line with `mark` in all that could be the marker after a term, so that
/// it is none.
pub(super) fn without_terms(line: &str, mark: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut rest = line.chars().peekable();
    while let Some(character) = rest.next() {
        text.push(character);
        if matches!(character, ':' | ';') && rest.peek() == Some(&character) {
            text.push_str(mark);
        }
    }
    text
}

/// Whether the line is a comment by itself.
pub(super) fn is_line_comment(line: &str) -> bool {
    line.starts_with("//") && !line.starts_with("///")
}

/// Whether the line is indented, and so begins a literal paragraph.
pub(super) fn is_indented(line: &str) -> bool {
    line.starts_with([' ', '\t'])
}

/// How many characters the line is indented by.
pub(super) fn indentation(line: &str) -> usize {
    line.len() - line.trim_start_matches([' ', '\t']).len()
}

/// Whether the line is nothing but text, or would be if it was not indented.
pub(super) fn is_plain(line: &str) -> bool {
    let text = line.trim_start_matches([' ', '\t']);
    text != "+"
        && !interrupts(text)
        && !is_line_comment(text)
        && !is_block_title(text)
        && !is_attribute_entry(text)
        && !is_whole_block(text)
        && Marker::of(text).is_none()
}

fn is_word(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// Whether the line is an attribute list or an anchor for the block after it.
pub(crate) fn is_attribute_line(line: &str) -> bool {
    let Some(inside) = (line.strip_prefix('[')).and_then(|line| line.strip_suffix(']')) else {
        return false;
    };
    if let Some(anchor) = (inside.strip_prefix('[')).and_then(|inside| inside.strip_suffix(']')) {
        let id = anchor.split(',').next().unwrap_or_default();
        return anchor.is_empty()
            || id.starts_with(|c: char| c.is_alphabetic() || matches!(c, '_' | ':'))
                && id
                    .chars()
                    .all(|c| is_word(c) || matches!(c, '-' | ':' | '.'));
    }
    inside.is_empty() || inside.starts_with(|c: char| is_word(c) || ".#%{,\"'".contains(c))
}

/// The style that an attribute list declares, if it does.
pub(super) fn style_of(line: &str) -> Option<&str> {
    let inside = line.strip_prefix('[')?.strip_suffix(']')?;
    let style = inside.split([',', '#', '.', '%']).next()?.trim();
    let is_named = inside
        .strip_prefix(style)
        .is_some_and(|rest| rest.starts_with('='));
    (!style.is_empty() && !style.contains(['=', '[', '"']) && !is_named).then_some(style)
}

/// The indentation that an attribute list asks for, if it does.
pub(super) fn indent_of(line: &str) -> Option<usize> {
    let attributes = line.strip_prefix('[')?.strip_suffix(']')?.split(',');
    let value = |attribute: &str| {
        let value = attribute.trim().strip_prefix("indent=")?;
        value.trim_matches(['"', '\'']).parse().ok()
    };
    attributes.filter_map(value).next_back()
}

/// Whether the line can be above a block and still be about it.
pub(crate) fn is_above_block(line: &str) -> bool {
    let line = line.trim_end();
    line.is_empty()
        || is_attribute_line(line)
        || is_block_title(line)
        || is_attribute_entry(line)
        || is_line_comment(line)
}

/// Whether the line is the title of the block after it.
pub(super) fn is_block_title(line: &str) -> bool {
    line.strip_prefix('.').is_some_and(|title| {
        let title = title.strip_prefix('.').unwrap_or(title);
        !title.is_empty() && !title.starts_with([' ', '\t', '.'])
    })
}

/// Whether the line sets an attribute of the document.
pub(super) fn is_attribute_entry(line: &str) -> bool {
    let Some(entry) = line.strip_prefix(':') else {
        return false;
    };
    let Some((name, value)) = entry.split_once(':') else {
        return false;
    };
    (name.strip_prefix('!').unwrap_or(name)).starts_with(is_word)
        && (value.is_empty() || value.starts_with([' ', '\t']))
}

/// What a delimited block holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Holds {
    /// Blocks of its own.
    Blocks,
    /// Lines that are read for nothing.
    Lines,
}

/// The line that ends the delimited block that `line` begins, if it does, and
/// what is in the block unless its style says otherwise.
pub(super) fn delimiter(line: &str) -> Option<(&str, Holds)> {
    if line == "--" {
        return Some((line, Holds::Blocks));
    }
    if let Some(language) = line.strip_prefix("```") {
        return (!language.starts_with('`')).then(|| (line.get(..3).unwrap_or(line), Holds::Lines));
    }
    let first = line.chars().next()?;
    let rest = line.get(first.len_utf8()..)?;
    let is_run_of = |character: char| rest.len() >= 3 && rest.chars().all(|c| c == character);
    let holds = match first {
        '=' | '*' | '_' => Holds::Blocks,
        '-' | '.' | '+' | '/' => Holds::Lines,
        '|' | ',' | ':' | '!' => return is_run_of('=').then_some((line, Holds::Lines)),
        _ => return None,
    };
    is_run_of(first).then_some((line, holds))
}

/// Whether the line begins a table.
pub(super) fn begins_table(line: &str) -> bool {
    line.starts_with(['|', ',', ':', '!']) && delimiter(line).is_some()
}

/// Whether the line is a block all by itself: a break or a macro.
pub(super) fn is_whole_block(line: &str) -> bool {
    is_break(line)
        || ["image::", "video::", "audio::", "toc::"]
            .iter()
            .any(|name| line.starts_with(name) && line.ends_with(']') && line.contains('['))
}

/// Whether the parser would include a file here, or leave lines out.
pub(crate) fn is_directive(line: &str) -> bool {
    is_conditional(line) || line.starts_with("include::")
}

/// Whether the parser would leave lines out here.
pub(super) fn is_conditional(line: &str) -> bool {
    ["ifdef::", "ifndef::", "ifeval::", "endif::"]
        .iter()
        .any(|name| line.starts_with(name))
}

/// Whether the line is a thematic break or a page break.
pub(super) fn is_break(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| *c != ' ').collect();
    let is_run = |character: char| compact.len() >= 3 && compact.chars().all(|c| c == character);
    (is_run('\'') || is_run('<')) && compact == line
        || compact.len() == 3 && "-*_".chars().any(is_run)
}

/// Whether the line is a heading, where one can be.
pub(super) fn is_heading(line: &str) -> bool {
    ['=', '#'].iter().any(|mark| {
        let rest = line.trim_start_matches(*mark);
        (1..=6).contains(&(line.len() - rest.len())) && rest.starts_with([' ', '\t'])
    })
}

/// Whether a paragraph ends before this line, though no blank line is there.
pub(super) fn interrupts(line: &str) -> bool {
    is_attribute_line(line) || delimiter(line).is_some()
}
