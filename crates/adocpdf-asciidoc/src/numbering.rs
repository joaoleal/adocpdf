//! Which sections are numbered, and with what.
//!
//! The parser numbers sections too, but it numbers a glossary or a preface
//! like any other section and counts on from it, where Asciidoctor PDF leaves
//! it unnumbered and counts past it. The page is meant to match Asciidoctor
//! PDF, so the count is kept here, by the rule `initialize_section` and
//! `assign_numeral` apply there. From the parser comes only what it gets
//! right: whether numbering is on at a given section, which takes in
//! `sectnums` being switched part-way and `sectnumlevels`.
//!
//! The count departs from Asciidoctor's in three places, where Asciidoctor prints
//! something no author asked for. A numbered section inside an unnumbered one
//! begins at its own number (`1.`), not with the stops of the numbers missing
//! in front of it (`.1.`). A number inside an appendix begins with the
//! appendix's letter (`A.1.`) even where the appendix is itself nested
//! (`1.A.1.`). And a book's `[sect1]` chapter is counted with the
//! other chapters, not separately, which gives two chapters one number.
//!
//! The walk is told of each section as it is entered and left, in document
//! order, and knows nothing of the parser's types.

use adocpdf_core::numbering::{PartNumber, SectionNumber};

/// Which sections `sectnums` asks to have numbered, at some point in the
/// document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Numbered {
    /// None of them.
    #[default]
    Nothing,
    /// Every section that is not special.
    Ordinary,
    /// Special sections too, which is what `all` asks for.
    Everything,
}

/// What a document's attributes say about numbering, for the whole of it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Rules {
    /// Whether the document is a book, whose level-1 sections are chapters.
    pub book: bool,
    /// Whether the document is a manual page, whose name and synopsis sections
    /// are special.
    pub manual_page: bool,
    /// Whether a book's parts are numbered, which `sectnums` has no say in.
    pub number_parts: bool,
    /// The word set before an appendix's letter, if there is one.
    pub appendix_caption: Option<String>,
}

/// What numbering needs to know about one section.
#[derive(Debug, Clone, Default)]
pub(crate) struct Source<'a> {
    /// The level the source wrote, zero for a part.
    pub level: usize,
    /// The section's style, if it declares one.
    pub style: Option<&'a str>,
    /// The heading's text.
    pub title: &'a str,
    /// Whether the parser numbered this section.
    pub numbering_on: bool,
    /// The caption the parser gave this section, if it saw an appendix.
    pub caption: Option<&'a str>,
    /// The appendix letter the parser's number for this section begins with.
    pub letter: Option<&'a str>,
}

/// What a section's heading carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Assigned {
    /// The level the section really has: a special section written at level
    /// zero is at level one.
    pub level: usize,
    /// Its number as a part of a book, if it is a part and has one.
    pub part: Option<PartNumber>,
    /// Its number, if it has one.
    pub number: Option<SectionNumber>,
    /// Its caption, without a trailing space. Only an appendix has one, and an
    /// appendix has no number.
    pub caption: Option<String>,
}

/// What the sections inside another take from it.
#[derive(Debug, Clone, Default)]
struct Scope {
    prefix: Prefix,
    special: bool,
    numbered: bool,
    /// How many numbered sections it directly holds so far.
    counted: usize,
}

/// What the number of a nested section begins with.
#[derive(Debug, Clone, Default)]
enum Prefix {
    #[default]
    Nothing,
    Number(SectionNumber),
    /// The appendix letter, or `None` where the parser's own is the one to use.
    Letter(Option<String>),
}

/// Numbers sections as they are entered, in document order.
#[derive(Debug)]
pub(crate) struct Numbering {
    rules: Rules,
    numbered: Numbered,
    /// The document itself, then every section still open.
    open: Vec<Scope>,
    sections: usize,
    parts: usize,
    chapters: usize,
    appendices: usize,
    /// Whether an appendix the parser does not recognise has gone by, after
    /// which its letters are behind.
    parser_is_behind: bool,
}

impl Numbering {
    pub(crate) fn new(rules: Rules) -> Self {
        Self {
            rules,
            numbered: Numbered::default(),
            open: vec![Scope::default()],
            sections: 0,
            parts: 0,
            chapters: 0,
            appendices: 0,
            parser_is_behind: false,
        }
    }

    /// Records that `sectnums` has changed, for the sections from here on.
    pub(crate) const fn switch(&mut self, numbered: Numbered) {
        self.numbered = numbered;
    }

    /// Opens a section inside whichever is open, and numbers it.
    pub(crate) fn enter(&mut self, source: &Source<'_>) -> Assigned {
        let style = self.style(source);
        self.sections += 1;
        let level = match style {
            Style::Chapter => 1,
            Style::Ordinary => source.level,
            Style::Special | Style::Appendix => source.level.max(1),
        };

        let parent = self.open.last().cloned().unwrap_or_default();
        // The parser numbers nothing at level zero, so a section moved up from
        // there is asked about directly.
        let on =
            source.numbering_on || (source.level != level && self.numbered != Numbered::Nothing);
        let numbered = match style {
            Style::Appendix => true,
            Style::Special => on && self.numbered == Numbered::Everything,
            Style::Chapter | Style::Ordinary => on && (!parent.special || parent.numbered),
        };

        let part = if self.rules.number_parts && self.rules.book && level == 0 {
            self.parts += 1;
            PartNumber::new(self.parts).ok()
        } else {
            None
        };

        let mut number = None;
        let mut caption = None;
        let mut prefix = Prefix::Nothing;
        if style == Style::Appendix {
            let (text, letter) = self.letter(source);
            caption = Some(text);
            prefix = Prefix::Letter(letter);
        } else if numbered {
            number = self.number(level, source, &parent.prefix);
            prefix = number.clone().map_or(Prefix::Nothing, Prefix::Number);
        }

        self.open.push(Scope {
            prefix,
            special: parent.special || matches!(style, Style::Special | Style::Appendix),
            numbered,
            counted: 0,
        });
        Assigned {
            level,
            part,
            number,
            caption,
        }
    }

    /// Closes the innermost open section.
    pub(crate) fn leave(&mut self) {
        if self.open.len() > 1 {
            self.open.pop();
        }
    }

    fn style(&self, source: &Source<'_>) -> Style {
        match source.style {
            Some("abstract") if self.rules.book => Style::Chapter,
            Some("appendix") => Style::Appendix,
            Some(style) if is_level_style(style) => Style::Ordinary,
            Some(_) => Style::Special,
            None if self.rules.manual_page && self.is_manual_matter(source.title) => Style::Special,
            None => Style::Ordinary,
        }
    }

    /// Whether a manual page's section is its synopsis, or the name section it
    /// opens with. Asciidoctor takes the second out of the document and sets
    /// one of its own in its place, which it does not number.
    fn is_manual_matter(&self, title: &str) -> bool {
        title.eq_ignore_ascii_case("synopsis")
            || (self.sections == 0 && title.eq_ignore_ascii_case("name"))
    }

    /// The next number at `level`: chapters count through the whole book, and
    /// every other section among the numbered sections beside it.
    fn number(
        &mut self,
        level: usize,
        source: &Source<'_>,
        prefix: &Prefix,
    ) -> Option<SectionNumber> {
        if self.rules.book && level == 1 {
            self.chapters += 1;
            return SectionNumber::new(vec![self.chapters]).ok();
        }

        let scope = self.open.last_mut()?;
        scope.counted += 1;
        let place = scope.counted;

        match prefix {
            Prefix::Number(parent) if level > 1 => {
                let mut components = parent.components().to_vec();
                components.push(place);
                match parent.letter() {
                    Some(letter) => SectionNumber::in_appendix(letter, components).ok(),
                    None => SectionNumber::new(components).ok(),
                }
            }
            Prefix::Letter(letter) if level > 1 => {
                let letter = letter.as_deref().or(source.letter)?;
                SectionNumber::in_appendix(letter, vec![place]).ok()
            }
            _ => SectionNumber::new(vec![place]).ok(),
        }
    }

    /// The caption of the next appendix, and its letter where the parser's
    /// cannot be used.
    ///
    /// The parser letters an appendix written at level one. One written at
    /// level zero, which is how a book with parts sets an appendix beside
    /// them, it takes for a part; from there on the letters are counted here.
    fn letter(&mut self, source: &Source<'_>) -> (String, Option<String>) {
        self.appendices += 1;

        match source.caption {
            Some(caption) if !self.parser_is_behind => (caption.trim_end().to_owned(), None),
            _ => {
                self.parser_is_behind = true;
                let letter = letter_at(self.appendices);
                let caption = self.rules.appendix_caption.as_ref().map_or_else(
                    || format!("{letter}."),
                    |label| format!("{label} {letter}:"),
                );
                (caption, Some(letter))
            }
        }
    }
}

/// What a section's style makes of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Style {
    Ordinary,
    /// `[abstract]` in a book, which is a chapter whatever level it is at.
    Chapter,
    Special,
    Appendix,
}

/// Whether `style` is one of `sect0` to `sect9`, which names an ordinary
/// section by its level.
pub(crate) fn is_level_style(style: &str) -> bool {
    style
        .strip_prefix("sect")
        .is_some_and(|level| level.len() == 1 && level.bytes().all(|byte| byte.is_ascii_digit()))
}

/// The letter of the `count`th appendix: A to Z, then AA, AB and on.
fn letter_at(count: usize) -> String {
    let mut letters = Vec::new();
    let mut rest = count;
    while rest > 0 {
        rest -= 1;
        letters.push(char::from(b'A' + u8::try_from(rest % 26).unwrap_or(0)));
        rest /= 26;
    }
    letters.iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A section as the tests write one: level, style, title.
    type Written = (usize, Option<&'static str>, &'static str);

    /// Numbers a flat list of sections, nesting each by its level as the
    /// parser would, and returns each heading as a reader would see it.
    fn headings(numbered: Numbered, rules: Rules, sections: &[Written]) -> Vec<String> {
        let mut numbering = Numbering::new(rules);
        numbering.switch(numbered);
        let mut levels: Vec<usize> = Vec::new();

        sections
            .iter()
            .map(|&(level, style, title)| {
                while levels.last().is_some_and(|&open| open >= level) {
                    levels.pop();
                    numbering.leave();
                }
                levels.push(level);

                let assigned = numbering.enter(&Source {
                    level,
                    style,
                    title,
                    numbering_on: numbered != Numbered::Nothing && level > 0,
                    letter: Some("parser's"),
                    ..Source::default()
                });
                let prefix = assigned
                    .caption
                    .or_else(|| assigned.number.map(|number| number.to_string()));
                prefix.map_or_else(|| title.to_owned(), |prefix| format!("{prefix} {title}"))
            })
            .collect()
    }

    fn article() -> Rules {
        Rules {
            appendix_caption: Some("Appendix".to_owned()),
            ..Rules::default()
        }
    }

    #[test]
    fn nested_sections_take_hierarchical_numbers() {
        assert_eq!(
            headings(
                Numbered::Ordinary,
                article(),
                &[
                    (1, None, "a"),
                    (2, None, "b"),
                    (2, None, "c"),
                    (1, None, "d"),
                    (2, None, "e")
                ]
            ),
            ["1. a", "1.1. b", "1.2. c", "2. d", "2.1. e"]
        );
    }

    #[test]
    fn nothing_is_numbered_unless_the_parser_says_numbering_is_on() {
        assert_eq!(
            headings(
                Numbered::Nothing,
                article(),
                &[(1, None, "a"), (2, None, "b")]
            ),
            ["a", "b"]
        );
    }

    #[test]
    fn a_special_section_and_what_it_holds_consume_no_number() {
        assert_eq!(
            headings(
                Numbered::Ordinary,
                article(),
                &[
                    (1, None, "a"),
                    (1, Some("preface"), "p"),
                    (2, None, "inside"),
                    (1, None, "b"),
                ]
            ),
            ["1. a", "p", "inside", "2. b"]
        );
    }

    #[test]
    fn every_section_is_numbered_when_the_document_asks_for_all() {
        assert_eq!(
            headings(
                Numbered::Everything,
                article(),
                &[
                    (1, None, "a"),
                    (1, Some("glossary"), "g"),
                    (2, None, "inside"),
                    (1, None, "b"),
                ]
            ),
            ["1. a", "2. g", "2.1. inside", "3. b"]
        );
    }

    #[test]
    fn a_style_naming_a_level_is_not_special() {
        assert_eq!(
            headings(
                Numbered::Ordinary,
                article(),
                &[(1, Some("sect1"), "a"), (1, Some("section"), "b")]
            ),
            ["1. a", "b"]
        );
        assert!(is_level_style("sect4"));
        for other in ["sect", "sect12", "sectx", "preface", "section"] {
            assert!(!is_level_style(other), "{other}");
        }
    }

    #[test]
    fn a_name_is_special_only_where_a_manual_page_opens_with_it() {
        let manual = Rules {
            manual_page: true,
            ..article()
        };

        assert_eq!(
            headings(
                Numbered::Ordinary,
                manual,
                &[(1, None, "NAME"), (1, None, "a"), (1, None, "Name")]
            ),
            ["NAME", "1. a", "2. Name"]
        );
        assert_eq!(
            headings(Numbered::Ordinary, article(), &[(1, None, "Name")]),
            ["1. Name"]
        );
    }

    #[test]
    fn a_synopsis_is_special_in_a_manual_page_only() {
        let manual = Rules {
            manual_page: true,
            ..article()
        };
        let sections = [(1, None, "Synopsis"), (1, None, "Options")];

        assert_eq!(
            headings(Numbered::Ordinary, manual, &sections),
            ["Synopsis", "1. Options"]
        );
        assert_eq!(
            headings(Numbered::Ordinary, article(), &sections),
            ["1. Synopsis", "2. Options"]
        );
    }

    #[test]
    fn an_abstract_is_a_chapter_in_a_book_and_special_elsewhere() {
        let book = Rules {
            book: true,
            ..article()
        };
        let sections = [(1, Some("abstract"), "a"), (1, None, "b")];

        assert_eq!(
            headings(Numbered::Ordinary, book, &sections),
            ["1. a", "2. b"]
        );
        assert_eq!(
            headings(Numbered::Ordinary, article(), &sections),
            ["a", "1. b"]
        );
    }

    #[test]
    fn chapters_count_across_parts_and_other_sections_within_their_parent() {
        let book = Rules {
            book: true,
            ..article()
        };

        assert_eq!(
            headings(
                Numbered::Ordinary,
                book,
                &[
                    (0, None, "P"),
                    (1, None, "a"),
                    (2, None, "x"),
                    (1, None, "b"),
                    (0, None, "Q"),
                    (1, None, "c"),
                    (2, None, "y"),
                ]
            ),
            ["P", "1. a", "1.1. x", "2. b", "Q", "3. c", "3.1. y"]
        );
    }

    #[test]
    fn parts_are_numbered_in_a_book_that_asks() {
        let parts = |book, number_parts| {
            let mut numbering = Numbering::new(Rules {
                book,
                number_parts,
                ..article()
            });
            [None, Some("preface"), None].map(|style| {
                let assigned = numbering.enter(&Source {
                    style,
                    ..Source::default()
                });
                numbering.leave();
                assigned.part
            })
        };

        assert_eq!(
            parts(true, true),
            [PartNumber::new(1).ok(), None, PartNumber::new(2).ok()],
            "a preface written beside the parts is not one"
        );
        assert_eq!(parts(true, false), [None; 3]);
        assert_eq!(parts(false, true), [None; 3]);
    }

    #[test]
    fn an_appendix_is_lettered_and_numbers_what_it_holds() {
        assert_eq!(
            headings(
                Numbered::Ordinary,
                article(),
                &[
                    (1, None, "a"),
                    (1, Some("appendix"), "x"),
                    (2, None, "y"),
                    (3, None, "z"),
                    (1, Some("appendix"), "w"),
                    (1, None, "b"),
                ]
            ),
            [
                "1. a",
                "Appendix A: x",
                "A.1. y",
                "A.1.1. z",
                "Appendix B: w",
                "2. b"
            ]
        );
    }

    #[test]
    fn an_appendix_is_lettered_when_nothing_is_numbered() {
        let rules = Rules {
            appendix_caption: None,
            ..article()
        };

        assert_eq!(
            headings(
                Numbered::Nothing,
                rules,
                &[(1, Some("appendix"), "x"), (2, None, "y")]
            ),
            ["A. x", "y"]
        );
    }

    #[test]
    fn a_special_section_at_level_zero_is_at_level_one() {
        let mut numbering = Numbering::new(Rules {
            book: true,
            ..article()
        });
        numbering.switch(Numbered::Everything);
        let glossary = Source {
            style: Some("glossary"),
            ..Source::default()
        };

        let assigned = numbering.enter(&glossary);

        assert_eq!(assigned.level, 1);
        assert_eq!(
            assigned.number,
            SectionNumber::new(vec![1]).ok(),
            "the parser numbers nothing at level zero, so the rule decides"
        );
    }

    #[test]
    fn the_parser_s_caption_and_letter_are_used_while_it_keeps_count() {
        let mut numbering = Numbering::new(article());
        let appendix = Source {
            level: 1,
            style: Some("appendix"),
            caption: Some("Annex \u{3b2}: "),
            ..Source::default()
        };
        let inside = Source {
            level: 2,
            numbering_on: true,
            letter: Some("\u{3b2}"),
            ..Source::default()
        };

        assert_eq!(
            numbering.enter(&appendix).caption.as_deref(),
            Some("Annex \u{3b2}:")
        );
        assert_eq!(
            numbering.enter(&inside).number,
            SectionNumber::in_appendix("\u{3b2}", vec![1]).ok()
        );
    }

    #[test]
    fn letters_are_counted_here_once_the_parser_has_missed_one() {
        let mut numbering = Numbering::new(Rules {
            book: true,
            ..article()
        });
        let caption = |numbering: &mut Numbering, level, caption| {
            let assigned = numbering.enter(&Source {
                level,
                style: Some("appendix"),
                caption,
                ..Source::default()
            });
            numbering.leave();
            assigned.caption.unwrap()
        };

        assert_eq!(
            [
                caption(&mut numbering, 1, Some("Appendix A: ")),
                caption(&mut numbering, 0, None),
                caption(&mut numbering, 1, Some("Appendix B: ")),
            ],
            ["Appendix A:", "Appendix B:", "Appendix C:"]
        );
    }

    #[test]
    fn letters_go_on_after_z() {
        for (count, letter) in [(1, "A"), (26, "Z"), (27, "AA"), (52, "AZ"), (54, "BB")] {
            assert_eq!(letter_at(count), letter);
        }
    }

    #[test]
    fn leaving_more_sections_than_were_entered_keeps_the_document_open() {
        let mut numbering = Numbering::new(article());
        numbering.leave();

        let source = Source {
            level: 1,
            numbering_on: true,
            ..Source::default()
        };
        assert_eq!(
            numbering.enter(&source).number,
            SectionNumber::new(vec![1]).ok()
        );
    }
}
