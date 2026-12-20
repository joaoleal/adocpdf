//! Laying a plan out with the embedded engine and exporting PDF bytes.

use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr as _;

use adocpdf_domain::document_plan::{LayoutPlan, PageMark, PageStart};
use adocpdf_domain::error::DomainError;
use adocpdf_domain::limits::RenderLimits;
use adocpdf_domain::ports::{Date, DocumentRenderer, Rendered};
use typst::diag::{EcoVec, SourceDiagnostic};
use typst::foundations::Label;
use typst::introspection::Introspector as _;
use typst::layout::{Frame, FrameItem, Point};
use typst::model::{Document as _, Numbering, NumberingPattern};
use typst::utils::PicoStr;
use typst_layout::{Page, PagedDocument};

use adocpdf_core::fonts::FontCatalog;

use crate::divisions;
use crate::emitter::{Emitted, emit};
use crate::fonts::Fonts;
use crate::page::label_of;
use crate::world::InMemoryWorld;

/// Renders through an embedded Typst.
///
/// The engine is a library call, not a subprocess: nothing is written to a
/// temporary file, no binary is shelled out to, and the whole render happens in
/// this process. That is what makes it plausible to run under WASM later, and
/// what will make incremental rendering possible at all.
#[derive(Debug, Clone, Copy, Default)]
pub struct TypstRenderer;

impl TypstRenderer {
    /// Creates a renderer.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

impl DocumentRenderer for TypstRenderer {
    fn render(
        &self,
        plan: &LayoutPlan,
        origin: &str,
        today: Date,
        limits: &RenderLimits,
    ) -> Result<Rendered, DomainError> {
        let failed = |reason| DomainError::LayoutFailed {
            path: origin.to_owned(),
            reason,
        };
        let fonts = Fonts::load(plan.fonts());
        let emitted = emit(plan, &fonts);
        ensure_faces(&emitted, &fonts, plan.fonts()).map_err(failed)?;
        let document = compiled(plan, emitted, fonts, today, limits.faces).map_err(failed)?;
        let mut missing = BTreeSet::new();
        for page in document.pages() {
            unprinted(&page.frame, &mut missing);
        }

        let pdf = typst_pdf::pdf(&document, &typst_pdf::PdfOptions::default())
            .map_err(|diagnostics| failed(describe(&diagnostics)))?;
        Ok(Rendered {
            pdf,
            missing: missing.into_iter().collect(),
        })
    }
}

/// The pages of `plan`, laid out, with what is drawn on them once everything
/// is laid out and the labels a PDF viewer shows for them.
///
/// # Errors
///
/// Returns [`DomainError::LayoutFailed`], naming `origin`, where the engine
/// cannot lay the plan out within the default limits.
pub fn lay_out(plan: &LayoutPlan, origin: &str, today: Date) -> Result<PagedDocument, DomainError> {
    let fonts = Fonts::load(plan.fonts());
    let emitted = emit(plan, &fonts);
    compiled(plan, emitted, fonts, today, RenderLimits::default().faces).map_err(|reason| {
        DomainError::LayoutFailed {
            path: origin.to_owned(),
            reason,
        }
    })
}

/// `emitted`, the source of `plan`, laid out in `fonts`.
fn compiled(
    plan: &LayoutPlan,
    emitted: Emitted,
    fonts: Fonts,
    today: Date,
    most_faces: usize,
) -> Result<PagedDocument, String> {
    let fonts = fonts.for_faces(&emitted.faces, plan.fonts().fallbacks(), most_faces)?;
    let world = InMemoryWorld::new(emitted.markup, fonts, today);
    // Warnings are discarded rather than reported. Every one would be about
    // markup this crate generated, not about anything the author wrote, so
    // surfacing them would blame the author for our output.
    let document = typst::compile::<PagedDocument>(&world)
        .output
        .map_err(|diagnostics| describe(&diagnostics))?;
    let dashes = divisions::dashes(&document, &emitted.cuts);
    Ok(labelled(&document, plan.pagination().counted_from, dashes))
}

/// Refuses text in a face no font has.
///
/// The engine would take the closest face there is and say nothing, so a bold
/// word would not be bold and a reader would not know.
/// Where the theme names a family it does not have, `catalog` says so, and
/// so does the refusal.
fn ensure_faces(emitted: &Emitted, fonts: &Fonts, catalog: &FontCatalog) -> Result<(), String> {
    for (family, style) in &emitted.faces {
        if let Some(file) = fonts.unreadable(family, *style) {
            return Err(format!("{file:?} cannot be read as a font"));
        }
        if !fonts.provides_family(family) {
            let place = catalog
                .place_named(family)
                .map_or_else(String::new, |place| format!(" ({place})"));
            return Err(format!(
                "the theme names the font family {:?}, which no font provides{place}",
                family.as_str()
            ));
        }
        if !fonts.provides(family, *style) {
            return Err(format!(
                "the font family {:?} has no {style} face",
                family.as_str()
            ));
        }
    }
    Ok(())
}

/// Adds to `missing` each character `frame` prints as no glyph at all.
///
/// The last face of every list has no gap filled by another, since the engine
/// is told not to look further, so a character it lacks is shaped as the
/// font's empty glyph, number zero. Spaces and breaks are not printed, so they
/// are never missing.
fn unprinted(frame: &Frame, missing: &mut BTreeSet<char>) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Group(group) => unprinted(&group.frame, missing),
            FrameItem::Text(text) => {
                for glyph in text.glyphs.iter().filter(|glyph| glyph.id == 0) {
                    let letters = text.text.get(glyph.range()).unwrap_or_default();
                    missing.extend(letters.chars().filter(|letter| !letter.is_whitespace()));
                }
            }
            _ => {}
        }
    }
}

/// Gives each page, as the label a PDF viewer shows for it, the number its
/// footer and the table of contents give it.
///
/// Done to the pages rather than in the markup because the engine changes a
/// page's numbering only where a page begins, and the count can start in the
/// middle of text that runs on over several.
fn labelled(
    document: &PagedDocument,
    start: PageStart,
    mut dashes: BTreeMap<usize, Vec<(Point, FrameItem)>>,
) -> PagedDocument {
    let pattern = |pattern| {
        NumberingPattern::from_str(pattern)
            .ok()
            .map(Numbering::Pattern)
    };
    let (counted, before) = (pattern("1"), pattern("i"));
    let first = first_page(document, start);

    let pages = document
        .pages()
        .iter()
        .zip(1..)
        .enumerate()
        .map(|(index, (page, physical))| {
            let (numbering, number) = match first {
                Some(first) if physical >= first => (counted.clone(), physical - first + 1),
                _ => (before.clone(), physical),
            };
            let mut frame = page.frame.clone();
            if let Some(items) = dashes.remove(&index) {
                divisions::draw(&mut frame, items);
            }
            Page {
                numbering,
                number,
                frame,
                ..page.clone()
            }
        });
    PagedDocument::new(pages.collect(), document.info().clone())
}

/// The page the count starts at, by its place in the file, if it ever does.
fn first_page(document: &PagedDocument, start: PageStart) -> Option<u64> {
    let place = if start.marked {
        let introspector = document.introspector();
        let label = Label::new(PicoStr::intern(label_of(PageMark::Count)))?;
        let mark = introspector.query_label(label).ok()?.location()?;
        introspector.page(mark)?.get()
    } else {
        1
    };
    Some(u64::try_from(place).ok()? + u64::from(start.skipped))
}

/// Reduces engine diagnostics to one message.
///
/// Only the messages are kept: the spans point into markup this crate
/// generated, so reporting them would give the author positions in a file they
/// never wrote.
fn describe(diagnostics: &EcoVec<SourceDiagnostic>) -> String {
    if diagnostics.is_empty() {
        return "the layout engine failed without saying why".to_owned();
    }

    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.message.as_str())
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use adocpdf_core::document::{Block, Document, InlineNode, InlineStyle, InlineText, Paragraph};
    use adocpdf_core::fonts::{FontCatalog, FontData, FontFace};
    use adocpdf_core::style::{FontStyle, TextStyle};
    use adocpdf_core::theme::{Theme, ThemeSet};
    use adocpdf_core::typography::Typography;
    use adocpdf_domain::document_plan::plan_document;

    use super::*;
    use crate::testing::{family, theme, themes};

    fn a_date() -> Date {
        Date::new(2026, 8, 16).unwrap()
    }

    fn plan_of(document: &Document) -> LayoutPlan {
        plan_document(document, &themes()).unwrap()
    }

    #[test]
    fn a_document_renders_to_pdf_bytes() {
        let document = Document::new()
            .with_title(InlineText::new("Report"))
            .with_block(Block::Paragraph(Paragraph::new(InlineText::new(
                "The quick brown fox jumps over the lazy dog.",
            ))));

        let bytes = TypstRenderer::new()
            .render(
                &plan_of(&document),
                "book.adoc",
                a_date(),
                &RenderLimits::default(),
            )
            .expect("a plain document lays out")
            .pdf;

        assert!(
            bytes.starts_with(b"%PDF-"),
            "the output must be a PDF, got: {:?}",
            &bytes[..bytes.len().min(16)]
        );
        assert!(bytes.len() > 500, "a real PDF is not a handful of bytes");
    }

    #[test]
    fn the_same_plan_renders_to_the_same_bytes() {
        let document = Document::new()
            .with_title(InlineText::new("Report"))
            .with_block(Block::Paragraph(Paragraph::new(InlineText::new("Body."))));
        let renderer = TypstRenderer::new();

        let first = renderer
            .render(
                &plan_of(&document),
                "book.adoc",
                a_date(),
                &RenderLimits::default(),
            )
            .unwrap();
        let second = renderer
            .render(
                &plan_of(&document),
                "book.adoc",
                a_date(),
                &RenderLimits::default(),
            )
            .unwrap();

        assert_eq!(
            first, second,
            "identical input must produce byte-identical output"
        );
    }

    #[test]
    fn an_empty_document_still_renders() {
        let bytes = TypstRenderer::new()
            .render(
                &plan_of(&Document::new()),
                "empty.adoc",
                a_date(),
                &RenderLimits::default(),
            )
            .expect("an empty document is not an error")
            .pdf;

        assert!(bytes.starts_with(b"%PDF-"));
    }

    #[test]
    fn markup_characters_in_content_do_not_break_the_render() {
        let document = Document::new().with_block(Block::Paragraph(Paragraph::new(
            InlineText::new(r#"#set page(width: 1cm) *bold* _under_ $x^2$ ") #("#),
        )));

        let rendered = TypstRenderer::new()
            .render(
                &plan_of(&document),
                "hostile.adoc",
                a_date(),
                &RenderLimits::default(),
            )
            .expect("content that looks like markup must still render");

        assert!(rendered.pdf.starts_with(b"%PDF-"));
        assert!(rendered.missing.is_empty());
    }

    #[test]
    fn what_no_typeface_has_is_named_once_and_in_order() {
        let document = Document::new().with_block(Block::Paragraph(Paragraph::new(
            InlineText::new("本 → 日 and 本 ✓"),
        )));

        let rendered = TypstRenderer::new()
            .render(
                &plan_of(&document),
                "book.adoc",
                a_date(),
                &RenderLimits::default(),
            )
            .unwrap();

        assert_eq!(rendered.missing, ['日', '本']);
    }

    /// What rendering a bold word says in a theme whose family has `faces`.
    fn refusal(faces: &[(&str, FontStyle)]) -> String {
        refusal_within(faces, RenderLimits::default())
    }

    /// The same, within `limits`.
    fn refusal_within(faces: &[(&str, FontStyle)], limits: RenderLimits) -> String {
        let face = FontFace {
            file: "some.ttf".to_owned(),
            data: FontData::new(crate::fonts::LAST_RESORT),
        };
        let fonts = faces
            .iter()
            .fold(FontCatalog::new(), |fonts, (name, style)| {
                fonts.with_face(family(name), *style, face.clone())
            });
        let text = TextStyle {
            family: family("Brand"),
            ..theme().typography().text.clone()
        };
        let theme = Theme::new(*theme().geometry(), Typography::new(text));
        let document = Document::new().with_block(Block::Paragraph(Paragraph::new(
            InlineText::from_nodes(vec![InlineNode::styled(
                InlineStyle::Strong,
                vec![InlineNode::text("bold")],
            )]),
        )));
        let plan = plan_document(&document, &ThemeSet::new(theme).with_fonts(fonts)).unwrap();

        TypstRenderer::new()
            .render(&plan, "book.adoc", a_date(), &limits)
            .map_or_else(|error| error.to_string(), |_| "nothing".to_owned())
    }

    #[test]
    fn a_plan_past_the_faces_it_is_given_stops_the_render() {
        // The themes count faces when they are loaded; this is the backstop,
        // reached only by a plan handed over directly.
        let faces = [("Brand", FontStyle::Normal), ("Brand", FontStyle::Bold)];

        let refused = refusal_within(&faces, RenderLimits { faces: 1 });

        assert!(refused.ends_with("raise the limit font-faces"), "{refused}");
        assert_eq!(refusal_within(&faces, RenderLimits { faces: 2 }), "nothing");
    }

    #[test]
    fn a_family_nobody_provides_is_named_rather_than_replaced() {
        assert!(refusal(&[("Other", FontStyle::Normal)]).contains("\"Brand\""));
    }

    #[test]
    fn a_style_the_family_has_no_face_for_is_named_with_it() {
        let regular = ("Brand", FontStyle::Normal);
        let refused = refusal(&[regular]);
        assert!(
            refused.contains("Brand") && refused.contains("bold"),
            "got: {refused}"
        );
        assert_eq!(refusal(&[regular, ("Brand", FontStyle::Bold)]), "nothing");
    }

    #[test]
    fn a_failure_names_the_document_it_was_laying_out() {
        let error = DomainError::LayoutFailed {
            path: "book.adoc".to_owned(),
            reason: describe(&EcoVec::new()),
        };

        assert!(error.to_string().contains("book.adoc"));
    }

    #[test]
    fn diagnostics_are_reduced_to_their_messages() {
        assert_eq!(
            describe(&EcoVec::new()),
            "the layout engine failed without saying why"
        );
    }
}
