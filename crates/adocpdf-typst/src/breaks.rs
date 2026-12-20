//! Where a line may end, as the reference decides it.
//!
//! The engine ends lines where Unicode's line-breaking algorithm allows: after
//! a slash, on both sides of an em dash, between ideographs, inside anything
//! that looks like a link. The reference cuts text into tokens, and ends a
//! line only between them: at spaces, after a soft hyphen, and after a run of
//! hyphens that follows a word. A token wider than a line it puts on a line of
//! its own and divides by characters.
//!
//! So text is cut where the two disagree. Where the engine could end a line
//! and the reference could not, a word joiner holds the two characters
//! together; where the reference could and the engine could not, a zero-width
//! space opens the way. Each goes into a run of its own, which the engine does
//! not shape and so does not copy into the text a reader takes from the page.
//!
//! Which pairs the engine breaks between is read from its own behaviour, and
//! the test `the_engine_ends_a_line_only_where_the_reference_would` holds the
//! table below to it.

use typst::foundations::{Str, Value};

/// A word joiner, in a run of its own.
pub(crate) const HOLD: &str = "text(fallback: false, \"\\u{2060}\")";

/// A zero-width space, in a run of its own.
pub(crate) const OPEN: &str = "text(fallback: false, \"\\u{200B}\")";

/// A soft hyphen, in a run of its own. The engine still ends a line there
/// and draws a hyphen, copied as one U+00AD, as the reference draws and
/// copies one; where no line ends, nothing is drawn and nothing copied.
pub(crate) const SOFT: &str = "text(fallback: false, \"\\u{AD}\")";

/// The end of a line before a token too wide for any line, justified as the
/// paragraph is: the reference justifies it as any other line it fills.
pub(crate) const BEFORE_WIDE: &str = "context linebreak(justify: par.justify)";

/// The zero-width space, which both programs end a line at.
const ZERO_WIDTH_SPACE: char = '\u{200B}';

/// The word joiner, which neither does.
const WORD_JOINER: char = '\u{2060}';

/// The soft hyphen.
const SOFT_HYPHEN: char = '\u{AD}';

/// A piece of text as it is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Piece {
    /// Text set as it is.
    Text(String),
    /// Keeps the characters on either side on one line.
    Hold,
    /// Lets a line end here.
    Open,
    /// Ends the line here, before a token too wide for one.
    EndLine,
    /// A soft hyphen.
    SoftHyphen,
}

/// Where in a token of the reference the text so far ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Token {
    /// At the start of the text, after a line break or a space: nothing on
    /// this line yet that a token goes on from.
    #[default]
    Between,
    /// Inside a word.
    Word,
    /// In the hyphens after a word, which the reference ends the token with.
    HyphensAfterWord,
    /// In the hyphens a token begins with.
    LeadingHyphens,
    /// In the word after the hyphens a token begins with, which the next
    /// hyphen ends.
    AfterLeadingHyphens,
}

/// The text so far, as far as where a line may end depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct State {
    /// The last character, unless the text begins a line.
    pub(crate) last: Option<char>,
    /// The one before it.
    pub(crate) earlier: Option<char>,
    /// Where in a token the text so far ends.
    pub(crate) token: Token,
}

impl State {
    /// Whether the reference may end a line before `next`, and where in a
    /// token the text is after it.
    fn step(self, next: char) -> (bool, Token) {
        use Token::{AfterLeadingHyphens, Between, HyphensAfterWord, LeadingHyphens, Word};
        let begun = self.last.is_some();
        if next == ZERO_WIDTH_SPACE {
            return (begun, Between);
        }
        if is_reference_space(next) {
            return (false, Between);
        }
        if next == SOFT_HYPHEN {
            let after = matches!(self.token, Between | HyphensAfterWord) && begun;
            return (after, Between);
        }
        match (self.token, next) {
            (Between, '-') => (begun, LeadingHyphens),
            (Between, _) => (begun, Word),
            (Word | HyphensAfterWord, '-') => (false, HyphensAfterWord),
            (HyphensAfterWord, _) => (true, Word),
            (Word, _) => (false, Word),
            (LeadingHyphens, '-') => (false, LeadingHyphens),
            (AfterLeadingHyphens, '-') => (true, LeadingHyphens),
            (LeadingHyphens | AfterLeadingHyphens, _) => (false, AfterLeadingHyphens),
        }
    }
}

/// The tokens of a text that is written in several runs, as wide as their
/// letters in every run make them.
///
/// A token can go on across runs, as `**aaa**aaaa` does, and the reference
/// measures it whole. Its width is known only once its last run is written,
/// so the runs are written once to learn it, and again where a token wider
/// than a line was judged in parts.
#[derive(Debug, Clone, Default)]
pub(crate) struct Tokens {
    /// How wide the widest line is, in points.
    widest: f64,
    /// Each token's whole width, in order, from the pass that learnt them.
    known: Option<Vec<f64>>,
    /// The width of each token closed so far in this pass, in order.
    closed: Vec<f64>,
    /// How wide the open token is so far, over every run.
    across: f64,
    /// How many runs before this one put letters in the open token.
    parts: usize,
    /// Whether the last letter of the run before was in a token wider than
    /// a line.
    last_wide: bool,
    /// Whether this pass judged in parts a token over several runs that is
    /// wider than a line whole, or began a line with a token wider than one
    /// after spaces another run ended with: either way, the text has to be
    /// written again, knowing the widths.
    misjudged: bool,
    /// Whether the run before ended with a space.
    after_space: bool,
}

impl Tokens {
    /// No token yet, in text whose lines are at most `widest` points wide.
    pub(crate) const fn new(widest: f64) -> Self {
        Self {
            widest,
            known: None,
            closed: Vec::new(),
            across: 0.0,
            parts: 0,
            last_wide: false,
            misjudged: false,
            after_space: false,
        }
    }

    /// Begins a pass over the text, keeping what an earlier one learnt.
    pub(crate) fn restart(&mut self) {
        *self = Self {
            known: self.known.take(),
            ..Self::new(self.widest)
        };
    }

    /// Begins a pass over another text, forgetting what was learnt.
    pub(crate) fn forget(&mut self) {
        *self = Self::new(self.widest);
    }

    /// Whether this pass judged a token in parts that is wider than a line
    /// whole, and so the text has to be written again.
    pub(crate) const fn misjudged(&self) -> bool {
        self.misjudged
    }

    /// Keeps the widths this pass found for the next.
    pub(crate) fn learn(&mut self) {
        let mut known = std::mem::take(&mut self.closed);
        known.push(self.across);
        self.known = Some(known);
    }

    /// Ends the open token where a line is ended by force.
    pub(crate) fn line_break(&mut self) {
        self.close(0.0);
        self.last_wide = false;
    }

    /// Notes the end of a run of `letters`, written as `pieces` and then
    /// `rest`, from which the spaces at its end are taken where the next run
    /// begins with a token wider than a line: the line ends there, and the
    /// next run cannot take them back.
    fn end_run(&mut self, letters: &[char], pieces: &[Piece], rest: &mut String) {
        if self.known.is_some() && self.across <= 0.0 && self.is_wide(0.0) {
            rest.truncate(rest.trim_end_matches(is_reference_space).len());
        }
        if self.known.is_none() && self.after_space && pieces.first() == Some(&Piece::EndLine) {
            self.misjudged = true;
        }
        if let Some(&last) = letters.last() {
            self.after_space = is_reference_space(last);
        }
    }

    /// Whether the open token, `here` points of which are in this run, is
    /// wider than a line.
    fn is_wide(&self, here: f64) -> bool {
        self.known.as_ref().map_or(here > self.widest, |known| {
            known
                .get(self.closed.len())
                .is_some_and(|&whole| whole > self.widest)
        })
    }

    /// Closes the open token, `here` points of which are in this run. One
    /// with no width is not counted: so the open token, after a space, is
    /// the one the next letter begins.
    fn close(&mut self, here: f64) {
        if self.across <= 0.0 {
            return;
        }
        let parts = self.parts + usize::from(here > 0.0);
        if self.known.is_none() && parts > 1 && self.across > self.widest {
            self.misjudged = true;
        }
        self.closed.push(self.across);
        self.across = 0.0;
        self.parts = 0;
    }
}

/// Divides `text`, which follows the text `state` describes, into pieces
/// that end lines where the reference ends them, and moves `state` to its
/// end. A token wider than a line, as `widths` measures its characters, one
/// for each, and `tokens` its runs, gets a line of its own and may end one
/// between any two characters.
pub(crate) fn pieces(
    text: &str,
    state: &mut State,
    tokens: &mut Tokens,
    widths: &[f64],
) -> Vec<Piece> {
    let letters: Vec<char> = text.chars().collect();
    let inside = continuing(state.last, text);
    let wide = wide_letters(&letters, *state, tokens, widths);
    let last_wide = tokens.last_wide;
    tokens.last_wide = wide.last().copied().unwrap_or(last_wide);
    let is_wide = |index: usize| {
        if index == usize::MAX {
            last_wide
        } else {
            wide.get(index).copied().unwrap_or(false)
        }
    };
    let mut pieces = Vec::new();
    let mut run = String::new();
    for (index, &letter) in letters.iter().enumerate() {
        let (reference_breaks, token) = state.step(letter);
        // A zero-width space is a place to end a line and nothing else: it is
        // written as one, and not as text a reader would copy.
        let space = letter == ZERO_WIDTH_SPACE;
        let piece = state.last.filter(|_| !space).and_then(|before| {
            let wide = (is_wide(index), is_wide(index.wrapping_sub(1)));
            let continued = inside.get(index) == Some(&true);
            between(
                state.earlier,
                before,
                letter,
                reference_breaks,
                wide,
                continued,
            )
        });
        let piece = if space { Some(Piece::Open) } else { piece };
        let opened = run.is_empty() && pieces.last() == Some(&Piece::Open);
        if let Some(piece) = piece.filter(|piece| !(opened && *piece == Piece::Open)) {
            // The line ends at the break, and the space before it with it: the
            // engine would count a space before a break it is told to make.
            if piece == Piece::EndLine {
                run.truncate(run.trim_end_matches(is_reference_space).len());
            }
            if !run.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut run)));
            }
            pieces.push(piece);
        }
        if letter == SOFT_HYPHEN {
            if !run.is_empty() {
                pieces.push(Piece::Text(std::mem::take(&mut run)));
            }
            pieces.push(Piece::SoftHyphen);
        } else if !space {
            run.push(letter);
        }
        *state = State {
            last: Some(letter),
            earlier: state.last,
            token,
        };
    }
    tokens.end_run(&letters, &pieces, &mut run);
    if !run.is_empty() {
        pieces.push(Piece::Text(run));
    }
    pieces
}

/// For each of `letters`, whether it is in a token wider than a line.
fn wide_letters(
    letters: &[char],
    mut state: State,
    tokens: &mut Tokens,
    widths: &[f64],
) -> Vec<bool> {
    let mut wide = vec![false; letters.len()];
    let mut start = 0;
    let mut here = 0.0;
    let fill = |wide: &mut Vec<bool>, start: usize, end: usize, is: bool| {
        if is && let Some(token) = wide.get_mut(start..end) {
            token.fill(true);
        }
    };
    for (index, &letter) in letters.iter().enumerate() {
        let (breaks, token) = state.step(letter);
        if breaks || is_reference_space(letter) || letter == ZERO_WIDTH_SPACE {
            fill(&mut wide, start, index, tokens.is_wide(here));
            tokens.close(here);
            start = index;
            here = 0.0;
        }
        if is_reference_space(letter) || letter == ZERO_WIDTH_SPACE {
            start = index + 1;
        } else if letter != SOFT_HYPHEN {
            let letter = widths.get(index).copied().unwrap_or_default();
            here += letter;
            tokens.across += letter;
        }
        state = State {
            last: Some(letter),
            earlier: state.last,
            token,
        };
    }
    fill(&mut wide, start, letters.len(), tokens.is_wide(here));
    tokens.parts += usize::from(here > 0.0);
    wide
}

/// The characters the reference ends a line after, as it ends one at a
/// space. The zero-width space is one too, and is dealt with apart.
const fn is_reference_space(letter: char) -> bool {
    matches!(letter, ' ' | '\t' | '\n' | '\u{B}' | '\r')
}

/// Whether the engine may end a line between `before` and `after`.
///
/// Read from what it does, and wider than that where it is cheap to be: a
/// joiner where the engine would not have ended a line costs nothing but a
/// division of the run.
fn engine_breaks(earlier: Option<char>, before: char, after: char, continued: bool) -> bool {
    if joins(continued, before, after) {
        return false;
    }
    // A hyphen after a Hebrew letter keeps the letter after it.
    if earlier.is_some_and(is_hebrew)
        && matches!(before, '-' | SOFT_HYPHEN | '\u{2010}' | '\u{2013}')
        && !is_hebrew(after)
    {
        return false;
    }
    // What does not break after itself may still be divided from a dash.
    if breaks_after(before) && matches!(after, '\u{A0}' | '\u{2007}' | '\u{2011}' | '\u{202F}') {
        return true;
    }
    if breaking_space(before) {
        return !(after.is_whitespace() || NEVER_AFTER_A_SPACE.contains(after));
    }
    if never_before(after) {
        return false;
    }
    if before == '-' && after.is_numeric() {
        return false;
    }
    breaks_before(after)
        || breaks_after(before)
        || (AFFIXED.contains(before) && AFFIXES.contains(after))
}

/// Whether `letter` is a Hebrew letter.
fn is_hebrew(letter: char) -> bool {
    matches!(u32::from(letter), 0x05D0..=0x05EA | 0x05EF..=0x05F2 | 0xFB1D..=0xFB4F)
}

/// Characters the engine never ends a line before.
fn never_before(letter: char) -> bool {
    letter.is_whitespace() || NEVER_BEFORE.contains(letter)
}

const NEVER_BEFORE: &str = "!\"'),-./:;?]|}\u{AB}\u{AD}\u{BB}\u{2010}\u{2011}\u{2013}\
                            \u{2018}\u{2019}\u{201C}\u{201D}\u{2026}\u{2060}\u{3001}\u{3002}";

/// Characters the engine does not end a line before even where a space
/// comes first.
const NEVER_AFTER_A_SPACE: &str = "!),./:;?]}\u{2060}";

/// Spaces the engine ends a line after.
fn breaking_space(letter: char) -> bool {
    letter.is_whitespace() && !matches!(letter, '\u{A0}' | '\u{2007}' | '\u{202F}')
}

/// Characters a figure or a closing mark may be divided from.
const AFFIXED: &str = "$+\\%,.:;)]\u{A3}\u{A5}\u{B0}\u{20AC}\u{2030}\u{2032}\u{2033}";

/// What those may be divided from.
const AFFIXES: &str = "$%+\\([{\u{A3}\u{A5}\u{B0}\u{20AC}\u{2030}\u{2032}\u{2033}";

/// Characters the engine may end a line before.
fn breaks_before(letter: char) -> bool {
    matches!(
        letter,
        '\u{2014}' | '\u{2E3A}' | '\u{2E3B}' | ZERO_WIDTH_SPACE
    ) || is_ideographic(letter)
}

/// Characters the engine may end a line after.
fn breaks_after(letter: char) -> bool {
    matches!(
        letter,
        '!' | '?'
            | '-'
            | '/'
            | '|'
            | '}'
            | SOFT_HYPHEN
            | '\u{2010}'
            | '\u{2012}'
            | '\u{2013}'
            | '\u{2014}'
            | '\u{2026}'
            | '\u{2027}'
            | '\u{2E3A}'
            | '\u{2E3B}'
    ) || breaking_space(letter)
        || is_ideographic(letter)
}

/// Characters the engine may end a line on either side of, as between
/// ideographs, or between letters of a script written without spaces.
fn is_ideographic(letter: char) -> bool {
    matches!(
        u32::from(letter),
        0x0E00..=0x0EFF
            | 0x1000..=0x109F
            | 0x1100..=0x115F
            | 0x1780..=0x17FF
            | 0x2600..=0x27BF
            | 0x2E80..=0xA4CF
            | 0xAC00..=0xD7A3
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFFEF
            | 0x1F000..=0x1FAFF
            | 0x20000..=0x3FFFD
    )
}

/// What goes between `before` and `letter`, which `earlier` came before:
/// whether the reference ends a line there, whether each of `letter` and
/// `before` is in a token wider than a line, and whether `letter` continues
/// the character `before` is part of.
fn between(
    earlier: Option<char>,
    before: char,
    letter: char,
    reference_breaks: bool,
    (wide, wide_before): (bool, bool),
    continued: bool,
) -> Option<Piece> {
    let starts_wide = wide && (reference_breaks || !wide_before);
    if starts_wide && reference_breaks {
        Some(Piece::EndLine)
    } else if wide && !starts_wide {
        (!joins(continued, before, letter)).then_some(Piece::Open)
    } else if reference_breaks {
        (!engine_breaks(earlier, before, letter, continued)).then_some(Piece::Open)
    } else {
        engine_breaks(earlier, before, letter, continued).then_some(Piece::Hold)
    }
}

/// For each character of `text`, whether it continues the grapheme cluster
/// of the one before it: what a reader takes for one character, as the
/// engine finds them. A line never ends inside one. `last` is the character
/// the text before ended in, which the first of `text` may continue: a mark
/// after a change of formatting.
fn continuing(last: Option<char>, text: &str) -> Vec<bool> {
    let whole: String = last.into_iter().chain(text.chars()).collect();
    let mut continues = Vec::with_capacity(whole.len());
    for cluster in Str::from(whole).clusters() {
        if let Value::Str(cluster) = cluster {
            continues.extend(cluster.chars().enumerate().map(|(at, _)| at > 0));
        }
    }
    if last.is_some() {
        continues.remove(0);
    }
    continues
}

/// Whether nothing may come between `before` and `after`: `after` continues
/// the character `before` is part of, or one of them is a word joiner.
fn joins(continued: bool, before: char, after: char) -> bool {
    continued || before == WORD_JOINER || after == WORD_JOINER
}

#[cfg(test)]
mod tests {
    use super::*;

    fn divided(text: &str, widest: f64) -> Vec<Piece> {
        pieces(
            text,
            &mut State::default(),
            &mut Tokens::new(widest),
            &ones(text),
        )
    }

    /// A width of one for each character of `text`.
    fn ones(text: &str) -> Vec<f64> {
        vec![1.0; text.chars().count()]
    }

    fn text(text: &str) -> Piece {
        Piece::Text(text.to_owned())
    }

    #[test]
    fn a_link_is_held_whole_where_the_engine_would_divide_it() {
        assert_eq!(
            divided("see https://example.com/a/b", 100.0),
            [
                text("see https://"),
                Piece::Hold,
                text("example.com/"),
                Piece::Hold,
                text("a/"),
                Piece::Hold,
                text("b"),
            ]
        );
    }

    #[test]
    fn a_hyphen_before_a_figure_may_end_a_line_as_in_the_reference() {
        assert_eq!(
            divided("25%-50%", 100.0),
            [text("25%-"), Piece::Open, text("50%")]
        );
    }

    #[test]
    fn a_hyphen_that_begins_a_word_ends_no_line() {
        assert_eq!(divided("a -5", 100.0), [text("a -5")]);
    }

    #[test]
    fn an_em_dash_between_words_is_held_on_both_sides() {
        assert_eq!(
            divided("one\u{2014}two", 100.0),
            [
                text("one"),
                Piece::Hold,
                text("\u{2014}"),
                Piece::Hold,
                text("two")
            ]
        );
    }

    #[test]
    fn a_zero_width_space_is_written_as_a_place_to_end_a_line_and_not_as_text() {
        assert_eq!(
            divided("one\u{2014}\u{200b}two", 100.0),
            [
                text("one"),
                Piece::Hold,
                text("\u{2014}"),
                Piece::Open,
                text("two")
            ]
        );
    }

    #[test]
    fn a_word_wider_than_a_line_starts_one_and_may_end_it_anywhere() {
        assert_eq!(
            divided("a bcd", 2.5),
            [
                text("a"),
                Piece::EndLine,
                text("b"),
                Piece::Open,
                text("c"),
                Piece::Open,
                text("d"),
            ]
        );
    }

    #[test]
    fn a_wide_word_that_begins_the_text_ends_no_line_before_it() {
        assert_eq!(
            divided("bcd", 2.5),
            [text("b"), Piece::Open, text("c"), Piece::Open, text("d")]
        );
    }

    #[test]
    fn a_combining_mark_stays_with_its_letter_in_a_wide_word() {
        assert_eq!(
            divided("e\u{301}f", 1.5),
            [text("e\u{301}"), Piece::Open, text("f")]
        );
    }

    #[test]
    fn a_mark_after_a_change_of_run_stays_with_the_letter_before_it() {
        for (letter, mark) in [("e", "\u{301}"), ("\u{1F44D}", "\u{1F3FD}")] {
            let mut tokens = Tokens::new(1.5);
            let runs = [format!("xx{letter}"), format!("{mark}yy")];
            let written = written(&[runs[0].as_str(), runs[1].as_str()], &mut tokens);
            assert_ne!(
                written[1].first(),
                Some(&Piece::Open),
                "{}: {written:?}",
                mark.escape_unicode()
            );
        }
    }

    #[test]
    fn what_came_before_decides_where_the_next_text_may_end_a_line() {
        let mut state = State::default();
        let mut tokens = Tokens::new(100.0);
        pieces("one/", &mut state, &mut tokens, &ones("one/"));

        assert_eq!(
            pieces("two", &mut state, &mut tokens, &ones("two")),
            [Piece::Hold, text("two")]
        );
    }

    #[test]
    fn a_soft_hyphen_ends_lines_in_both_programs_and_is_written_on_its_own() {
        // No break is added or held: both programs end a line after it. It
        // is written apart so that it is not copied where no line ends.
        assert_eq!(
            divided("a\u{ad}b c", 100.0),
            [text("a"), Piece::SoftHyphen, text("b c")]
        );
    }

    /// `runs`, written one after another as one text with lines `widest`
    /// wide, in one pass over `tokens`.
    fn written(runs: &[&str], tokens: &mut Tokens) -> Vec<Vec<Piece>> {
        tokens.restart();
        let mut state = State::default();
        runs.iter()
            .map(|run| pieces(run, &mut state, tokens, &ones(run)))
            .collect()
    }

    #[test]
    fn a_token_over_two_runs_is_divided_once_its_whole_width_is_learnt() {
        let mut tokens = Tokens::new(5.0);
        let judged = written(&["x aaa", "aaa y"], &mut tokens);
        assert!(tokens.misjudged());
        assert_eq!(judged, [vec![text("x aaa")], vec![text("aaa y")]]);

        tokens.learn();
        let divided = written(&["x aaa", "aaa y"], &mut tokens);
        assert!(!tokens.misjudged());
        assert_eq!(
            divided,
            [
                vec![
                    text("x"),
                    Piece::EndLine,
                    text("a"),
                    Piece::Open,
                    text("a"),
                    Piece::Open,
                    text("a")
                ],
                vec![
                    Piece::Open,
                    text("a"),
                    Piece::Open,
                    text("a"),
                    Piece::Open,
                    text("a y")
                ],
            ]
        );
    }

    #[test]
    fn spaces_a_run_ends_with_end_the_line_before_a_wide_token_in_the_next() {
        let mut tokens = Tokens::new(5.0);
        written(&["x ", "aaaaaa y"], &mut tokens);
        assert!(tokens.misjudged());

        tokens.learn();
        let divided = written(&["x ", "aaaaaa y"], &mut tokens);
        assert_eq!(divided[0], [text("x")]);
        assert_eq!(divided[1].first(), Some(&Piece::EndLine));
    }

    #[test]
    fn a_token_within_one_run_is_judged_without_a_second_pass() {
        let mut tokens = Tokens::new(5.0);
        written(&["x aaaaaa", " y"], &mut tokens);
        assert!(!tokens.misjudged());
    }

    #[test]
    fn a_forced_line_break_ends_the_token_before_it() {
        let mut tokens = Tokens::new(5.0);
        tokens.restart();
        let mut state = State::default();
        pieces("x aaa", &mut state, &mut tokens, &ones("x aaa"));
        tokens.line_break();
        let mut state = State::default();
        pieces("aaa", &mut state, &mut tokens, &ones("aaa"));
        assert!(!tokens.misjudged());
        tokens.forget();
        assert!(!tokens.misjudged());
    }
}
