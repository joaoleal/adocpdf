//! Characters a document may contain once the parser stops reserving them.
//!
//! Upgrading `asciidoc-parser` withdraws two refusals: noncharacters
//! (U+FDD0–U+FDEF) and the parser's former private-use sentinels
//! (U+E000–U+E003) become text, and so do the vertical tab and form feed the
//! old parser could not finish reading. Withdrawing a refusal is only safe if
//! the rest of the pipeline accepts what it used to keep out, so this asks the
//! engine directly, starting from the model rather than from AsciiDoc source:
//! the question is whether emission and Typst cope, not whether the parser
//! lets the characters through.
//!
//! What is promised is that each character is carried as text, not that it is
//! drawn. The embedded fonts have no glyph for these code points — a
//! noncharacter has none in any font — so the engine sets nothing for them,
//! exactly as it already does for an admitted private-use character such as
//! U+E004.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use adocpdf_core::document::{Block, Document, InlineText, Paragraph};
use adocpdf_domain::document_plan::plan_document;
use adocpdf_domain::ports::{Date, DocumentRenderer, NoThemeFiles, ThemeRepository, ThemeRequest};
use adocpdf_theme::ShippedThemes;
use adocpdf_typst::emitter::emit;
use adocpdf_typst::fonts::Fonts;
use adocpdf_typst::renderer::TypstRenderer;

/// What became of one paragraph holding `text`.
struct Rendered {
    /// The markup handed to the engine.
    markup: String,
    /// The text read back out of the PDF the engine produced.
    extracted: String,
}

fn render(text: &str) -> Rendered {
    let document = Document::new().with_block(Block::Paragraph(Paragraph::new(InlineText::new(
        text.to_owned(),
    ))));
    let themes = ShippedThemes::new()
        .load(
            &ThemeRequest::default(),
            &NoThemeFiles,
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .expect("the built-in themes load")
        .themes;
    let plan = plan_document(&document, &themes).expect("a one-paragraph document plans");

    let pdf = TypstRenderer::new()
        .render(
            &plan,
            "admitted.adoc",
            Date::new(2026, 8, 20).unwrap(),
            &adocpdf_domain::limits::RenderLimits::default(),
        )
        .expect("the engine compiles a paragraph holding these characters");

    Rendered {
        markup: emit(&plan, &Fonts::load(plan.fonts())).markup,
        extracted: pdf_extract::extract_text_from_mem(&pdf.pdf).expect("the PDF can be read back"),
    }
}

#[test]
fn noncharacters_and_former_sentinels_are_carried_as_text() {
    for character in [
        '\u{fdd0}', '\u{fdef}', '\u{e000}', '\u{e001}', '\u{e002}', '\u{e003}',
    ] {
        let rendered = render(&format!("before {character} after"));

        assert!(
            rendered
                .markup
                .contains(&format!("\"before {character} after\"")),
            "U+{:04X} must reach the engine unchanged, inside the paragraph's string \
             literal, got {:?}",
            character as u32,
            rendered.markup
        );
        assert!(
            rendered.extracted.contains("before") && rendered.extracted.contains("after"),
            "the text around U+{:04X} must reach the page, got {:?}",
            character as u32,
            rendered.extracted
        );
    }
}

#[test]
fn a_vertical_tab_or_form_feed_does_not_stop_the_engine() {
    for character in ['\u{b}', '\u{c}'] {
        let rendered = render(&format!("before{character}after"));

        assert!(
            rendered.extracted.contains("before") && rendered.extracted.contains("after"),
            "U+{:04X} must not cost the text around it, got {:?}",
            character as u32,
            rendered.extracted
        );
    }
}
