//! Writing a theme's values as engine markup.
//!
//! Nothing else writes a size, a colour or a distance. Each value comes from a
//! type that has checked it, so what is written here is numbers, words from a
//! closed list, and names that went through [`string_literal`].

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use adocpdf_core::fonts::FontCatalog;
use adocpdf_core::style::{
    Color, Decoration, DecorationLine, Distance, FontStyle, InlineLook, LineStyle, RuleStyle,
    TextStyle,
};
use adocpdf_core::typography::FontFamily;

use typst::foundations::{Str, Value};

use crate::fonts::{Fonts, LAST_RESORT_FAMILY, Reach};
use crate::markup::string_literal;

/// How far below the baseline a line under text is, in points. No key of a
/// theme changes it, in Asciidoctor PDF either.
const UNDERLINE_DEPTH: f64 = 1.25;

/// How far up a line through text is, as a share of how far its letters reach.
const STRIKE_HEIGHT: f64 = 0.3;

/// The size of raised and lowered text, against the text around it.
const SCRIPT_SIZE: f64 = 0.583;

/// How far raised text is raised, as a share of how far its letters reach.
const RAISE: f64 = 0.85;

/// Turns styles into markup, and keeps count of the faces they need.
#[derive(Debug)]
pub(crate) struct Styles<'a> {
    fonts: &'a Fonts,
    /// What follows a typeface in every list of them.
    behind: Vec<String>,
    /// The theme's fallback families, in order: where the engine looks for
    /// a character a typeface lacks.
    fallbacks: Vec<FontFamily>,
    used: RefCell<BTreeSet<(FontFamily, FontStyle)>>,
    /// The paragraph the text being written is in, once its faces are known.
    paragraph: Cell<Option<Paragraph>>,
    /// What the text written so far has shown of its paragraph.
    seen: Cell<Seen>,
}

/// What the edges of a run depend on beyond its own face and size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Paragraph {
    /// How far below the baseline the deepest face of the paragraph reaches,
    /// at its size, in points: the lower edge of every run in it.
    pub(crate) deepest: f64,
    /// Half of what the paragraph's line height adds, above each run.
    pub(crate) half_leading: f64,
}

/// What the text written so far has shown of its paragraph.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Seen {
    /// How far below the baseline its deepest face reaches, in points.
    pub(crate) deepest: f64,
    /// Whether any of it is in a face or a size whose edges are not those of
    /// the text around it.
    pub(crate) mixed: bool,
}

/// The arguments of a `text` instruction, by name.
pub(crate) type Arguments = Vec<(&'static str, String)>;

impl<'a> Styles<'a> {
    pub(crate) fn new(fonts: &'a Fonts, catalog: &FontCatalog) -> Self {
        let behind = catalog
            .fallbacks()
            .iter()
            .map(FontFamily::as_str)
            .chain([LAST_RESORT_FAMILY])
            .map(string_literal)
            .collect();
        Self {
            fonts,
            behind,
            fallbacks: catalog.fallbacks().to_vec(),
            used: RefCell::default(),
            paragraph: Cell::new(None),
            seen: Cell::new(Seen::default()),
        }
    }

    /// Every face something was set in so far.
    pub(crate) fn used(&self) -> BTreeSet<(FontFamily, FontStyle)> {
        self.used.borrow().clone()
    }

    /// Sets the paragraph what is written next is in, and returns the one it
    /// was in. Nothing, and each run keeps the edges of the text around it.
    pub(crate) fn enter(&self, paragraph: Option<Paragraph>) -> Option<Paragraph> {
        self.paragraph.replace(paragraph)
    }

    /// Starts watching the text written next, and returns what was seen
    /// before.
    pub(crate) fn watch(&self) -> Seen {
        self.seen.replace(Seen::default())
    }

    /// Notes that text is set in `style`.
    pub(crate) fn note(&self, style: &TextStyle) {
        let mut seen = self.seen.get();
        seen.deepest = seen.deepest.max(self.depth(style));
        self.seen.set(seen);
    }

    /// What was seen since [`Styles::watch`], which goes on as `before`.
    pub(crate) fn seen(&self, before: Seen) -> Seen {
        self.seen.replace(before)
    }

    /// How far below the baseline the letters of `style` reach, in points.
    pub(crate) fn depth(&self, style: &TextStyle) -> f64 {
        self.reach(style).descent * style.size.points()
    }

    /// The edges of a run in `style` in `paragraph`: every run as deep as the
    /// deepest, and each as high as its own letters and line gap, so that
    /// two lines are as far apart as the reference sets them, whatever is on
    /// the one above.
    pub(crate) fn edges_in(&self, style: &TextStyle, paragraph: Paragraph) -> Arguments {
        let reach = self.reach(style);
        let height = (reach.above() + reach.descent) * style.size.points();
        vec![
            (
                "top-edge",
                points(height - paragraph.deepest + paragraph.half_leading),
            ),
            ("bottom-edge", points(-paragraph.deepest)),
        ]
    }

    /// The edges the text around a paragraph in `paragraph` needs, where they
    /// are not those it has: as deep as the paragraph, and no higher than
    /// either its own height or its runs' rule would make it.
    pub(crate) fn edges_around(&self, style: &TextStyle, paragraph: Paragraph) -> Arguments {
        let own = self.arguments(style, false);
        let reach = self.reach(style);
        let size = style.size.points();
        let height = (reach.above() + reach.descent) * size;
        let top = (reach.above() * size).min(height - paragraph.deepest) + paragraph.half_leading;
        [
            ("top-edge", points(top)),
            ("bottom-edge", points(-paragraph.deepest)),
        ]
        .into_iter()
        .filter(|argument| !own.contains(argument))
        .collect()
    }

    pub(crate) fn reach(&self, style: &TextStyle) -> Reach {
        self.fonts.reach(&style.family, style.style)
    }

    /// How wide `letter` is in `style`, in points.
    pub(crate) fn width(&self, letter: char, style: &TextStyle) -> f64 {
        self.fonts.width(letter, &style.family, style.style) * style.size.points()
    }

    /// How wide each character of `text` is drawn in `style`, in points. A
    /// character made of several has its width on the first of them, and
    /// the rest have none.
    pub(crate) fn widths(&self, text: &str, style: &TextStyle) -> Vec<f64> {
        let size = style.size.points();
        let mut widths = Vec::with_capacity(text.len());
        for cluster in Str::from(text).clusters() {
            let Value::Str(cluster) = cluster else {
                continue;
            };
            let width = self.fonts.cluster_width(
                cluster.as_str(),
                &style.family,
                &self.fallbacks,
                style.style,
            );
            widths.push(width * size);
            widths.extend(cluster.chars().skip(1).map(|_| 0.0));
        }
        widths
    }

    /// Something that cannot be seen on a line, which reaches `below` further
    /// down than the letters of `style` do and so keeps as much room under the
    /// line.
    pub(crate) fn room_below(&self, style: &TextStyle, below: f64) -> String {
        let down = points(
            self.reach(style)
                .descent
                .mul_add(style.size.points(), below),
        );
        format!("box(width: 0pt, height: {down}, baseline: {down})")
    }

    /// Everything the engine has to know to set text in `style`.
    ///
    /// The edges of a line are given as lengths and not left to the engine,
    /// which would take them from whichever font each letter ends up in: a line
    /// is as tall as its own typeface makes it, whatever is in it. Half of what
    /// the line height adds is above the letters; the other half is between
    /// this line and the next, as the paragraph's leading.
    ///
    /// `flipped` says that the engine has the opposite of what it is told for
    /// upright and slanted, as it does inside its own emphasis.
    pub(crate) fn arguments(&self, style: &TextStyle, flipped: bool) -> Arguments {
        self.used
            .borrow_mut()
            .insert((style.family.clone(), style.style));
        let reach = self.reach(style);
        let size = style.size.points();
        let slanted = style.style.is_italic() != flipped;
        let mut families = vec![string_literal(style.family.as_str())];
        families.extend(self.behind.iter().cloned());
        let word =
            |condition, yes: &str, no: &str| string_literal(if condition { yes } else { no });
        vec![
            ("font", format!("({})", families.join(", "))),
            ("size", points(size)),
            ("weight", word(style.style.is_bold(), "bold", "regular")),
            ("style", word(slanted, "italic", "normal")),
            ("fill", color(style.color)),
            ("kerning", style.kerning.to_string()),
            (
                "top-edge",
                points(reach.above().mul_add(size, half_leading(style))),
            ),
            ("bottom-edge", points(-reach.descent * size)),
        ]
    }

    /// The edges of a line set in `style` below one set in `above`, in the same
    /// paragraph: the distance between the two is the height of the lower.
    pub(crate) fn edges_below(&self, above: &TextStyle, style: &TextStyle) -> Arguments {
        let [upper, lower] = [above, style].map(|style| {
            let reach = self.reach(style);
            let size = style.size.points();
            (reach.above() * size, reach.descent * size)
        });
        vec![
            (
                "top-edge",
                points(lower.0 + lower.1 - upper.1 + half_leading(above)),
            ),
            ("bottom-edge", points(-lower.1)),
        ]
    }

    /// `content` set in `style`, where the text around it is in `around`.
    pub(crate) fn text(
        &self,
        content: &str,
        around: &TextStyle,
        style: &TextStyle,
        flipped: bool,
    ) -> String {
        let before = self.arguments(around, flipped);
        let after = self.arguments(style, flipped);
        let edge = |(name, _): &(&str, String)| name.ends_with("-edge");
        if after
            .iter()
            .filter(|argument| edge(argument))
            .any(|argument| !before.contains(argument))
        {
            let mut seen = self.seen.get();
            seen.mixed = true;
            self.seen.set(seen);
        }
        let paragraph = self.paragraph.get();
        let changed: Arguments = after
            .into_iter()
            // Until the paragraph's faces are known nothing moves a line: its
            // edges are those of the text around it.
            .filter(|argument| !edge(argument) && !before.contains(argument))
            .chain(paragraph.map_or_else(Vec::new, |paragraph| {
                let around = self.edges_in(around, paragraph);
                self.edges_in(style, paragraph)
                    .into_iter()
                    .filter(|argument| !around.contains(argument))
                    .collect()
            }))
            .collect();
        if changed.is_empty() {
            content.to_owned()
        } else {
            format!("text({}, {content})", listed(&changed))
        }
    }

    /// `content` with a line along it.
    pub(crate) fn decorated(
        &self,
        content: &str,
        decoration: Decoration,
        style: &TextStyle,
    ) -> String {
        let stroke = format!(
            "{} + {}",
            points(decoration.width.points()),
            color(decoration.color.unwrap_or(style.color))
        );
        let (function, offset) = match decoration.line {
            DecorationLine::Underline => ("underline(evade: false, ", UNDERLINE_DEPTH),
            DecorationLine::LineThrough => {
                let height = self.reach(style).ascent * style.size.points();
                ("strike(", -STRIKE_HEIGHT * height)
            }
        };
        format!(
            "{function}offset: {}, stroke: {stroke}, {content})",
            points(offset)
        )
    }

    /// `content` with a box behind it, if `look` has anything to draw.
    ///
    /// The box reaches past the text on every side, and the text is moved away
    /// from its neighbours by as much. The engine would divide a word at such a
    /// space, so where one goes on beside the box it is held together.
    pub(crate) fn boxed(
        &self,
        content: &str,
        look: &InlineLook,
        style: &TextStyle,
        joins: Joins,
    ) -> String {
        if look.background.is_none() && look.border.is_none() {
            return content.to_owned();
        }
        let reach = self.reach(style);
        let size = style.size.points();
        let offset = look.offset.points();
        let fill = look.background.map_or_else(|| "none".to_owned(), color);
        let stroke = look.border.map_or_else(
            || "none".to_owned(),
            |border| {
                format!(
                    "{} + {}",
                    points(border.width.points()),
                    color(border.color)
                )
            },
        );
        let highlighted = format!(
            "highlight(fill: {fill}, stroke: {stroke}, radius: {}, extent: {}, \
             top-edge: {}, bottom-edge: {}, {content})",
            points(look.radius.points()),
            points(offset),
            points(reach.ascent.mul_add(size, offset)),
            points(-reach.descent.mul_add(size, offset)),
        );
        if offset <= 0.0 {
            return highlighted;
        }
        let space = format!("h({})", points(offset));
        let held = |holds| if holds { HELD } else { "" };
        format!(
            "({space}{} + {highlighted} + {space}{})",
            held(joins.before),
            held(joins.after)
        )
    }

    /// `content` raised above the line or lowered below it, as small as such
    /// text is, and the style it is in.
    pub(crate) fn script(style: &TextStyle) -> TextStyle {
        use adocpdf_core::style::Factor;
        TextStyle {
            size: Factor::new(SCRIPT_SIZE).map_or(style.size, |factor| style.size.times(factor)),
            ..style.clone()
        }
    }

    /// The instruction that raises or lowers text set in `style`.
    pub(crate) fn shifted(&self, content: &str, style: &TextStyle, raised: bool) -> String {
        let reach = self.reach(style);
        let size = style.size.points();
        let (function, baseline) = if raised {
            ("super", -RAISE * reach.ascent * size)
        } else {
            ("sub", reach.descent * size)
        };
        format!(
            "{function}(typographic: false, baseline: {}, size: {}, {content})",
            points(baseline),
            points(size)
        )
    }
}

/// What keeps a word whole across a space in it: a word joiner, in a run of
/// its own. The engine joins text of one style into one run and shapes it
/// whole, and the joiner would then reach the text a reader copies; a run of
/// nothing but such characters it does not shape at all, while line breaking,
/// which reads the paragraph's text, still sees it. The style is one the page
/// has already, so nothing else about it changes.
const HELD: &str = " + text(fallback: false, \"\\u{2060}\")";

/// Whether the text beside a box goes on from it without a space.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Joins {
    pub(crate) before: bool,
    pub(crate) after: bool,
}

/// Half of what the line height of `style` adds to a line. It can take away.
pub(crate) fn half_leading(style: &TextStyle) -> f64 {
    style.leading() / 2.0
}

/// Arguments as they stand in a call.
pub(crate) fn listed(arguments: &Arguments) -> String {
    let each: Vec<_> = arguments
        .iter()
        .map(|(name, value)| format!("{name}: {value}"))
        .collect();
    each.join(", ")
}

/// A line the engine strokes, with its thickness, colour and pattern.
///
/// Of a double line this is the colour and the thickness of each: what draws it
/// knows where the two are.
pub(crate) fn stroke(rule: &RuleStyle) -> String {
    let width = rule.width.points();
    let pattern = match rule.style {
        LineStyle::Solid | LineStyle::Double => string_literal("solid"),
        LineStyle::Dashed => format!("({dash}, {dash})", dash = points(width * 4.0)),
        LineStyle::Dotted => format!("({dot}, {dot})", dot = points(width)),
    };
    format!(
        "(paint: {}, thickness: {}, dash: {pattern})",
        color(rule.color),
        points(width),
    )
}

/// The lines a rule across the page is drawn with: how far below its middle
/// each is, and its stroke. A double one is two, each a third as thick.
pub(crate) fn strokes_across(rule: &RuleStyle) -> Vec<(f64, String)> {
    let third = rule.width.points() / 3.0;
    match Distance::from_points(third) {
        Ok(width) if rule.style == LineStyle::Double => {
            let line = stroke(&RuleStyle { width, ..*rule });
            vec![(-third, line.clone()), (third, line)]
        }
        _ => vec![(0.0, stroke(rule))],
    }
}

/// A colour as an engine value.
pub(crate) fn color(color: Color) -> String {
    match color {
        Color::Rgb { red, green, blue } => format!("rgb(\"#{red:02x}{green:02x}{blue:02x}\")"),
        Color::Cmyk(shares) => {
            let shares = shares.map(|share| format!("{}%", share.percent()));
            format!("cmyk({})", shares.join(", "))
        }
    }
}

/// Formats a length as an engine measurement.
///
/// To a millionth of a point, so that arithmetic leaves no trail of digits
/// behind. Rust's shortest-round-trip formatting for `f64` is deterministic, so
/// the same length always produces the same characters — which byte-identical
/// output depends on.
pub(crate) fn points(value: f64) -> String {
    const PLACES: f64 = 1_000_000.0;
    let rounded = (value * PLACES).round() / PLACES;
    // Adding zero turns a negative zero into zero.
    format!(
        "{}pt",
        if rounded.is_finite() { rounded } else { value } + 0.0
    )
}
