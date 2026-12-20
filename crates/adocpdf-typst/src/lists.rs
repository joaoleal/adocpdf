//! Writing lists as engine markup.
//!
//! The space below an item is written at its end, since it depends on what the
//! item holds. That below the last item is for what follows the list.

use std::fmt::Write as _;

use adocpdf_core::block_look::Markers;
use adocpdf_core::document::{BreakKind, InlineText, ListKind};
use adocpdf_core::presentation::{Alignment, ListForm, ListMarker, ListPresentation};
use adocpdf_core::style::{Distance, FontStyle, TextChange, TextStyle};
use adocpdf_domain::document_plan::{GroupKind, PlanItem};

use crate::emitter::{Emitter, Owed, TextBlock};
use crate::inline::Formatting;
use crate::markup::string_literal;
use crate::style::{half_leading, listed, points};

/// The markers a checklist item carries, showing its state.
const CHECKED: char = '\u{2611}';
const UNCHECKED: char = '\u{2610}';

/// The letter whose width is between a marker and the text it marks, and how
/// much closer than usual the characters of a marker are, in points. No key of
/// a theme changes either, in Asciidoctor PDF.
const GAP: char = 'x';
const TIGHTER: f64 = 0.5;

/// The space on either side of the text in each column of a horizontal list,
/// in points. No key of a theme changes it, in Asciidoctor PDF either.
const COLUMN_PADDING: f64 = 10.0;

/// How many elements of the engine a list takes: one with markers, one with
/// terms, and one with terms in a column.
const MARKED: usize = 2;
const DESCRIBED: usize = 5;
const IN_COLUMNS: usize = 6;

/// An item of a list.
struct Item<'a> {
    term: Option<&'a InlineText>,
    checkbox: Option<bool>,
    position: usize,
    children: &'a [PlanItem],
    /// Whether something comes after it, for which space is left.
    followed: bool,
}

/// What a description list says about some terms.
struct Description<'a> {
    terms: Vec<&'a InlineText>,
    /// The item with the last of the terms, if it has anything to say.
    item: Option<Item<'a>>,
}

/// The items of a list, where `followed` says whether something comes after an
/// item that the list is directly in.
fn items_of(items: &[PlanItem], followed: Option<bool>) -> Vec<Item<'_>> {
    let last = items.len().saturating_sub(1);
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| match item {
            PlanItem::Group {
                kind:
                    GroupKind::ListItem {
                        term,
                        position,
                        checkbox,
                    },
                children,
            } => Some(Item {
                term: term.as_ref(),
                checkbox: *checkbox,
                position: *position,
                children,
                followed: index < last || followed == Some(true),
            }),
            // A list's children are its items; anything else is a planning
            // error rather than a document the author wrote.
            _ => None,
        })
        .collect()
}

/// The items of a description list, each with the terms before it that have no
/// description of their own.
fn descriptions(items: Vec<Item<'_>>) -> Vec<Description<'_>> {
    let mut descriptions = Vec::new();
    let mut terms = Vec::new();
    for item in items {
        terms.extend(item.term);
        if !item.children.is_empty() {
            descriptions.push(Description {
                terms: std::mem::take(&mut terms),
                item: Some(item),
            });
        }
    }
    if !terms.is_empty() {
        descriptions.push(Description { terms, item: None });
    }
    descriptions
}

/// Whether all an item holds besides its text is a list with markers.
fn only_a_list(blocks: &[PlanItem]) -> bool {
    let marked = |item: &PlanItem| {
        matches!(
            item,
            PlanItem::Group {
                kind: GroupKind::List {
                    kind: ListKind::Unordered | ListKind::Ordered,
                    ..
                },
                ..
            }
        )
    };
    match blocks {
        [list] | [PlanItem::BlockTitle(_), list] => marked(list),
        _ => false,
    }
}

impl Emitter<'_> {
    /// Emits a list.
    ///
    /// `followed` is there where the list is directly in an item of another,
    /// and says whether something comes after that item. Such a list leaves no
    /// space below it but that of its last item.
    pub(crate) fn list(
        &mut self,
        list: ListKind,
        presentation: ListPresentation,
        items: &[PlanItem],
        followed: Option<bool>,
    ) {
        self.space(0.0);
        let items = items_of(items, followed);
        match (presentation.form(), list) {
            (ListForm::Horizontal, _) => self.columns(descriptions(items)),
            (ListForm::QuestionsAndAnswers, _) => self.questions_and_answers(descriptions(items)),
            (ListForm::Checklist, _) => self.checklist(&items),
            (ListForm::Stacked, ListKind::Description) => self.terms(descriptions(items)),
            (ListForm::Stacked, ListKind::Ordered) => self.numbered(&items),
            (ListForm::Stacked, ListKind::Unordered) => {
                self.bulleted(presentation.marker().unwrap_or(ListMarker::Disc), &items);
            }
        }
        if followed.is_none() {
            self.owed.margin = self.paragraph_spacing();
        }
    }

    /// Opens one of the engine's two elements for a list with markers.
    ///
    /// The marker is not written as text. Each item's content is passed as an
    /// argument to `list.item` or `enum.item`, and the engine places the marker
    /// and indents a wrapped line. Writing the marker ourselves is what the
    /// emitter used to do, and it went wrong twice over. A bullet followed by
    /// the item's paragraph put the marker on a line of its own, because a
    /// paragraph is block level and begins a new line. An ordered item avoided
    /// that only because `1. ` was read back by the engine as its own
    /// enumeration syntax — emitter output being reinterpreted as markup, which
    /// is exactly what this crate's string-literal discipline exists to
    /// prevent everywhere else.
    ///
    /// Returns how much narrower than a line of the body the place around the
    /// list is, which [`Self::end_marked`] goes back to.
    fn begin_marked(&mut self, element: &str, marker: &str) -> f64 {
        let gap = self.styles.width(GAP, self.style());
        let indent = self.theme.look().list.indent.points() - gap;
        let _ = writeln!(
            self.out,
            "#{element}({marker}, indent: {}, body-indent: {}, spacing: 0pt,",
            points(indent),
            points(gap),
        );
        self.nested += MARKED;
        let around = self.inset;
        // An item's text begins the indent in from the list's edge, whatever
        // the marker.
        self.inset += self.theme.look().list.indent.points();
        around
    }

    fn end_marked(&mut self, around: f64) {
        self.inset = around;
        self.nested -= MARKED;
        let _ = writeln!(self.out, ")");
    }

    /// The instruction that sets `marker`, an expression, so that it ends where
    /// the gap before the text begins and takes no room of its own: an item
    /// is as far in as the theme says, however wide its marker.
    fn marker(&self, marker: &str, change: &TextChange) -> String {
        let style = self.style().changed(change);
        format!(
            "box(width: 0pt, place(right + top, dx: {}, text({}, tracking: {}, {marker})))",
            points(TIGHTER),
            listed(&self.styles.arguments(&style, false)),
            points(-TIGHTER),
        )
    }

    fn bulleted(&mut self, bullet: ListMarker, items: &[Item<'_>]) {
        let change = self.theme.look().list.markers.bullet(bullet).clone();
        let marker = self.marker(&string_literal(&bullet.glyph().to_string()), &change);
        let around = self.begin_marked("list", &format!("marker-align: top, marker: {marker}"));
        for item in items {
            let _ = write!(self.out, "list.item(");
            self.item_body(item, self.item_spacing());
            let _ = writeln!(self.out, "),");
        }
        self.end_marked(around);
    }

    /// Every item carries the number the planner counted for it, from whatever
    /// start the source declared.
    fn numbered(&mut self, items: &[Item<'_>]) {
        let change = self.theme.look().list.numeral.clone();
        let around = self.begin_numbered(&change);
        for item in items {
            let _ = write!(self.out, "enum.item({}, ", item.position);
            self.item_body(item, self.item_spacing());
            let _ = writeln!(self.out, "),");
        }
        self.end_marked(around);
    }

    fn begin_numbered(&mut self, change: &TextChange) -> f64 {
        let marker = self.marker("str(n) + \".\"", change);
        self.begin_marked(
            "enum",
            &format!("number-align: top, numbering: n => {marker}"),
        )
    }

    /// Emits a list whose markers show which items are done.
    ///
    /// The engine's numbered list, because its other one takes one marker for
    /// the whole list: the number of an item picks the marker.
    fn checklist(&mut self, items: &[Item<'_>]) {
        let Markers {
            disc,
            checked,
            unchecked,
            ..
        } = self.theme.look().list.markers.clone();
        let markers: Vec<_> = items
            .iter()
            .map(|item| {
                // An item in a checklist that carries no box of its own keeps
                // the list's marker, so that a list mixing the two still reads
                // as one list rather than as items that lost something.
                let (marker, change) = match item.checkbox {
                    Some(true) => (CHECKED, &checked),
                    Some(false) => (UNCHECKED, &unchecked),
                    None => (ListMarker::Disc.glyph(), &disc),
                };
                self.marker(&string_literal(&marker.to_string()), change)
            })
            .collect();
        let around = self.begin_marked(
            "enum",
            &format!(
                "number-align: top, numbering: n => ({},).at(n - 1)",
                markers.join(", ")
            ),
        );
        for (index, item) in items.iter().enumerate() {
            let _ = write!(self.out, "enum.item({}, ", index + 1);
            self.item_body(item, self.item_spacing());
            let _ = writeln!(self.out, "),");
        }
        self.end_marked(around);
    }

    /// The terms of a description, one below another, as an expression that
    /// stays on the page of what comes after it.
    fn heads(&self, terms: &[&InlineText], change: &TextChange, formatting: Formatting) -> String {
        let style = self.style().changed(change);
        let below = half_leading(&style) + self.theme.look().description.term_spacing.points();
        let heads: Vec<_> = terms
            .iter()
            .map(|term| {
                let text = self.text_expression(&TextBlock {
                    content: &self.inline(term, &style, formatting),
                    style: &style,
                    alignment: Alignment::Left,
                    indent: Distance::ZERO,
                });
                format!("block(sticky: true, {text})")
            })
            .collect();
        heads.join(&format!(" + v({}) + ", points(below)))
    }

    /// The space below the last of some terms, before their description.
    fn below_heads(&self, change: &TextChange) -> f64 {
        half_leading(&self.style().changed(change))
            + self.theme.look().description.term_spacing.points()
    }

    /// Emits a description list with each term above its description.
    fn terms(&mut self, descriptions: Vec<Description<'_>>) {
        let look = self.theme.look().description.clone();
        let _ = writeln!(
            self.out,
            "#terms(separator: [], indent: 0pt, hanging-indent: 0pt, spacing: 0pt,"
        );
        self.nested += DESCRIBED;
        for Description { terms, item } in descriptions {
            let heads = self.heads(&terms, &look.term, Formatting::Adds);
            let _ = write!(self.out, "terms.item({heads}, ");
            if let Some(item) = item {
                let _ = write!(
                    self.out,
                    "v({}) + pad(left: {}, ",
                    points(self.below_heads(&look.term)),
                    points(look.indent.points()),
                );
                let spacing = self.paragraph_spacing();
                self.narrowed(look.indent.points(), |this| this.item_body(&item, spacing));
                self.out.push(')');
            } else {
                self.out.push_str("[]");
                self.owed = Owed {
                    leading: half_leading(&self.style().changed(&look.term)),
                    margin: 0.0,
                };
            }
            let _ = writeln!(self.out, "),");
        }
        self.nested -= DESCRIBED;
        let _ = writeln!(self.out, ")");
    }

    /// Emits a description list with its terms in a column of their own, as
    /// wide as the widest but not more than half of the list.
    ///
    /// A grid rather than the engine's `terms` element, because what
    /// `[horizontal]` asks for is exactly a grid: the terms align with one
    /// another, and a description wrapping onto a second line stays in its own
    /// column instead of running back under the term.
    fn columns(&mut self, descriptions: Vec<Description<'_>>) {
        let term = self.theme.look().description.term.clone();
        let heads: Vec<_> = descriptions
            .iter()
            .map(|description| self.heads(&description.terms, &term, Formatting::Adds))
            .collect();
        // The description's column is what the term's leaves, less its
        // padding on both sides; the engine measures the terms as below.
        let term_style = self.style().changed(&term);
        let widest_term = descriptions
            .iter()
            .flat_map(|description| description.terms.iter())
            .map(|text| self.width_of(text, &term_style))
            .fold(0.0, f64::max);
        let column = COLUMN_PADDING
            .mul_add(2.0, widest_term)
            .min(COLUMN_PADDING.mul_add(-2.0, self.widest() / 2.0));
        let beside = COLUMN_PADDING.mul_add(2.0, column);
        let both = points(COLUMN_PADDING * 2.0);
        let _ = writeln!(
            self.out,
            "#layout(space => {{\n  let terms = (\n    {},\n  )\n  \
             let widest = calc.max(..terms.map(term => measure(term).width))\n  \
             grid(columns: (calc.min(widest + {both}, space.width / 2 - {both}), 1fr),",
            heads.join(",\n    ")
        );
        self.nested += IN_COLUMNS;
        let padding = points(COLUMN_PADDING);
        for (index, Description { item, .. }) in descriptions.into_iter().enumerate() {
            let _ = write!(
                self.out,
                "pad(left: {padding}, terms.at({index})), pad(left: {padding}, right: {padding}, "
            );
            if let Some(item) = item {
                let spacing = self.paragraph_spacing();
                self.narrowed(beside, |this| this.item_body(&item, spacing));
            } else {
                self.out.push_str("[]");
                self.owed = Owed::default();
            }
            let _ = writeln!(self.out, "),");
        }
        self.nested -= IN_COLUMNS;
        let _ = writeln!(self.out, ")\n}})");
    }

    /// Emits a description list as numbered questions, each answered beneath.
    fn questions_and_answers(&mut self, descriptions: Vec<Description<'_>>) {
        let question = TextChange {
            style: Some(self.style().style.and(FontStyle::Italic)),
            ..TextChange::default()
        };
        let numeral = TextChange {
            color: self.theme.look().list.markers.disc.color,
            ..TextChange::default()
        };
        let around = self.begin_numbered(&numeral);
        for (index, Description { terms, item }) in descriptions.into_iter().enumerate() {
            let heads = self.heads(&terms, &question, Formatting::Adds);
            let _ = write!(self.out, "enum.item({}, {heads}", index + 1);
            if let Some(item) = item {
                let _ = write!(self.out, " + v({}) + ", points(self.below_heads(&question)));
                self.item_body(&item, self.item_spacing());
            }
            let _ = writeln!(self.out, "),");
        }
        self.end_marked(around);
    }

    /// Emits what an item holds as one content value.
    ///
    /// The first of it begins beside the marker, whatever it is. `simple` is the
    /// space below the text of an item that holds nothing else, or nothing but
    /// a list.
    fn item_body(&mut self, item: &Item<'_>, simple: f64) {
        let _ = writeln!(self.out, "[");
        self.owed = Owed::default();
        self.opens = true;
        let mut blocks = item.children;
        match blocks {
            [] => self.empty_line(),
            // The item's own text, and not a paragraph attached to it.
            [PlanItem::Paragraph { text, presentation }, rest @ ..] if presentation.is_body() => {
                self.item_text(text);
                self.owed.margin = match rest {
                    [] if !item.followed => 0.0,
                    rest if rest.is_empty() || only_a_list(rest) => simple,
                    _ => self.paragraph_spacing(),
                };
                blocks = rest;
            }
            [PlanItem::Break(BreakKind::Page), rest @ ..] => {
                self.opening_break();
                blocks = rest;
            }
            _ => {}
        }
        for (index, block) in blocks.iter().enumerate() {
            self.followed = Some(item.followed);
            self.item(block, blocks.get(index + 1));
        }
        self.followed = None;
        self.opens = false;

        if matches!(item.children, [.., PlanItem::Break(BreakKind::Page)]) {
            // The engine drops a break that nothing follows in its container,
            // and this one is for the next item.
            let _ = writeln!(self.out, "#v(0pt)");
        } else if item.followed {
            let below = self.owed.leading + self.owed.margin;
            if below != 0.0 {
                let _ = writeln!(self.out, "#v({})", points(below));
            }
            self.owed = Owed::default();
        } else {
            self.owed.margin = 0.0;
        }
        let _ = write!(self.out, "]");
    }

    /// Emits the text of an item, which comes before anything attached to it.
    fn item_text(&mut self, text: &InlineText) {
        let style: TextStyle = self.style().clone();
        let alignment = self
            .theme
            .look()
            .list
            .alignment
            .unwrap_or_else(|| self.alignment());
        self.space(0.0);
        let content = self.inline(text, &style, Formatting::Replaces);
        self.text_block(&TextBlock {
            content: &content,
            style: &style,
            alignment,
            indent: Distance::ZERO,
        });
    }

    /// Emits the line of an item without text, which is as tall as any other.
    fn empty_line(&mut self) {
        let style = self.style();
        let reach = self.styles.reach(style);
        let height =
            (reach.above() + reach.descent).mul_add(style.size.points(), half_leading(style));
        let _ = writeln!(self.out, "#block(height: {})", points(height));
        self.owed.leading = half_leading(self.style());
    }

    fn paragraph_spacing(&self) -> f64 {
        self.theme.look().prose.margin_bottom.points()
    }

    fn item_spacing(&self) -> f64 {
        self.theme.look().list.item_spacing.points()
    }
}
