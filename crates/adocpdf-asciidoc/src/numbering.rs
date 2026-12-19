//! Which sections are numbered, and with what.
//!
//! The parser numbers sections too, and since 0.32 it leaves a glossary or a
//! preface unnumbered as Asciidoctor PDF does. Its count still differs from
//! the one the page needs: it numbers a section under an unnumbered one as if
//! that one had a number (`1.1`), numbers a manual page's name and
//! synopsis, and has no numbers for a book's parts. So the count is kept here,
//! by the rule `initialize_section` and `assign_numeral` apply in Asciidoctor
//! PDF, and the parser is asked only for an appendix's letter. How deep the numbers are shown,
//! `sectnumlevels`, is no part of it: a section too deep to show its number
//! is counted all the same.
//!
//! The count departs from Asciidoctor's in three places, where Asciidoctor
//! prints something no author asked for. A numbered section inside an
//! unnumbered one, an unnumbered part included, begins at its own number
//! (`1.`), not with the stop of the number missing in front of it (`.1.`). A
//! number inside an appendix begins with the appendix's letter (`A.1.`) even
//! where the appendix is itself nested (`1.A.1.`). And a book's `[sect1]`
//! chapter is counted with the other chapters, not separately, which gives two
//! chapters one number.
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
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Rules {
    /// Whether the document is a book, whose level-1 sections are chapters.
    pub book: bool,
    /// Whether the document is a manual page, whose name and synopsis sections
    /// are special.
    pub manual_page: bool,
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
    /// The letter the parser gave this section, if it saw an appendix.
    pub letter: Option<&'a str>,
    /// Whether a book's parts are numbered here, which `sectnums` has no say
    /// in.
    pub number_parts: bool,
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
    /// Its letter. Only an appendix has one, and an appendix has no number.
    pub letter: Option<String>,
}

impl Assigned {
    /// The caption of an appendix that has `word` before its letter, or none,
    /// without a trailing space.
    pub(crate) fn caption(&self, word: Option<&str>) -> Option<String> {
        let letter = self.letter.as_ref()?;
        Some(word.map_or_else(|| format!("{letter}."), |word| format!("{word} {letter}:")))
    }
}

/// What the sections inside another take from it.
#[derive(Debug, Clone, Default)]
struct Scope {
    prefix: Prefix,
    special: bool,
    numbered: bool,
    /// How many numbered sections it directly holds so far, parts included.
    counted: usize,
}

/// What the number of a nested section begins with.
#[derive(Debug, Clone, Default)]
enum Prefix {
    #[default]
    Nothing,
    Number(SectionNumber),
    /// An appendix's letter, or a part's numeral.
    Label(String),
}

/// Numbers sections as they are entered, in document order.
#[derive(Debug)]
pub(crate) struct Numbering {
    rules: Rules,
    numbered: Numbered,
    /// The document itself, then every section still open.
    open: Vec<Scope>,
    sections: usize,
    chapters: usize,
    /// The letter of the last appendix, or the one the document says its
    /// appendices come after.
    last_letter: Option<String>,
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
            chapters: 0,
            last_letter: None,
            parser_is_behind: false,
        }
    }

    /// Records that `sectnums` has changed, for the sections from here on.
    pub(crate) const fn switch(&mut self, numbered: Numbered) {
        self.numbered = numbered;
    }

    /// Records that the next appendix takes the letter after this one.
    pub(crate) fn letter_after(&mut self, letter: &str) {
        self.last_letter = Some(letter.to_owned());
    }

    /// Opens a section inside whichever is open, and numbers it.
    pub(crate) fn enter(&mut self, source: &Source<'_>) -> Assigned {
        let style = self.style(source);
        self.sections += 1;
        let level = real_level(source.level, source.style, self.rules.book);

        let parent = self.open.last().cloned().unwrap_or_default();
        // Asciidoctor never numbers a level-zero section by `sectnums`.
        let on = level > 0 && self.numbered != Numbered::Nothing;
        let numbered = match style {
            Style::Appendix => true,
            Style::Special => on && self.numbered == Numbered::Everything,
            Style::Chapter | Style::Ordinary => on && (!parent.special || parent.numbered),
        };

        let part = if source.number_parts && self.rules.book && level == 0 {
            PartNumber::new(self.next_in_scope()).ok()
        } else {
            None
        };

        let mut number = None;
        let mut letter = None;
        let mut prefix = Prefix::Nothing;
        if style == Style::Appendix {
            let issued = self.letter(source);
            prefix = Prefix::Label(issued.clone());
            letter = Some(issued);
        } else if let Some(part) = part {
            prefix = Prefix::Label(part.to_string());
        } else if numbered {
            number = self.number(level, &parent.prefix);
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
            letter,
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
    fn number(&mut self, level: usize, prefix: &Prefix) -> Option<SectionNumber> {
        if self.rules.book && level == 1 {
            self.chapters += 1;
            return SectionNumber::new(vec![self.chapters]).ok();
        }

        let place = self.next_in_scope();
        match prefix {
            Prefix::Number(parent) if level > 1 => {
                let mut components = parent.components().to_vec();
                components.push(place);
                match parent.label() {
                    Some(label) => SectionNumber::labelled(label, components).ok(),
                    None => SectionNumber::new(components).ok(),
                }
            }
            Prefix::Label(label) if level > 1 => SectionNumber::labelled(label, vec![place]).ok(),
            _ => SectionNumber::new(vec![place]).ok(),
        }
    }

    /// The place of the next section in the one that is open. The parts of a
    /// book are counted with whatever other sections are beside them and have
    /// a number, chapters and appendices apart.
    fn next_in_scope(&mut self) -> usize {
        self.open.last_mut().map_or(1, |scope| {
            scope.counted += 1;
            scope.counted
        })
    }

    /// The letter of the next appendix.
    ///
    /// The parser letters an appendix written at level one. One written at
    /// level zero, which is how a book with parts sets an appendix beside
    /// them, it takes for a part; from there on the letters are counted here,
    /// on from the last one it gave.
    fn letter(&mut self, source: &Source<'_>) -> String {
        let letter = match source.letter {
            Some(letter) if !self.parser_is_behind => letter.to_owned(),
            _ => {
                self.parser_is_behind = true;
                letter_following(self.last_letter.as_deref())
            }
        };
        self.last_letter = Some(letter.clone());
        letter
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

/// The level a section really has: a part of a book is the only thing at level
/// zero that is not ordinary, so a special section written there is at level
/// one, and an abstract is a chapter of the book it is in.
pub(crate) fn real_level(level: usize, style: Option<&str>, book: bool) -> usize {
    match style {
        None => level,
        Some("abstract") if book => 1,
        Some(style) if is_level_style(style) => level,
        Some(_) => level.max(1),
    }
}

/// The letter an appendix takes after the one that had `last`: A to Z, then
/// AA, AB and on. A document that counts its appendices in digits has the next
/// number.
fn letter_following(last: Option<&str>) -> String {
    let Some(last) = last.filter(|last| !last.is_empty()) else {
        return "A".to_owned();
    };
    if let Ok(number) = last.parse::<u32>() {
        return number.saturating_add(1).to_string();
    }

    // Counted up from the right, carrying as an odometer does.
    let mut letters: Vec<char> = last.chars().collect();
    for letter in letters.iter_mut().rev() {
        match letter {
            'Z' => *letter = 'A',
            'z' => *letter = 'a',
            _ => {
                *letter = char::from_u32(u32::from(*letter) + 1).unwrap_or('A');
                return letters.into_iter().collect();
            }
        }
    }
    letters.insert(0, if last.starts_with('z') { 'a' } else { 'A' });
    letters.into_iter().collect()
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
                    ..Source::default()
                });
                let prefix = assigned
                    .caption(Some("Appendix"))
                    .or_else(|| assigned.number.map(|number| number.to_string()));
                prefix.map_or_else(|| title.to_owned(), |prefix| format!("{prefix} {title}"))
            })
            .collect()
    }

    fn article() -> Rules {
        Rules::default()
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
    fn nothing_is_numbered_unless_the_document_asks() {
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
            let mut numbering = Numbering::new(Rules { book, ..article() });
            [None, Some("preface"), None].map(|style| {
                let assigned = numbering.enter(&Source {
                    style,
                    number_parts,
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
        assert_eq!(
            headings(
                Numbered::Nothing,
                article(),
                &[(1, Some("appendix"), "x"), (2, None, "y")]
            ),
            ["Appendix A: x", "y"]
        );
    }

    #[test]
    fn an_appendix_without_a_caption_keeps_its_letter() {
        let assigned = Numbering::new(article()).enter(&Source {
            level: 1,
            style: Some("appendix"),
            ..Source::default()
        });

        assert_eq!(assigned.caption(None).as_deref(), Some("A."));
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

    /// The captions of three appendices, as `letters` from the parser.
    fn captions(numbering: &mut Numbering, letters: [Option<&str>; 3]) -> [String; 3] {
        letters.map(|letter| {
            let assigned = numbering.enter(&Source {
                level: 1,
                style: Some("appendix"),
                letter,
                ..Source::default()
            });
            numbering.leave();
            assigned.caption(Some("Annex")).unwrap()
        })
    }

    #[test]
    fn the_parser_s_letters_are_used_while_it_keeps_count() {
        let mut numbering = Numbering::new(article());
        assert_eq!(
            captions(&mut numbering, [Some("\u{3b2}"), Some("\u{3b3}"), None]),
            ["Annex \u{3b2}:", "Annex \u{3b3}:", "Annex \u{3b4}:"]
        );
    }

    #[test]
    fn letters_go_on_here_once_the_parser_has_missed_one() {
        let mut numbering = Numbering::new(article());
        assert_eq!(
            captions(&mut numbering, [Some("D"), None, Some("E")]),
            ["Annex D:", "Annex E:", "Annex F:"]
        );

        let mut numbering = Numbering::new(article());
        numbering.letter_after("C");
        assert_eq!(
            captions(&mut numbering, [None, Some("D"), None]),
            ["Annex D:", "Annex E:", "Annex F:"]
        );
    }

    #[test]
    fn letters_go_on_after_z() {
        for (last, next) in [
            ("", "A"),
            ("A", "B"),
            ("Z", "AA"),
            ("BZ", "CA"),
            ("ZZ", "AAA"),
            ("c", "d"),
            ("z", "aa"),
            ("9", "10"),
        ] {
            assert_eq!(letter_following(Some(last)), next, "after {last:?}");
        }
        assert_eq!(letter_following(None), "A");
    }

    #[test]
    fn leaving_more_sections_than_were_entered_keeps_the_document_open() {
        let mut numbering = Numbering::new(article());
        numbering.switch(Numbered::Ordinary);
        numbering.leave();

        let source = Source {
            level: 1,
            ..Source::default()
        };
        assert_eq!(
            numbering.enter(&source).number,
            SectionNumber::new(vec![1]).ok()
        );
    }
}
