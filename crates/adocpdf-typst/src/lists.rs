//! Writing lists as engine markup.

use std::fmt::Write as _;

use adocpdf_core::document::{BreakKind, InlineText, ListKind};
use adocpdf_core::presentation::{ListForm, ListPresentation};
use adocpdf_domain::document_plan::{GroupKind, PlanItem};

use crate::emitter::{Emitter, Owed};
use crate::inline::Formatting;
use crate::markup::string_literal;
use crate::style::{half_leading, points};

/// The markers a checklist item carries, showing its state.
const CHECKED: char = '\u{2611}';
const UNCHECKED: char = '\u{2610}';

impl Emitter<'_> {
    fn written(&self, text: &InlineText) -> String {
        self.inline(text, self.style(), Formatting::Replaces)
    }

    fn item_spacing(&self) -> f64 {
        self.theme.look().list.item_spacing.points()
    }

    fn owe_below_list(&mut self) {
        self.owed = Owed {
            leading: half_leading(self.style()),
            margin: self.theme.look().prose.margin_bottom.points(),
        };
    }

    /// Emits a list through the engine's own list element.
    ///
    /// The marker is not written as text. Each item's content is passed as an
    /// argument to `list.item`, `enum.item` or `terms.item`, and the engine
    /// places the marker, sets the hanging indent for a wrapped item, and
    /// indents a nested level.
    ///
    /// Writing the marker ourselves is what the emitter used to do, and it went
    /// wrong twice over. A bullet followed by the item's paragraph put the
    /// marker on a line of its own, because a paragraph is block level and
    /// begins a new line. An ordered item avoided that only because `1. ` was
    /// read back by the engine as its own enumeration syntax — emitter output
    /// being reinterpreted as markup, which is exactly what this file's
    /// string-literal discipline exists to prevent everywhere else.
    pub(crate) fn list(
        &mut self,
        list: ListKind,
        presentation: ListPresentation,
        items: &[PlanItem],
    ) {
        match presentation.form() {
            ListForm::Horizontal => return self.horizontal_list(items),
            ListForm::Checklist => return self.checklist(items),
            ListForm::QuestionsAndAnswers => return self.questions_and_answers(items),
            ListForm::Stacked => {}
        }

        let element = match list {
            ListKind::Unordered => "list",
            ListKind::Ordered => "enum",
            ListKind::Description => "terms",
        };

        // The marker is content, and it comes from a closed set of three
        // shapes, so it is a literal in a structural position rather than
        // anything derived from the document. An ordered list needs no `start`
        // here: every item already carries the number the planner counted for
        // it, from whatever start the source declared.
        let marker = match (list, presentation.marker()) {
            (ListKind::Unordered, Some(shape)) => {
                format!("marker: {}, ", string_literal(&shape.glyph().to_string()))
            }
            _ => String::new(),
        };

        self.space(0.0);
        let between = half_leading(self.style()) + self.item_spacing();
        let _ = writeln!(self.out, "#{element}({marker}spacing: {},", points(between));
        for item in items {
            self.list_item(list, item);
        }
        let _ = writeln!(self.out, ")");
        self.owe_below_list();
    }

    /// Emits a description list with its terms in a column of their own.
    ///
    /// A grid rather than the engine's `terms` element, because what
    /// `[horizontal]` asks for is exactly a grid: the terms align with one
    /// another, which run-in terms by definition do not, and a description
    /// wrapping onto a second line stays in its own column instead of running
    /// back under the term.
    fn horizontal_list(&mut self, items: &[PlanItem]) {
        self.space(0.0);
        // Indented by a pad around the grid rather than by an inset on it: an
        // inset applies to every cell, so it would indent the description
        // column away from its term as well as the term from the margin.
        let _ = writeln!(
            self.out,
            "#pad(left: {}, grid(columns: (auto, 1fr), column-gutter: {}, row-gutter: {},",
            points(self.size() * 0.5),
            points(self.size()),
            points(self.size() * 0.55),
        );

        for item in items {
            let Some((term, children, _)) = Self::item_parts(item) else {
                self.item(item, None);
                continue;
            };

            let _ = writeln!(
                self.out,
                "strong({}),",
                term.map_or_else(|| string_literal(""), |text| self.written(text))
            );
            self.item_body(children);
            let _ = writeln!(self.out, ",");
        }

        let _ = writeln!(self.out, "))");
        self.owe_below_list();
    }

    /// Emits a description list as numbered questions, each answered beneath.
    fn questions_and_answers(&mut self, items: &[PlanItem]) {
        self.space(0.0);
        let between = half_leading(self.style()) + self.item_spacing();
        let _ = writeln!(self.out, "#enum(spacing: {},", points(between));

        for item in items {
            let Some((term, children, _)) = Self::item_parts(item) else {
                self.item(item, None);
                continue;
            };
            let PlanItem::Group {
                kind: GroupKind::ListItem { position, .. },
                ..
            } = item
            else {
                continue;
            };

            let _ = writeln!(
                self.out,
                "enum.item({position}, [#(emph({}))",
                term.map_or_else(|| string_literal(""), |text| self.written(text))
            );
            let _ = writeln!(self.out, "#parbreak()");
            self.opens = true;
            self.owed = Owed {
                leading: half_leading(self.style()),
                margin: 0.0,
            };
            self.children(children);
            let _ = writeln!(self.out, "]),");
        }

        let _ = writeln!(self.out, ")");
        self.owe_below_list();
    }

    /// Emits a list whose markers show which items are done.
    ///
    /// A grid, for the reason a horizontal list is one: the state belongs to
    /// the item, and the engine's list element takes one marker for the whole
    /// list. Writing the state into the item's text instead would put it in
    /// the text column, where a wrapped line would align under the box rather
    /// than under the words.
    fn checklist(&mut self, items: &[PlanItem]) {
        self.space(0.0);
        let _ = writeln!(
            self.out,
            "#pad(left: {}, grid(columns: (auto, 1fr), column-gutter: {}, row-gutter: {},",
            points(self.size()),
            points(self.size() * 0.35),
            points(self.size()),
        );

        for item in items {
            let Some((_, children, checkbox)) = Self::item_parts(item) else {
                self.item(item, None);
                continue;
            };

            // An item in a checklist that carries no box of its own keeps the
            // list's marker, so that a list mixing the two still reads as one
            // list rather than as items that lost something.
            let marker = match checkbox {
                Some(true) => CHECKED,
                Some(false) => UNCHECKED,
                None => '\u{2022}',
            };
            let _ = writeln!(self.out, "{},", string_literal(&marker.to_string()));
            self.item_body(children);
            let _ = writeln!(self.out, ",");
        }

        let _ = writeln!(self.out, "))");
        self.owe_below_list();
    }

    /// The term, content and state of a planned list item.
    fn item_parts(item: &PlanItem) -> Option<(Option<&InlineText>, &[PlanItem], Option<bool>)> {
        match item {
            PlanItem::Group {
                kind: GroupKind::ListItem { term, checkbox, .. },
                children,
            } => Some((term.as_ref(), children, *checkbox)),
            _ => None,
        }
    }

    /// Emits one item of a list of `list`'s kind.
    fn list_item(&mut self, list: ListKind, item: &PlanItem) {
        let PlanItem::Group {
            kind: GroupKind::ListItem { term, position, .. },
            children,
        } = item
        else {
            // A list's children are its items; anything else is a planning
            // error rather than a document the author wrote, so emit it plainly
            // instead of inventing an item for it.
            self.item(item, None);
            return;
        };

        match list {
            ListKind::Unordered => {
                let _ = write!(self.out, "list.item(");
            }
            ListKind::Ordered => {
                let _ = write!(self.out, "enum.item({position}, ");
            }
            ListKind::Description => {
                let _ = write!(
                    self.out,
                    "terms.item({}, ",
                    term.as_ref()
                        .map_or_else(|| string_literal(""), |text| self.written(text)),
                );
            }
        }

        self.item_body(children);
        let _ = writeln!(self.out, "),");
    }

    /// Emits a list item's content as one content value.
    ///
    /// An item holding a single paragraph emits that paragraph's inline content
    /// directly, with no block around it, so the marker and the first line of
    /// the text share a line. Anything more — a nested list, a continuation —
    /// goes inside a content block, where block-level children are allowed and
    /// the first of them still starts beside the marker.
    fn item_body(&mut self, children: &[PlanItem]) {
        if let [PlanItem::Paragraph { text, presentation }] = children
            && presentation.is_body()
        {
            let _ = write!(self.out, "{}", self.written(text));
            return;
        }

        let _ = writeln!(self.out, "[");
        self.owed = Owed::default();
        if matches!(children, [PlanItem::Break(BreakKind::Page), ..]) {
            self.opening_break();
        }
        for (index, child) in children.iter().enumerate() {
            // The item's own first paragraph belongs beside the marker; a later
            // one is a continuation and is a paragraph in its own right.
            match (index, child) {
                (0, PlanItem::Paragraph { text, presentation }) if presentation.is_body() => {
                    // Parenthesised, and prefixed: this is markup mode, where a
                    // bare expression is literal text — the quotes of a string
                    // literal included, which the engine then curls into smart
                    // quotes. The parentheses keep a concatenation together,
                    // since `#a + b` in markup is `#a` followed by the text
                    // ` + b`.
                    let _ = writeln!(self.out, "#({})", self.written(text));
                    let spacing = match children.get(1) {
                        Some(PlanItem::Group {
                            kind: GroupKind::List { .. },
                            ..
                        }) => self.item_spacing(),
                        _ => self.theme.look().prose.margin_bottom.points(),
                    };
                    self.owed = Owed {
                        leading: half_leading(self.style()),
                        margin: spacing,
                    };
                }
                (0, PlanItem::Break(BreakKind::Page)) => {}
                _ => self.item(child, children.get(index + 1)),
            }
        }
        if matches!(children, [.., PlanItem::Break(BreakKind::Page)]) {
            // The engine drops a break that nothing follows in its container,
            // and this one is for the next item.
            let _ = writeln!(self.out, "#v(0pt)");
        }
        let _ = write!(self.out, "]");
    }
}
