//! The source as the parser has to see it to read it as Asciidoctor does.
//!
//! The two do not agree on every line of a list. Where Asciidoctor would end a
//! paragraph or a list somewhere else, the lines that say so are added here,
//! before the document is parsed, once and as a whole. Nothing is parsed apart
//! from the rest, so counters, footnotes and attributes are what they would be.
//!
//! No text is ever taken away without a word: what [`Changes`] can drop is a
//! `+`, a blank line, a comment, and something declared about a block that does
//! not come, which is reported. [`Reading::location`] says where in the source
//! something is.

mod blocks;
mod changes;
mod extent;
mod item;
mod line;
mod style;

use std::borrow::Cow;
use std::collections::BTreeSet;

use adocpdf_domain::error::SourceLocation;
use adocpdf_domain::ports::SkippedConstruct;

use self::changes::Changes;
use self::line::Line;

pub(crate) use self::line::is_directive;

/// A document's source, with what has to be added to it.
#[derive(Debug)]
pub(crate) struct Reading<'src> {
    text: Cow<'src, str>,
    /// For each line of the text, the line of the source it is and how many
    /// characters it lost at its start. Empty if nothing was changed.
    origins: Vec<(u32, u32)>,
    /// The lines of the text that a group begins on.
    groups: BTreeSet<u32>,
    skipped: Vec<SkippedConstruct>,
}

impl<'src> Reading<'src> {
    /// Reads the source.
    pub(crate) fn of(source: &'src str) -> Self {
        let lines: Vec<Line<'src>> = source
            .lines()
            .enumerate()
            .map(|(number, text)| Line {
                text: text.trim_end(),
                number,
                continues: false,
            })
            .collect();
        let mut changes = Changes::to(lines.clone());
        blocks::read(&lines, &mut changes);
        changes.write(source)
    }

    /// What to give the parser.
    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    /// Where in the source something is that is at `location` in the text.
    pub(crate) fn location(&self, location: SourceLocation) -> SourceLocation {
        let index = usize::try_from(location.line).unwrap_or(0).checked_sub(1);
        match index.and_then(|index| self.origins.get(index)) {
            Some((line, lost)) => SourceLocation::new(*line, location.column.saturating_add(*lost)),
            None => location,
        }
    }

    /// Whether the block that begins on `line` of the text is only there to
    /// hold others together.
    pub(crate) fn is_group(&self, line: u32) -> bool {
        self.groups.contains(&line)
    }

    /// What is in the source and neither in the text nor where it belongs, and
    /// where in the source.
    pub(crate) fn skipped(&self) -> &[SkippedConstruct] {
        &self.skipped
    }
}
