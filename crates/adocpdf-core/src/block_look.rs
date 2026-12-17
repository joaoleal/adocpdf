//! What a theme says about the blocks of a document: the box around each, and
//! what is particular to one kind.

use crate::document::AdmonitionKind;
use crate::length::Length;
use crate::look::VerticalAlignment;
use crate::presentation::{Alignment, ListMarker};
use crate::style::{Color, Distance, Edges, LineStyle, RuleStyle, TextChange};

/// What is drawn behind and around a block.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BoxLook {
    /// The colour behind it.
    pub background: Option<Color>,
    /// The line around it.
    pub border: Option<Border>,
    /// How round its corners are.
    pub radius: Distance,
    /// How far in its content is.
    pub padding: Edges,
}

/// A line around a block, as thick on each side as its theme says.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Border {
    /// How thick it is. A side without a thickness is not drawn.
    pub widths: Edges,
    /// Its colour.
    pub color: Color,
    /// How it is drawn.
    pub style: LineStyle,
}

impl Border {
    /// How thick it is, where that is the same on every side.
    #[must_use]
    pub fn uniform(&self) -> Option<Distance> {
        let Edges {
            top,
            right,
            bottom,
            left,
        } = self.widths;
        (top == right && right == bottom && bottom == left).then_some(top)
    }
}

/// How a block of one kind is set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BlockLook {
    /// The style of its text.
    pub text: TextChange,
    /// What is around it.
    pub frame: BoxLook,
}

/// How code and literal blocks are set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CodeLook {
    /// The text and the box.
    pub block: BlockLook,
    /// The size its text never goes below to make a line fit.
    pub least_size: Option<Length>,
}

/// How sidebars are set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SidebarLook {
    /// The text and the box.
    pub block: BlockLook,
    /// The style of its title.
    pub title: TextChange,
    /// How the lines of its title sit, where that is not how body text does.
    pub title_alignment: Option<Alignment>,
    /// The space below its title.
    pub title_margin_bottom: Distance,
}

/// How admonitions are set.
#[derive(Debug, Clone, PartialEq)]
pub struct AdmonitionLook {
    /// The text and the box.
    pub block: BlockLook,
    /// The rule between the label and the text.
    pub rule: Option<RuleStyle>,
    /// The style of every label.
    pub label: TextChange,
    /// What the label of each kind has of its own.
    pub kinds: AdmonitionKinds,
    /// How the label sits in a column wider than it is.
    pub label_alignment: Alignment,
    /// Where the label is in the height of the block.
    pub label_place: VerticalAlignment,
    /// How wide its column is at least.
    pub label_min_width: Distance,
    /// The space on either side of the label, where it is not that of the text.
    pub label_padding: Option<Edges>,
}

impl Default for AdmonitionLook {
    fn default() -> Self {
        Self {
            block: BlockLook::default(),
            rule: None,
            label: TextChange::default(),
            kinds: AdmonitionKinds::default(),
            label_alignment: Alignment::Center,
            label_place: VerticalAlignment::Middle,
            label_min_width: Distance::ZERO,
            label_padding: None,
        }
    }
}

/// A style for the label of each kind of admonition.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AdmonitionKinds {
    /// Of a note.
    pub note: TextChange,
    /// Of a tip.
    pub tip: TextChange,
    /// Of something important.
    pub important: TextChange,
    /// Of a caution.
    pub caution: TextChange,
    /// Of a warning.
    pub warning: TextChange,
}

impl AdmonitionKinds {
    /// The style for `kind`.
    #[must_use]
    pub const fn of(&self, kind: AdmonitionKind) -> &TextChange {
        match kind {
            AdmonitionKind::Note => &self.note,
            AdmonitionKind::Tip => &self.tip,
            AdmonitionKind::Important => &self.important,
            AdmonitionKind::Caution => &self.caution,
            AdmonitionKind::Warning => &self.warning,
        }
    }
}

/// How quotations, or verses, are set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct QuoteLook {
    /// The text and the box.
    pub block: BlockLook,
    /// The rule down its left side.
    pub bar: Option<RuleStyle>,
    /// The style of the line that says who it is from.
    pub cite: TextChange,
}

/// How a thematic break is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BreakLook {
    /// The line.
    pub rule: Option<RuleStyle>,
    /// The space around it.
    pub padding: Edges,
}

/// How lists are set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ListLook {
    /// How far the text of an item is from that around the list.
    pub indent: Distance,
    /// The space between two items.
    pub item_spacing: Distance,
    /// How the lines of an item sit, where that is not how body text does.
    pub alignment: Option<Alignment>,
    /// The style of the numeral of an item.
    pub numeral: TextChange,
    /// The style of each other marker.
    pub markers: Markers,
}

/// A style for each marker an item can have in place of a numeral.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Markers {
    /// A filled round bullet.
    pub disc: TextChange,
    /// A hollow round bullet.
    pub circle: TextChange,
    /// A square bullet.
    pub square: TextChange,
    /// The box of an item that is done.
    pub checked: TextChange,
    /// The box of one that is not.
    pub unchecked: TextChange,
}

impl Markers {
    /// The style of the bullet `marker`.
    #[must_use]
    pub const fn bullet(&self, marker: ListMarker) -> &TextChange {
        match marker {
            ListMarker::Disc => &self.disc,
            ListMarker::Circle => &self.circle,
            ListMarker::Square => &self.square,
        }
    }
}

/// How description lists are set.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DescriptionLook {
    /// The style of a term.
    pub term: TextChange,
    /// The space between a term and its description, or the next term.
    pub term_spacing: Distance,
    /// How far in a description is.
    pub indent: Distance,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::FontStyle;

    fn styled(style: FontStyle) -> TextChange {
        TextChange {
            style: Some(style),
            ..TextChange::default()
        }
    }

    #[test]
    fn a_border_is_uniform_only_where_every_side_is_as_thick() {
        let one = Distance::from_points(1.0).unwrap();
        let all = Edges {
            top: one,
            right: one,
            bottom: one,
            left: one,
        };
        let border = |widths| Border {
            widths,
            color: Color::BLACK,
            style: LineStyle::Solid,
        };

        assert_eq!(border(all).uniform(), Some(one));
        for widths in [
            Edges {
                top: Distance::ZERO,
                ..all
            },
            Edges {
                left: Distance::ZERO,
                ..all
            },
        ] {
            assert_eq!(border(widths).uniform(), None);
        }
    }

    #[test]
    fn each_kind_of_admonition_has_a_style_for_its_label() {
        let kinds = AdmonitionKinds {
            note: styled(FontStyle::Normal),
            tip: styled(FontStyle::Bold),
            important: styled(FontStyle::Italic),
            caution: styled(FontStyle::BoldItalic),
            warning: TextChange::default(),
        };

        assert_eq!(kinds.of(AdmonitionKind::Note), &kinds.note);
        assert_eq!(kinds.of(AdmonitionKind::Tip), &kinds.tip);
        assert_eq!(kinds.of(AdmonitionKind::Important), &kinds.important);
        assert_eq!(kinds.of(AdmonitionKind::Caution), &kinds.caution);
        assert_eq!(kinds.of(AdmonitionKind::Warning), &kinds.warning);
    }

    #[test]
    fn each_bullet_has_a_style() {
        let markers = Markers {
            disc: styled(FontStyle::Bold),
            circle: styled(FontStyle::Italic),
            square: styled(FontStyle::Normal),
            ..Markers::default()
        };

        assert_eq!(markers.bullet(ListMarker::Disc), &markers.disc);
        assert_eq!(markers.bullet(ListMarker::Circle), &markers.circle);
        assert_eq!(markers.bullet(ListMarker::Square), &markers.square);
    }

    #[test]
    fn a_label_is_in_the_middle_of_its_column_unless_told_otherwise() {
        let look = AdmonitionLook::default();

        assert_eq!(look.label_alignment, Alignment::Center);
        assert_eq!(look.label_place, VerticalAlignment::Middle);
    }
}
