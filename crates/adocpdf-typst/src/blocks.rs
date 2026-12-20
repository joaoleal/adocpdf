//! Writing the blocks that are more than text: those in a box, code, and the
//! line between two passages.

use std::fmt::Write as _;

use adocpdf_core::block_look::{AdmonitionLook, BlockLook};
use adocpdf_core::document::{AdmonitionKind, InlineText, QuotationKind, Verbatim};
use adocpdf_core::length::Length;
use adocpdf_core::look::VerticalAlignment;
use adocpdf_core::presentation::Alignment;
use adocpdf_core::style::{Distance, Factor, TextChange, TextStyle};
use adocpdf_domain::document_plan::PlanItem;

use crate::boxes::{BOX, LABELLED};
use crate::emitter::{Emitter, Owed, Surroundings, TextBlock, side};
use crate::inline::Formatting;
use crate::markup::string_literal;
use crate::style::{half_leading, listed, points, strokes_across};

/// The element whose content is kept as it is written.
fn raw(verbatim: &Verbatim) -> String {
    format!(
        "raw(block: true, lang: none, {})",
        string_literal(verbatim.content())
    )
}

/// Code set with the arguments `text`, `half` the leading between its lines on
/// each side of one, and `room` at the end of the last.
///
/// The engine draws an empty last line as no line at all, where the reference
/// draws a line's height: one is left when an index term or an anchor stood
/// alone on it. A zero-width space gives it the text a line's height comes
/// from. Only content ending in an empty line gets one, or empty content that
/// holds a line, so the markup of every other block is unchanged.
fn set_code(verbatim: &Verbatim, text: &str, room: &str, half: f64) -> String {
    let content = verbatim.content();
    let ends_empty = content.ends_with('\n') || (content.is_empty() && !verbatim.is_empty());
    let last = if ends_empty {
        format!("sym.zws + it + {room}")
    } else {
        format!("it + {room}")
    };
    format!(
        "show raw: set text({text})\n  \
         show raw.line: it => if it.number == it.count {{ {last} }} else {{ it }}\n  \
         set par(leading: {}, justify: false)\n  {}",
        points(half),
        raw(verbatim),
    )
}

impl Emitter<'_> {
    /// The text around, as `change` alters it.
    fn altered(&self, change: &TextChange) -> Surroundings {
        Surroundings {
            style: self.style().changed(change),
            alignment: self.alignment(),
            indented: true,
        }
    }

    pub(crate) fn example(&mut self, children: &[PlanItem]) {
        let BlockLook { text, frame } = self.theme.look().example.clone();
        let around = self.altered(&text);
        self.space(0.0);
        self.out.push('#');
        let begun = self.begin_box(&frame);
        self.surrounded(around, |this| this.fill_box(children, begun.bottom));
        self.end_box(begun);
        self.owe_below_block();
    }

    /// Emits a sidebar, with its title inside.
    pub(crate) fn sidebar(&mut self, children: &[PlanItem]) {
        let look = self.theme.look().sidebar.clone();
        let around = self.altered(&look.block.text);
        self.space(0.0);
        self.out.push('#');
        let begun = self.begin_box(&look.block.frame);
        if let Some(title) = self.title_inside.take() {
            let style = self.style().changed(&look.title);
            let alignment = look.title_alignment.unwrap_or_else(|| self.alignment());
            self.line_kept_with_the_next(&title, &style, alignment, Formatting::Adds);
            self.owed.margin = look.title_margin_bottom.points();
        }
        self.surrounded(around, |this| this.fill_box(children, begun.bottom));
        self.end_box(begun);
        self.owe_below_block();
    }

    /// Emits a text that goes to the next page if nothing after it fits on this
    /// one.
    pub(crate) fn line_kept_with_the_next(
        &mut self,
        text: &InlineText,
        style: &TextStyle,
        alignment: Alignment,
        formatting: Formatting,
    ) {
        self.space(0.0);
        let content = self.inline(text, style, formatting);
        let expression = self.text_expression(&TextBlock {
            content: &content,
            style,
            alignment,
            indent: Distance::ZERO,
        });
        let _ = writeln!(self.out, "#block(width: 100%, sticky: true, {expression})");
        self.owed = Owed {
            leading: half_leading(style),
            margin: 0.0,
        };
    }

    /// Emits an admonition: its label, a rule, and its title and text at the
    /// right of both.
    ///
    /// The rule is the left border of the box the text is in, so it is as tall
    /// as the block is on each page. The label is set once, against the height
    /// the block has on its first page.
    pub(crate) fn admonition(
        &mut self,
        kind: AdmonitionKind,
        caption: &InlineText,
        children: &[PlanItem],
    ) {
        let look = self.theme.look().admonition.clone();
        let around = self.altered(&look.block.text);
        let style = self
            .style()
            .changed(&look.label)
            .changed(look.kinds.of(kind));
        let title = self.title_inside.take();
        self.space(0.0);
        self.out.push('#');
        let frame = &look.block.frame;
        let begun = if self.has_room_for(BOX + LABELLED) {
            let column = self.label_column(&look, caption, &style);
            let label = self.label_cell(&look, caption, style);
            let begun = self.begin_labelled_box(frame, &label, look.rule.as_ref());
            self.inset += column;
            begun
        } else {
            let begun = self.begin_box(frame);
            self.text_block(&TextBlock {
                content: &self.label(caption, &style),
                style: &style,
                alignment: self.alignment(),
                indent: Distance::ZERO,
            });
            begun
        };
        if let Some(title) = title {
            self.caption(&title, None);
        }
        self.surrounded(around, |this| this.fill_box(children, begun.bottom));
        self.end_box(begun);
        self.owe_below_block();
    }

    /// The label of an admonition, its caption, as an expression: text, set
    /// in the case the theme asks for.
    fn label(&self, caption: &InlineText, style: &TextStyle) -> String {
        self.inline(caption, style, Formatting::Replaces)
    }

    /// How wide the column of an admonition's label is: its caption or the
    /// theme's least width, the wider, and the padding on either side.
    fn label_column(&self, look: &AdmonitionLook, caption: &InlineText, style: &TextStyle) -> f64 {
        let padding = look.label_padding.unwrap_or(look.block.frame.padding);
        self.width_of(caption, style)
            .max(look.label_min_width.points())
            + padding.left.points()
            + padding.right.points()
    }

    /// The label of an admonition in the column it has.
    fn label_cell(&self, look: &AdmonitionLook, caption: &InlineText, style: TextStyle) -> String {
        // As tall as its letters, so that the middle of it is theirs.
        let style = TextStyle {
            line_height: Factor::ONE,
            ..style
        };
        let padding = look.label_padding.unwrap_or(look.block.frame.padding);
        let text = format!(
            "text({}, {})",
            listed(&self.styles.arguments(&style, false)),
            self.label(caption, &style)
        );
        let horizontal = side(look.label_alignment);
        let least = look.label_min_width.points();
        let text = if least > 0.0 {
            format!(
                "context {{ let label = {text}; \
                 block(width: calc.max(measure(label).width, {}), align({horizontal}, label)) }}",
                points(least)
            )
        } else {
            text
        };
        let vertical = match look.label_place {
            VerticalAlignment::Top => "top",
            VerticalAlignment::Middle => "horizon",
            VerticalAlignment::Bottom => "bottom",
        };
        format!(
            "grid.cell(align: left + {vertical}, inset: (left: {}, right: {}), {text})",
            points(padding.left.points()),
            points(padding.right.points()),
        )
    }

    /// Emits a quotation or a verse, and who it is from below it.
    pub(crate) fn quotation(
        &mut self,
        kind: QuotationKind,
        source: [Option<&InlineText>; 2],
        children: &[PlanItem],
    ) {
        let look = self.theme.look();
        let look = match kind {
            QuotationKind::Quote => look.quote.clone(),
            QuotationKind::Verse => look.verse.clone(),
        };
        let mut around = self.altered(&look.block.text);
        if kind == QuotationKind::Verse {
            around.alignment = Alignment::Left;
            around.indented = false;
        }
        self.space(0.0);
        self.out.push('#');
        let begun = match &look.bar {
            Some(bar) => self.begin_barred_box(&look.block.frame, bar),
            None => self.begin_box(&look.block.frame),
        };
        self.surrounded(around, |this| {
            // The work is named only after the one it is by, as in the
            // reference, which says nothing of a work alone.
            if source[0].is_some() {
                this.children(children);
                this.cite(source, &look.cite);
                this.pad_below(begun.bottom);
            } else {
                this.fill_box(children, begun.bottom);
            }
        });
        self.end_box(begun);
        self.owe_below_block();
    }

    /// Emits the line that says who a quotation is from, and from which work.
    fn cite(&mut self, source: [Option<&InlineText>; 2], change: &TextChange) {
        let style = self.style().changed(change);
        let parts: Vec<String> = source
            .into_iter()
            .flatten()
            .map(|text| self.inline_as_written(text, &style))
            .collect();
        self.owed.margin = self.theme.look().block_margin.points();
        self.space(0.0);
        self.text_block(&TextBlock {
            content: &format!("\"\\u{{2014}} \" + {}", parts.join(r#" + ", " + "#)),
            style: &style,
            alignment: Alignment::Left,
            indent: Distance::ZERO,
        });
    }

    /// Emits content that must reach the page exactly as written.
    ///
    /// `raw` is the engine's own verbatim element: it keeps every space and
    /// line break, and it does not reflow. The text still goes through
    /// [`string_literal`], so the escaping story is unchanged — what differs is
    /// that the engine is told not to interpret the result.
    ///
    /// The face comes from a show rule: `raw` carries a rule of its own that
    /// names a family and a size, and that beats an enclosing `text(font: …)`.
    pub(crate) fn verbatim(&mut self, verbatim: &Verbatim) {
        let look = self.theme.look().code.clone();
        let style = self.style().changed(&look.block.text);
        let half = half_leading(&style);
        self.space(0.0);
        self.out.push('#');
        let begun = self.begin_box(&look.block.frame);
        self.opens = false;

        let below = half + begun.bottom;
        let expression = if verbatim.is_fitted() {
            let least = look.least_size.map_or(0.0, Length::points);
            self.code_made_to_fit(verbatim, &style, below, least)
        } else {
            let text = listed(&self.styles.arguments(&style, false));
            let room = self.styles.room_below(&style, below);
            format!("{{\n  {}\n}}", set_code(verbatim, &text, &room, half))
        };
        let _ = writeln!(self.out, "#{expression}");
        self.end_box(begun);
        self.owe_below_block();
    }

    /// Code in the size of `style`, or in a smaller one if its longest line
    /// needs that to fit, but in none smaller than `least` points.
    ///
    /// The line above the first keeps the gap its typeface asks for in the
    /// usual size, as in the reference.
    fn code_made_to_fit(
        &self,
        verbatim: &Verbatim,
        style: &TextStyle,
        below: f64,
        least: f64,
    ) -> String {
        let half = half_leading(style);
        let reach = self.styles.reach(style);
        let arguments = self.styles.arguments(style, false);
        let usual = listed(&arguments);
        let others: Vec<_> = arguments
            .into_iter()
            .filter(|(name, _)| *name != "size" && !name.ends_with("-edge"))
            .collect();
        let text = format!(
            "{}, size: size, top-edge: {} * size + {}, bottom-edge: -{} * size",
            listed(&others),
            reach.above(),
            points(half),
            reach.descent,
        );
        let down = format!("{} * size + {}", reach.descent, points(below));
        let room = format!("box(width: 0pt, height: {down}, baseline: {down})");
        format!(
            "layout(space => {{\n  \
             let widest = measure({{ show raw: set text({usual}); {code} }}).width\n  \
             let size = if widest > space.width {{\n    \
             let fitting = calc.floor(space.width * {size} / widest * 10000) / 10000 * 1pt\n    \
             calc.max(fitting, {least})\n  }} else {{ {usual_size} }}\n  \
             v({gap} * ({usual_size} - size))\n  {fitted}\n}})",
            code = raw(verbatim),
            size = style.size.points(),
            usual_size = points(style.size.points()),
            least = points(least),
            gap = reach.line_gap,
            fitted = set_code(verbatim, &text, &room, half),
        )
    }

    /// Emits the line between two passages.
    pub(crate) fn thematic_break(&mut self) {
        let look = self.theme.look().thematic_break;
        self.space(0.0);
        let (above, below) = (look.padding.top.points(), look.padding.bottom.points());
        let _ = writeln!(self.out, "#v({})", points(above));
        self.out.push_str("#block(width: 100%, height: 0pt, {\n");
        for (lower, stroke) in look.rule.iter().flat_map(strokes_across) {
            let _ = writeln!(
                self.out,
                "  place(dy: {}, line(length: 100%, stroke: {stroke}))",
                points(lower)
            );
        }
        self.out.push_str("})\n");
        let _ = writeln!(self.out, "#v({})", points(below));
        self.owe_below_block();
    }
}
