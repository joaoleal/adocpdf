//! The dashes over the edges of a box where a page divides it.
//!
//! Which boxes a page divides is known only once everything is laid out. A
//! piece of script in every box could ask, but each one costs the engine work
//! on every pass, and a document of thousands of boxes pays for it many times
//! over. So the markup only marks things: each box that has something to draw
//! is labelled, its end is marked where its right edge is, and each page
//! marks where its text begins and ends. The dashes are drawn here, onto the
//! laid-out pages, in the places and the order the script drew them.

use std::collections::BTreeMap;

use typst::foundations::{Label, Selector, Value};
use typst::introspection::{Introspector as _, MetadataElem, PagedPosition};
use typst::layout::{Abs, Frame, FrameItem, Point};
use typst::syntax::Span;
use typst::utils::PicoStr;
use typst::visualize::{Cmyk, Color as Paint, DashPattern, FixedStroke, Geometry, ProcessColor};
use typst_layout::PagedDocument;

use adocpdf_core::style::Color;

use crate::boxes::Cut;

/// What each box that may be divided is labelled with, before its number.
pub(crate) const BOX_LABEL: &str = "box-";

/// What marks the end of a box, holding its number.
pub(crate) const END: &str = "box-end";

/// What marks, on each page, where its text begins and ends.
pub(crate) const EDGES: &str = "page-edges";

/// Where a box begins and ends.
struct Ends {
    from: PagedPosition,
    to: PagedPosition,
}

/// What to draw on each page, by its index: the dashes over the edges of the
/// boxes it divides.
pub(crate) fn dashes(
    document: &PagedDocument,
    cuts: &[Cut],
) -> BTreeMap<usize, Vec<(Point, FrameItem)>> {
    let mut drawn: BTreeMap<usize, Vec<(Point, FrameItem)>> = BTreeMap::new();
    let edges = page_edges(document);
    for (ends, cut) in divided(document, cuts) {
        let (from, to) = (ends.from.page.get(), ends.to.page.get());
        let left = ends.from.point.x + Abs::pt(cut.inset);
        let right = ends.to.point.x - Abs::pt(cut.inset);
        let shift = Abs::pt(cut.shift);
        for at in from..=to {
            let Some(&(first, last)) = edges.get(&at) else {
                continue;
            };
            let mut dash = |down: Abs| {
                drawn
                    .entry(at - 1)
                    .or_default()
                    .push((Point::new(left, down), line(right - left, cut)));
            };
            if at > from {
                dash(first + shift);
            }
            if at < to {
                dash(last - shift);
            }
        }
    }
    drawn
}

/// Adds `items` to the top of `frame`, over everything on it.
pub(crate) fn draw(frame: &mut Frame, items: Vec<(Point, FrameItem)>) {
    for (place, item) in items {
        frame.push(place, item);
    }
}

/// The boxes that begin on one page and end on another, in the order their
/// ends are in the document.
fn divided<'a>(document: &PagedDocument, cuts: &'a [Cut]) -> Vec<(Ends, &'a Cut)> {
    let introspector = document.introspector();
    let Some(end) = label(END) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for marker in introspector.query(&Selector::Label(end)) {
        let Some(number) = number_of(&marker) else {
            continue;
        };
        let Some(cut) = number.checked_sub(1).and_then(|index| cuts.get(index)) else {
            continue;
        };
        let start = label(&format!("{BOX_LABEL}{number}"))
            .and_then(|start| introspector.query_label(start).ok())
            .and_then(typst::foundations::Content::location);
        let position = |location| introspector.position(location);
        let (Some(from), Some(to)) = (
            start.and_then(position),
            marker.location().and_then(position),
        ) else {
            continue;
        };
        if from.page != to.page {
            found.push((Ends { from, to }, cut));
        }
    }
    found
}

/// Where the text of each page begins and ends, by the page's number.
fn page_edges(document: &PagedDocument) -> BTreeMap<usize, (Abs, Abs)> {
    let introspector = document.introspector();
    let Some(edges) = label(EDGES) else {
        return BTreeMap::new();
    };
    introspector
        .query(&Selector::Label(edges))
        .iter()
        .filter_map(|marker| {
            let page = introspector.page(marker.location()?)?.get();
            let Value::Array(both) = &marker.to_packed::<MetadataElem>()?.value else {
                return None;
            };
            let [Value::Length(first), Value::Length(last)] = both.as_slice() else {
                return None;
            };
            Some((page, (first.abs, last.abs)))
        })
        .collect()
}

/// The number a box's end holds.
fn number_of(marker: &typst::foundations::Content) -> Option<usize> {
    match marker.to_packed::<MetadataElem>()?.value {
        Value::Int(number) => usize::try_from(number).ok(),
        _ => None,
    }
}

fn label(name: &str) -> Option<Label> {
    Label::new(PicoStr::intern(name))
}

/// A line `length` long from where it is placed, as the engine strokes
/// `line(length: …, stroke: (paint: …, thickness: …, dash: (d, d)))`.
fn line(length: Abs, cut: &Cut) -> FrameItem {
    let thickness = Abs::pt(cut.width);
    let dash = Abs::pt(cut.width * 4.0);
    let stroke = FixedStroke {
        paint: paint(cut.color).into(),
        thickness,
        dash: Some(DashPattern {
            array: vec![dash, dash],
            phase: Abs::zero(),
        }),
        ..FixedStroke::default()
    };
    let shape = Geometry::Line(Point::new(length, Abs::zero())).stroked(stroke);
    FrameItem::Shape(shape, Span::detached())
}

/// A colour as the engine reads it from what `crate::style::color` writes.
fn paint(color: Color) -> Paint {
    match color {
        Color::Rgb { red, green, blue } => Paint::from_u8(red, green, blue, u8::MAX),
        Color::Cmyk(shares) => {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "the engine keeps a colour's components as f32, from the f64 of a ratio"
            )]
            let [c, m, y, k] = shares.map(|share| (share.percent() / 100.0) as f32);
            Paint::Process(ProcessColor::Cmyk(Cmyk { c, m, y, k }))
        }
    }
}
