//! Drawing the box around a block: what is behind it, the line around it, and
//! what closes it where a page divides it.
//!
//! The engine makes the last piece of a block on a page as tall as what is in
//! it. A grid inside the block makes it reach the foot of the page, and at the
//! same time keeps the space at the top and at the bottom to the first and the
//! last piece.

use std::fmt::Write as _;

use adocpdf_core::block_look::{Border, BoxLook};
use adocpdf_core::style::{Color, Distance, Edges, LineStyle, RuleStyle};
use adocpdf_domain::document_plan::PlanItem;

use crate::divisions::{BOX_LABEL, END};
use crate::emitter::{Emitter, Owed};
use crate::style::{color, points, stroke};

/// How many elements the engine may have opened around a box that is to reach
/// the foot of each page.
///
/// The engine lays out nothing more than 64 elements deep. A box nested deeper
/// than this is a plain block, which takes one of them and not five, so that a
/// document with a dozen boxes in one another still has its pages.
const DEEPEST: usize = 30;

/// How many elements a box that reaches the foot of each page takes.
pub(crate) const BOX: usize = 5;

/// How many more it takes where something stands beside its content.
pub(crate) const LABELLED: usize = 4;

/// How much of a line is drawn twice where it is double, each a third of it.
const THIRD: f64 = 1.0 / 3.0;

/// How thick the edge of a background without a border is taken to be where a
/// page divides it, as in the reference.
const EDGE: f64 = 0.5;

/// How much thicker than the border the dashes over it are, so that nothing of
/// it shows beside them. From the reference too.
const SWELL: f64 = 1.2;

/// A box that has been begun.
#[derive(Debug)]
#[must_use]
pub(crate) struct Begun {
    /// What ends the expression.
    closing: String,
    /// The space below what is in it.
    pub(crate) bottom: f64,
    /// What is done where a page divides it.
    division: Option<Division>,
    /// How many elements the engine had opened around it.
    nested: usize,
    /// How much narrower than a line of the body the place around it was.
    inset: f64,
}

/// What marks where a box ends, so that the dashes over its edges can be
/// drawn where a page divides it.
#[derive(Debug, Clone, Copy)]
struct Division {
    /// Which box it is, as the number in its label.
    number: usize,
    /// How far the box goes on to the right of its content.
    right: f64,
}

/// The dashes along an edge where a page divides a box, which let show through
/// what is behind it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Cut {
    pub(crate) color: Color,
    pub(crate) width: f64,
    /// How far into the box they are.
    pub(crate) shift: f64,
    /// How far from the sides of the box they begin and end.
    pub(crate) inset: f64,
}

/// What encloses the content of a box: how it opens, how it closes, and how
/// much of the padding the second line of a double border takes.
struct Frame {
    opening: String,
    closing: &'static str,
    taken: f64,
}

/// The color of paper.
const PAPER: Color = Color::rgb(0xFF, 0xFF, 0xFF);

/// How the reference marks that a box goes on over the page's end: it breaks up
/// the line there, with whatever tells the box from what is around it.
fn cut(look: &BoxLook, page: Color) -> Option<Cut> {
    let border = look
        .border
        .map(|border| (border.widths.top.points(), border.color))
        .filter(|(width, _)| *width > 0.0);
    let (color, width, shift) = match (border, look.background) {
        (None, None) => return None,
        (None, Some(_)) => (page, EDGE, EDGE / 2.0),
        (Some((width, color)), _) if color == page => (page, width, width / 2.0),
        (Some((width, color)), Some(background)) if background != color => (background, width, 0.0),
        (Some((width, _)), _) => (page, width, 0.0),
    };
    Some(Cut {
        color,
        width: width * SWELL,
        shift,
        inset: look.radius.points() + border.map_or(0.0, |(width, _)| width),
    })
}

/// A line on one side, or none where it has no thickness.
fn on_side(border: &Border, width: Distance, share: f64) -> String {
    let width = width.points() * share;
    if width <= 0.0 {
        return "none".to_owned();
    }
    let Ok(width) = Distance::from_points(width) else {
        return "none".to_owned();
    };
    stroke(&RuleStyle {
        width,
        color: border.color,
        style: border.style,
    })
}

/// The line around a block, as an argument. Each line of a double one is a
/// `share` of it.
fn around(border: &Border, share: f64) -> String {
    if let Some(width) = border.uniform() {
        return format!(", stroke: {}", on_side(border, width, share));
    }
    let Edges {
        top,
        right,
        bottom,
        left,
    } = border.widths;
    format!(
        ", stroke: (top: {}, right: {}, bottom: {}, left: {})",
        on_side(border, top, share),
        on_side(border, right, share),
        on_side(border, bottom, share),
        on_side(border, left, share),
    )
}

/// Whether `border` is a line at the left and nowhere else.
fn is_rule(border: &Border) -> bool {
    let Edges {
        top, right, bottom, ..
    } = border.widths;
    [top, right, bottom]
        .iter()
        .all(|width| width.points() <= 0.0)
}

/// A double rule beside something, as an admonition's between its label and
/// its text: two lines as thick as the rule, one that far to each side of
/// where the single one would be, as the reference draws it.
fn double_rule(border: &Border, fill: &str, sides: &str) -> Frame {
    let width = border.widths.left.points();
    let line = on_side(
        &Border {
            style: LineStyle::Solid,
            ..*border
        },
        border.widths.left,
        1.0,
    );
    Frame {
        opening: format!(
            "block(width: 100%{fill}, stroke: (left: {line}), outset: (left: {}), \
             block(width: 100%, stroke: (left: {line}), outset: (left: {}), {sides}",
            points(width),
            points(-width),
        ),
        closing: "))",
        taken: 0.0,
    }
}

/// The blocks that draw `look`, whose content is `left` and `right` in from
/// their sides. A double border is a block within a block.
fn frame(look: &BoxLook, left: f64, right: f64) -> Frame {
    let fill = look.background.map_or_else(String::new, |background| {
        format!(", fill: {}", color(background))
    });
    let radius = match look.radius.points() {
        0.0 => String::new(),
        radius => format!(", radius: {}", points(radius)),
    };
    let sides = |left, right| {
        format!(
            "inset: (left: {}, right: {}), ",
            points(left),
            points(right)
        )
    };
    match &look.border {
        Some(border) if border.style == LineStyle::Double && is_rule(border) => {
            double_rule(border, &fill, &sides(left, right))
        }
        Some(border) if border.style == LineStyle::Double => {
            let line = around(border, THIRD);
            let Edges {
                top,
                right: to_the_right,
                bottom,
                left: to_the_left,
            } = border.widths;
            let between = |width: Distance| 2.0 * THIRD * width.points();
            Frame {
                opening: format!(
                    "block(width: 100%{fill}{line}{radius}, \
                     inset: (top: {}, right: {}, bottom: {}, left: {}), \
                     block(width: 100%{line}{radius}, {}",
                    points(between(top)),
                    points(between(to_the_right)),
                    points(between(bottom)),
                    points(between(to_the_left)),
                    sides(left - between(to_the_left), right - between(to_the_right)),
                ),
                closing: "))",
                taken: between(top),
            }
        }
        border => {
            let line = border
                .as_ref()
                .map_or_else(String::new, |border| around(border, 1.0));
            Frame {
                opening: format!(
                    "block(width: 100%{fill}{line}{radius}, {}",
                    sides(left, right)
                ),
                closing: ")",
                taken: 0.0,
            }
        }
    }
}

impl Emitter<'_> {
    /// Whether there is room for `more` elements of the engine inside those
    /// around what comes next.
    pub(crate) const fn has_room_for(&self, more: usize) -> bool {
        self.nested + more <= DEEPEST
    }

    /// Begins a box around what comes next.
    ///
    /// The space above the first thing in it is kept.
    pub(crate) fn begin_box(&mut self, look: &BoxLook) -> Begun {
        self.begin_within(look, "", "")
    }

    /// Begins a box with a rule down its left side, which is as tall as the
    /// piece of the box on each page.
    ///
    /// The rule is the left border of another box in the first, as far in as
    /// makes the edges of the two one.
    pub(crate) fn begin_barred_box(&mut self, look: &BoxLook, bar: &RuleStyle) -> Begun {
        // The reference draws a quotation's rule as one line whatever its
        // style says, so a double one is a single line as thick as it.
        let solid;
        let bar = if bar.style == LineStyle::Double {
            solid = RuleStyle {
                style: LineStyle::Solid,
                ..*bar
            };
            &solid
        } else {
            bar
        };
        let line = bar.width.points();
        let left = look.padding.left.points() - line / 2.0;
        let padding = Edges {
            left: Distance::from_points(left).unwrap_or_default(),
            ..look.padding
        };
        let Frame {
            opening, closing, ..
        } = frame(look, line / 2.0, 0.0);
        let begun = self.begin_beside(look, Some(bar), padding, &opening, closing);
        // The outer box holds the content half the rule's width in, and the
        // inner one the rest of the padding.
        self.inset += line / 2.0;
        begun
    }

    /// Begins the box of `look` with `cell`, a cell of a grid, at the left of
    /// its content, and `rule` between the two.
    pub(crate) fn begin_labelled_box(
        &mut self,
        look: &BoxLook,
        cell: &str,
        rule: Option<&RuleStyle>,
    ) -> Begun {
        let Frame {
            opening, closing, ..
        } = frame(look, 0.0, 0.0);
        let opening = format!("{opening}grid(columns: (auto, 1fr), {cell}, ");
        let closing = format!("){closing}");
        let mut begun = self.begin_beside(look, rule, look.padding, &opening, &closing);
        begun.nested = self.nested - BOX;
        self.nested += LABELLED;
        begun
    }

    /// Begins a box with `rule` at its left, inside one that has been opened
    /// for what `look` has to draw.
    fn begin_beside(
        &mut self,
        look: &BoxLook,
        rule: Option<&RuleStyle>,
        padding: Edges,
        opening: &str,
        closing: &str,
    ) -> Begun {
        let inner = BoxLook {
            border: rule.map(|rule| Border {
                widths: Edges {
                    left: rule.width,
                    ..Edges::default()
                },
                color: rule.color,
                style: rule.style,
            }),
            padding,
            ..BoxLook::default()
        };
        let mut begun = self.begin_within(&inner, opening, closing);
        begun.division = self.division(look, padding.right);
        begun
    }

    /// Begins a box in the place between `opening` and `closing`.
    fn begin_within(&mut self, look: &BoxLook, opening: &str, closing: &str) -> Begun {
        let padding = look.padding;
        let frame = frame(look, padding.left.points(), padding.right.points());
        let division = self.division(look, padding.right);
        let (grid, end) = if self.has_room_for(BOX) {
            ("grid(columns: (100%,), ", ")")
        } else {
            ("", "")
        };
        let nested = self.nested;
        self.nested += BOX;
        let inset = self.inset;
        self.inset += padding.left.points() + padding.right.points();
        let _ = writeln!(self.out, "{opening}{}{grid}[", frame.opening);
        let above = padding.top.points() - frame.taken;
        if above != 0.0 {
            let _ = writeln!(self.out, "#v({})", points(above));
        }
        self.opens = true;
        Begun {
            closing: format!("]{end}{}{closing}", frame.closing),
            bottom: padding.bottom.points() - frame.taken,
            division,
            nested,
            inset,
        }
    }

    /// What is drawn where a page divides a box that is `right` further to the
    /// right than its content. Nothing is, where the box does not reach the
    /// foot of the page.
    fn division(&mut self, look: &BoxLook, right: Distance) -> Option<Division> {
        let page = self.theme.background().unwrap_or(PAPER);
        let cut = cut(look, page).filter(|_| self.has_room_for(BOX))?;
        self.cuts.push(cut);
        Some(Division {
            number: self.cuts.len(),
            right: right.points(),
        })
    }

    /// Ends a box, after the space below its content has been written.
    pub(crate) fn end_box(&mut self, begun: Begun) {
        let Begun {
            closing,
            division,
            nested,
            inset,
            ..
        } = begun;
        self.nested = nested;
        self.inset = inset;
        if let Some(Division { number, right }) = division {
            // Where the box ends, at its right edge, and the box itself are
            // found after layout; see `crate::divisions`.
            let _ = write!(
                self.out,
                "#place(right, dx: {}, [#metadata({number})<{END}>])\n{closing}<{BOX_LABEL}{number}>",
                points(right),
            );
        } else {
            self.out.push_str(&closing);
        }
        self.opens = false;
        self.owed = Owed::default();
    }

    /// Emits what is in a box and the space below it.
    ///
    /// A last line of text keeps that space with it: where a page has room for
    /// the line and not for the space, the line goes to the next page. Below
    /// anything else the space is cut off there.
    pub(crate) fn fill_box(&mut self, children: &[PlanItem], bottom: f64) {
        self.gutter = matches!(children, [.., PlanItem::Paragraph { .. }]).then_some(bottom);
        self.children(children);
        self.pad_below(bottom);
    }

    /// Writes the space below the last thing in a box, unless its last line has
    /// it already.
    pub(crate) fn pad_below(&mut self, bottom: f64) {
        self.gutter = None;
        let below = std::mem::take(&mut self.owed).leading + bottom;
        if !std::mem::take(&mut self.padded) && below != 0.0 {
            let _ = writeln!(self.out, "#v({})", points(below));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn border(width: f64, color: Color) -> Border {
        let width = Distance::from_points(width).unwrap();
        Border {
            widths: Edges {
                top: width,
                right: width,
                bottom: width,
                left: width,
            },
            color,
            style: LineStyle::Solid,
        }
    }

    const GRAY: Color = Color::rgb(0x80, 0x80, 0x80);

    #[test]
    fn the_edge_at_a_division_lets_through_what_tells_the_box_apart() {
        let of = |background, border| {
            cut(
                &BoxLook {
                    background,
                    border,
                    ..BoxLook::default()
                },
                PAPER,
            )
            .map(|cut| (cut.color, cut.width, cut.shift))
        };

        assert_eq!(of(None, None), None);
        assert_eq!(of(Some(GRAY), None), Some((PAPER, 0.6, 0.25)));
        assert_eq!(
            of(Some(GRAY), Some(border(1.0, Color::BLACK))),
            Some((GRAY, 1.2, 0.0))
        );
        assert_eq!(
            of(Some(GRAY), Some(border(1.0, GRAY))),
            Some((PAPER, 1.2, 0.0))
        );
        assert_eq!(of(None, Some(border(1.0, GRAY))), Some((PAPER, 1.2, 0.0)));
        assert_eq!(
            of(Some(GRAY), Some(border(1.0, PAPER))),
            Some((PAPER, 1.2, 0.5))
        );
    }
}
