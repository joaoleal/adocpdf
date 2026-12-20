//! Tier 2 of the injection property: the engine as its own oracle.
//!
//! The Tier 1 properties beside `string_literal` prove the output matches
//! *our* model of an engine string literal. They would pass a systematic
//! misunderstanding of Typst's grammar just as happily as a correct one, since
//! the inverse decoder they round-trip through was written from the same
//! understanding.
//!
//! So this file asks the engine. It emits text through the real rendering path
//! the renderer uses, then reads the text back out of the finished PDF and
//! asserts it is what went in. That is expensive — a full layout and PDF
//! export per case — so the case count is low by design, and Tier 1 does the
//! exploring.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_core::document::{Block, Document, InlineText, Paragraph};
use adocpdf_core::fonts::{FontCatalog, FontData, FontFace};
use adocpdf_core::settings::Setting;
use adocpdf_core::style::{FontStyle, TextStyle};
use adocpdf_core::theme::{Theme, ThemeSet, plain_theme};
use adocpdf_core::typography::{FontFamily, Typography};
use adocpdf_domain::document_plan::plan_document;
use adocpdf_domain::ports::{Date, DocumentRenderer};
use adocpdf_typst::fonts::LAST_RESORT_FAMILY;
use adocpdf_typst::renderer::TypstRenderer;
use proptest::prelude::*;

/// The plainest theme there is, in the one typeface this crate holds.
fn themes() -> ThemeSet {
    let family = FontFamily::new(LAST_RESORT_FAMILY).unwrap();
    let face = FontFace {
        file: "DejaVuSans.ttf".to_owned(),
        data: FontData::new(include_bytes!("../assets/fonts/DejaVuSans.ttf").as_slice()),
    };
    let fonts = FontStyle::ALL
        .into_iter()
        .fold(FontCatalog::new(), |fonts, style| {
            fonts.with_face(family.clone(), style, face.clone())
        });
    let plain = plain_theme();
    let typography = Typography::new(TextStyle {
        family,
        ..plain.typography().text.clone()
    });
    ThemeSet::new(Theme::new(*plain.geometry(), typography)).with_fonts(fonts)
}

/// Text that a PDF can actually represent and that extraction can return.
///
/// This is narrower than Tier 1's generator, deliberately. Tier 1 asks what
/// the escaper does with any input at all, including control characters that
/// have no visual form. Here the question is different — whether the engine
/// renders our literal as the characters we meant — and a character with no
/// glyph, or one the PDF text layer normalises, cannot answer it either way.
///
/// The characters that matter most are still present: the quote and the
/// backslash, which are what an injection would have to use, and the markup
/// metacharacters that would mean something if this were emitted as markup.
fn renderable_text() -> impl Strategy<Value = String> {
    let character = prop_oneof![
        6 => prop::char::range('a', 'z'),
        2 => prop::char::range('A', 'Z'),
        2 => prop::char::range('0', '9'),
        4 => prop_oneof![
            Just('"'), Just('\\'), Just('*'), Just('_'), Just('#'),
            Just('$'), Just('@'), Just('<'), Just('>'), Just('`'),
            Just('['), Just(']'), Just('('), Just(')'), Just('='),
            Just('-'), Just('+'), Just('/'), Just('~'), Just('^'),
        ],
        2 => Just(' '),
    ];

    proptest::collection::vec(character, 1..24).prop_map(|characters| {
        let text: String = characters.into_iter().collect();
        // Leading and trailing spaces do not survive a round trip through PDF
        // text extraction, and that is a property of PDF, not of the escaper.
        text.trim().to_owned()
    })
}

/// The text a reader would see, extracted from the finished PDF.
fn text_of(pdf: &[u8]) -> String {
    pdf_extract::extract_text_from_mem(pdf).expect("the PDF can be read back")
}

/// Renders one paragraph and returns what the PDF says it contains.
fn render_paragraph(text: &str) -> String {
    // With no footer, so that the text is all there is on the page.
    let document = Document::new()
        .with_setting(Setting::FooterShown(false))
        .with_block(Block::Paragraph(Paragraph::new(InlineText::new(text))));
    let plan = plan_document(&document, &themes()).expect("a paragraph plans");
    let bytes = TypstRenderer::new()
        .render(
            &plan,
            "property.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::RenderLimits::default(),
        )
        .expect("a paragraph renders");

    text_of(&bytes.pdf)
}

proptest! {
    // A hundred cases, not the default 256, and not a guess: measured at
    // 13ms per case (20 cases in 0.26s, 200 in 2.63s — linear, since each one
    // is a full Typst layout plus a PDF export). A hundred costs about 1.3s.
    //
    // The number is a trade, and the trade is only this tier's. Tier 1 runs
    // the default case count against the same function for free, so exploring
    // the input space is its job; this tier exists to catch a disagreement
    // between our model of a string literal and the engine's, and a
    // disagreement that systematic does not need many cases to show up.
    #![proptest_config(ProptestConfig::with_cases(100))]

    /// Whatever the source said, that is what the reader sees — and nothing
    /// the source said became an instruction on the way.
    #[test]
    fn text_survives_the_real_rendering_path_unchanged(text in renderable_text()) {
        prop_assume!(!text.is_empty());

        let rendered = render_paragraph(&text);
        let seen: String = rendered.split_whitespace().collect();
        let meant: String = text.split_whitespace().collect();

        prop_assert!(
            seen.contains(&meant),
            "the engine displayed {seen:?}, which does not contain the source text {meant:?}"
        );
    }
}

// The same claim one tier out, with inline structure in play.
//
// The properties beside `decode` prove no source can put a marker into the
// stream. This asks the engine whether structure built from that stream stays
// structure — whether a styled run renders as text under a face, and not as an
// instruction the source talked the emitter into writing.

use adocpdf_core::document::{InlineNode, InlineStyle};

/// Renders one styled paragraph and returns what the PDF says it contains.
fn render_styled(style: InlineStyle, text: &str) -> String {
    let content = InlineText::from_nodes(vec![
        InlineNode::text("before "),
        InlineNode::styled(style, vec![InlineNode::text(text)]),
        InlineNode::text(" after"),
    ]);
    let document = Document::new()
        .with_setting(Setting::FooterShown(false))
        .with_block(Block::Paragraph(Paragraph::new(content)));
    let plan = plan_document(&document, &themes()).expect("a paragraph plans");
    let bytes = TypstRenderer::new()
        .render(
            &plan,
            "property.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::RenderLimits::default(),
        )
        .expect("a styled paragraph renders");

    text_of(&bytes.pdf)
}

proptest! {
    // Six styles times a full layout and PDF export each, so the case count is
    // lower still than the tier's other property.
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// Text inside a style is still text: it survives to the page unchanged,
    /// and the words around it survive with it.
    #[test]
    fn styled_text_survives_the_real_rendering_path(text in renderable_text()) {
        prop_assume!(!text.is_empty());

        for style in [
            InlineStyle::Strong,
            InlineStyle::Emphasis,
            InlineStyle::Monospace,
            InlineStyle::Highlight,
        ] {
            let rendered = render_styled(style, &text);
            let seen: String = rendered.split_whitespace().collect();
            let meant: String = text.split_whitespace().collect();

            prop_assert!(
                seen.contains(&meant),
                "{style:?} displayed {seen:?}, which does not contain {meant:?}"
            );
            prop_assert!(
                seen.contains("before") && seen.contains("after"),
                "{style:?} lost the text around it: {seen:?}"
            );
        }
    }
}

// Document structure carries text of its own: names, revisions, captions,
// signifiers and titles. Each is a separate path into the markup, so each is
// asked the same question.

use adocpdf_core::document::{
    ContentsDepth, Doctype, HeadingLevel, Part, Section, TableOfContents,
};
use adocpdf_core::header::{Author, Revision};
use adocpdf_core::numbering::{PartNumber, SectionNumber};
use adocpdf_core::settings::{AuthorTemplate, Contact};
use adocpdf_core::title::Title;

/// Renders a document and returns its text with the whitespace taken out,
/// since where a line broke is not what is being asked.
fn render_squeezed(document: &Document) -> String {
    let plan = plan_document(document, &themes()).expect("the document plans");
    let bytes = TypstRenderer::new()
        .render(
            &plan,
            "property.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::RenderLimits::default(),
        )
        .expect("the document renders");

    squeeze(&text_of(&bytes.pdf))
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect()
}

/// Text written to end the call it is in and start an instruction.
const HOSTILE: &str = r#"x") #set page(width: 1cm) #pagebreak() #text("y"#;

/// How many times `document` shows the hostile text, whole.
fn times_shown(document: &Document) -> usize {
    render_squeezed(document).matches(&squeeze(HOSTILE)).count()
}

/// A title whose main part and subtitle are both hostile.
fn twice_hostile() -> Title {
    Title::new(InlineText::new(format!("{HOSTILE} | {HOSTILE}"))).divided_at(" |")
}

#[test]
fn no_part_of_the_header_can_become_an_instruction() {
    let hostile = || InlineText::new(HOSTILE);
    let template = AuthorTemplate::parse(&format!("{HOSTILE}{{author}}{{email}}")).unwrap();
    let document = Document::new()
        .with_doctype(Doctype::Book)
        .with_title(twice_hostile())
        .with_author(Author::new(hostile()).with_email(hostile()))
        .with_author(Author::new(hostile()))
        .with_setting(Setting::AuthorTemplate(Contact::Url, template))
        .with_setting(Setting::AuthorsDelimiter(hostile()))
        .with_setting(Setting::RevisionDelimiter(hostile()))
        .with_revision(
            Revision::new()
                .with_label(hostile())
                .with_number(hostile())
                .with_date(hostile())
                .with_remark(hostile()),
        );

    // Two parts of the title, three of the first author, the delimiter, the
    // second author, and the revision's four with its delimiter.
    assert_eq!(times_shown(&document), 12);

    let article = Document::new().with_title(twice_hostile());
    assert_eq!(times_shown(&article), 2);
}

#[test]
fn neither_part_of_a_divided_heading_can_become_an_instruction() {
    let title = twice_hostile();
    let document = Document::new().with_block(Block::Section(Section::new(
        title,
        HeadingLevel::new(1).unwrap(),
    )));

    assert_eq!(times_shown(&document), 2);
}

fn section(heading: InlineText) -> Section {
    Section::new(heading, HeadingLevel::new(1).unwrap())
}

#[test]
fn neither_a_caption_nor_an_appendix_letter_can_become_an_instruction() {
    let document = Document::new()
        .with_block(Block::Section(
            section(InlineText::new("One")).with_caption(InlineText::new(HOSTILE)),
        ))
        .with_block(Block::Section(
            section(InlineText::new("Two"))
                .with_number(SectionNumber::labelled(HOSTILE, vec![1]).unwrap()),
        ));

    assert_eq!(times_shown(&document), 2);
}

#[test]
fn neither_a_chapter_nor_a_part_signifier_can_become_an_instruction() {
    let hostile = || InlineText::new(HOSTILE);
    let chapter = section(InlineText::new("One"))
        .with_number(SectionNumber::new(vec![1]).unwrap())
        .with_signifier(hostile());
    let part = Part::new(InlineText::new("Start"))
        .with_number(PartNumber::new(1).unwrap())
        .with_signifier(hostile())
        .with_block(Block::Section(chapter));
    let document = Document::new()
        .with_doctype(Doctype::Book)
        .with_block(Block::Part(part));

    assert_eq!(times_shown(&document), 2);
}

#[test]
fn neither_the_contents_title_nor_an_entry_can_become_an_instruction() {
    let hostile = || InlineText::new(HOSTILE);
    let contents = TableOfContents::new(ContentsDepth::new(2).unwrap()).with_title(hostile());
    let chapter = section(hostile())
        .with_number(SectionNumber::new(vec![1]).unwrap())
        .with_signifier(hostile());
    let document = Document::new()
        .with_doctype(Doctype::Book)
        .with_block(Block::Contents(contents))
        .with_block(Block::Section(chapter));

    assert_eq!(
        times_shown(&document),
        4,
        "the contents title, the entry, and the signifier and title of the heading"
    );
}
