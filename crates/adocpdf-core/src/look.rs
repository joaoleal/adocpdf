//! What a theme says about each kind of thing on a page.
//!
//! Everything here is a checked value, so what a theme asks for can be drawn
//! without asking again whether it means anything. Every distance and colour
//! that reaches a page comes from one of these.

use std::collections::{BTreeMap, BTreeSet};

use crate::block_look::{
    AdmonitionLook, BlockLook, BreakLook, CodeLook, DescriptionLook, ListLook, QuoteLook,
    SidebarLook,
};
use crate::document::HeadingLevel;
use crate::presentation::Alignment;
use crate::style::{
    Color, Distance, Edges, FontStyle, InlineLook, LetterCase, Place, RuleStyle, TextChange,
};

/// The look of everything a theme styles besides its body text.
///
/// The default is what a theme that says nothing asks for: text like the text
/// around it, and no space of its own.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Look {
    /// Headings, from that of a part down.
    pub headings: Headings,
    /// Paragraphs.
    pub prose: Prose,
    /// How far below a block that is not text the next one is.
    pub block_margin: Distance,
    /// Code within a line.
    pub codespan: InlineLook,
    /// Marked text.
    pub mark: InlineLook,
    /// Text with a role, by the name of the role.
    pub roles: BTreeMap<String, InlineLook>,
    /// The title of a block.
    pub caption: CaptionLook,
    /// The abstract of a document.
    pub abstract_block: AbstractLook,
    /// Code and literal blocks.
    pub code: CodeLook,
    /// Examples.
    pub example: BlockLook,
    /// Sidebars.
    pub sidebar: SidebarLook,
    /// Admonitions.
    pub admonition: AdmonitionLook,
    /// Quotations.
    pub quote: QuoteLook,
    /// Verses.
    pub verse: QuoteLook,
    /// Thematic breaks.
    pub thematic_break: BreakLook,
    /// Lists.
    pub list: ListLook,
    /// Description lists.
    pub description: DescriptionLook,
    /// The header of a document on a page of its own.
    pub title_page: TitlePageLook,
    /// The table of contents.
    pub contents: ContentsLook,
    /// The foot of each page.
    pub footer: FooterLook,
}

impl Look {
    /// How text with the role `name` is set, where the theme says.
    #[must_use]
    pub fn role(&self, name: &str) -> Option<&InlineLook> {
        self.roles.get(name)
    }
}

/// Which heading a look is for.
///
/// One more than a section's level: the first is for the title of an article
/// and for the parts of a book, and a chapter has the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HeadingRank(u8);

impl HeadingRank {
    /// The title of an article, or a part of a book.
    pub const TOP: Self = Self(1);

    /// A chapter, and the title of a table of contents.
    pub const CHAPTER: Self = Self(2);

    /// Every rank, from the top one down.
    pub const ALL: [Self; 6] = [Self(1), Self(2), Self(3), Self(4), Self(5), Self(6)];

    /// How many ranks there are. Anything deeper is set like the last.
    const LOWEST: u8 = 6;

    /// The heading of a section as deep as `level`.
    #[must_use]
    pub fn of(level: HeadingLevel) -> Self {
        Self((level.get() + 1).min(Self::LOWEST))
    }

    /// The rank as a number from 1 to 6, the one in the names of a theme's
    /// keys.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// How headings are set.
#[derive(Debug, Clone, PartialEq)]
pub struct Headings {
    ranks: [HeadingLook; 6],
    /// How much room there must be below a heading for what follows it.
    pub min_height_after: Distance,
    /// How the lines of the title of a document sit, above its text.
    pub title_alignment: Alignment,
}

impl Headings {
    /// Headings of six ranks, from the top one down.
    #[must_use]
    pub const fn new(ranks: [HeadingLook; 6], min_height_after: Distance) -> Self {
        Self {
            ranks,
            min_height_after,
            title_alignment: Alignment::Center,
        }
    }

    /// The look of headings of `rank`.
    #[must_use]
    pub fn of(&self, rank: HeadingRank) -> &HeadingLook {
        let [first, rest @ ..] = &self.ranks;
        usize::from(rank.get())
            .checked_sub(2)
            .and_then(|place| rest.get(place))
            .unwrap_or(first)
    }
}

impl Default for Headings {
    fn default() -> Self {
        Self::new(Default::default(), Distance::ZERO)
    }
}

/// How one rank of heading is set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HeadingLook {
    /// The style of its text.
    pub text: TextChange,
    /// How its lines sit, where that is not how body text does.
    pub alignment: Option<Alignment>,
    /// The space above it, unless it begins a page.
    pub margin_top: Distance,
    /// The space above it where it begins a page.
    pub margin_page_top: Distance,
    /// The space below it.
    pub margin_bottom: Distance,
}

/// How paragraphs are set.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Prose {
    /// The space below one.
    pub margin_bottom: Distance,
    /// The space below one that another follows, where it is not the same.
    pub margin_inner: Option<Distance>,
    /// How far in the first line of one is.
    pub indent: Distance,
    /// How far in the first line of one that follows another is, where the
    /// others have no indent.
    pub indent_inner: Distance,
}

/// How the title of a block is set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CaptionLook {
    /// The style of its text.
    pub text: TextChange,
    /// How its lines sit, where that is not how body text does.
    pub alignment: Option<Alignment>,
    /// What is behind it.
    pub background: Option<Color>,
    /// The space between it and its block.
    pub margin_inside: Distance,
    /// The space on its other side.
    pub margin_outside: Distance,
}

/// How an abstract is set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AbstractLook {
    /// The style of its text.
    pub text: TextChange,
    /// How its lines sit, where that is not how body text does.
    pub alignment: Option<Alignment>,
    /// The space around it.
    pub padding: Edges,
    /// What its first line has of its own.
    pub first_line: FirstLineLook,
    /// The style of its title.
    pub title: TextChange,
    /// How the lines of its title sit, where that is not how body text does.
    pub title_alignment: Option<Alignment>,
    /// The space above its title.
    pub title_margin_top: Distance,
    /// The space below its title.
    pub title_margin_bottom: Distance,
}

/// What the first line of a text has of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FirstLineLook {
    /// The face, in addition to what the rest of the text has, or in its place
    /// where it is [`FontStyle::Normal`].
    pub style: Option<FontStyle>,
    /// The colour.
    pub color: Option<Color>,
    /// What is done to its letters.
    pub letter_case: Option<LetterCase>,
}

impl FirstLineLook {
    /// Whether the first line is set like the rest.
    #[must_use]
    pub const fn is_plain(&self) -> bool {
        self.style.is_none() && self.color.is_none() && self.letter_case.is_none()
    }
}

/// How the header of a document is set on a page of its own.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TitlePageLook {
    /// The colour of the page, where it is not that of the others.
    pub background: Option<Color>,
    /// How its lines sit, where that is not how body text does.
    pub alignment: Option<Alignment>,
    /// The style of all its text.
    pub text: TextChange,
    /// How far down the title is.
    pub title_top: Option<Place>,
    /// The title.
    pub title: TitlePagePart,
    /// The subtitle.
    pub subtitle: TitlePagePart,
    /// The authors.
    pub authors: TitlePagePart,
    /// The revision.
    pub revision: TitlePagePart,
}

/// How one line of a title page is set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TitlePagePart {
    /// Whether it is left out.
    pub hidden: bool,
    /// The style of its text.
    pub text: TextChange,
    /// The space around it.
    pub margin: Edges,
}

/// How a table of contents is set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContentsLook {
    /// The style of everything but the entries and the title.
    pub text: TextChange,
    /// The style of its title, on top of that of a chapter's heading.
    pub title: TextChange,
    /// How the lines of its title sit, where that is not how a chapter's do.
    pub title_alignment: Option<Alignment>,
    /// The space above the first entry.
    pub margin_top: Distance,
    /// How far each level is set in from the one above.
    pub indent: Distance,
    /// How far the lines of an entry after its first are set in.
    pub hanging_indent: Distance,
    /// The style of the entries of each rank.
    pub entries: [TextChange; 6],
    /// What leads from an entry to its page number.
    pub leader: LeaderLook,
}

impl ContentsLook {
    /// The style of the entry of a heading of `rank`.
    #[must_use]
    pub fn entry(&self, rank: HeadingRank) -> &TextChange {
        let [first, rest @ ..] = &self.entries;
        usize::from(rank.get())
            .checked_sub(2)
            .and_then(|place| rest.get(place))
            .unwrap_or(first)
    }
}

/// What leads from an entry of the contents to its page number.
#[derive(Debug, Clone, PartialEq)]
pub struct LeaderLook {
    /// What is repeated.
    pub content: String,
    /// Its style, on top of that of the contents.
    pub text: TextChange,
    /// Which levels of section have one, where not all do. A part is level
    /// zero.
    pub levels: Option<BTreeSet<u8>>,
}

impl LeaderLook {
    /// What is repeated where a theme does not say.
    pub const DOTS: &'static str = ". ";

    /// Whether entries of `rank` have one.
    #[must_use]
    pub fn reaches(&self, rank: HeadingRank) -> bool {
        self.levels
            .as_ref()
            .is_none_or(|levels| levels.contains(&(rank.get() - 1)))
    }
}

impl Default for LeaderLook {
    fn default() -> Self {
        Self {
            content: Self::DOTS.to_owned(),
            text: TextChange::default(),
            levels: None,
        }
    }
}

/// Where something sits in the height it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VerticalAlignment {
    /// At the top.
    Top,
    /// Halfway down.
    #[default]
    Middle,
    /// At the bottom.
    Bottom,
}

/// How the foot of a page is drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FooterLook {
    /// The style of its text.
    pub text: TextChange,
    /// How tall it is, measured from the foot of the page. With no height it is
    /// not drawn.
    pub height: Distance,
    /// What is behind it.
    pub background: Option<Color>,
    /// The rule along its top.
    pub border: Option<RuleStyle>,
    /// The space inside it.
    pub padding: Edges,
    /// Where its text is in the height it has.
    pub alignment: VerticalAlignment,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::length::Length;
    use crate::style::{Decoration, DecorationLine, Size};

    fn sized(points: f64) -> TextChange {
        TextChange {
            size: Some(Size::Fixed(Length::from_points(points).unwrap())),
            ..TextChange::default()
        }
    }

    fn level(level: u8) -> HeadingRank {
        HeadingRank::of(HeadingLevel::new(level).unwrap())
    }

    #[test]
    fn each_rank_of_heading_has_its_own_look() {
        let ranks = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(|size| HeadingLook {
            text: sized(size),
            ..HeadingLook::default()
        });
        let headings = Headings::new(ranks, Distance::ZERO);

        assert_eq!(headings.of(HeadingRank::TOP).text, sized(1.0));
        for depth in HeadingLevel::MIN..=HeadingLevel::MAX {
            let expected = sized(f64::from(depth.min(5)) + 1.0);
            assert_eq!(headings.of(level(depth)).text, expected);
        }
    }

    #[test]
    fn the_contents_have_a_style_for_each_rank() {
        let contents = ContentsLook {
            entries: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(sized),
            ..ContentsLook::default()
        };

        assert_eq!(contents.entry(HeadingRank::TOP), &sized(1.0));
        assert_eq!(contents.entry(level(1)), &sized(2.0));
        assert_eq!(contents.entry(level(5)), &sized(6.0));
    }

    #[test]
    fn a_leader_reaches_every_level_unless_some_are_named() {
        let mut leader = LeaderLook::default();
        assert!(leader.reaches(HeadingRank::TOP));
        assert!(leader.reaches(level(3)));

        leader.levels = Some(BTreeSet::from([2]));
        assert!(leader.reaches(level(2)));
        assert!(!leader.reaches(level(1)));
        assert!(!leader.reaches(HeadingRank::TOP));
    }

    #[test]
    fn a_first_line_is_plain_until_something_is_asked_of_it() {
        assert!(FirstLineLook::default().is_plain());
        assert!(
            !FirstLineLook {
                style: Some(FontStyle::Bold),
                ..FirstLineLook::default()
            }
            .is_plain()
        );
    }

    #[test]
    fn a_role_is_found_by_its_name() {
        let struck = InlineLook {
            text: TextChange {
                decoration: Some(Decoration {
                    line: DecorationLine::LineThrough,
                    color: None,
                    width: Distance::from_points(1.0).unwrap(),
                }),
                ..TextChange::default()
            },
            ..InlineLook::default()
        };
        let look = Look {
            roles: BTreeMap::from([("gone".to_owned(), struck.clone())]),
            ..Look::default()
        };

        assert_eq!(look.role("gone"), Some(&struck));
        assert_eq!(look.role("here"), None);
    }
}
