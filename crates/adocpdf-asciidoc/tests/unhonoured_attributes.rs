//! What a block's attribute list asked for and the page does not show.
//!
//! An ID, a role or an option that nothing here acts on is dropped from the
//! page, so it has to be named in the report: the omission is never silent.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, Document, InlineNode};
use adocpdf_domain::error::SourceLocation;
use adocpdf_domain::ports::{Asked, Date, DocumentParser, ParseOutcome, ThemeRequest};

fn parse(source: &str) -> ParseOutcome {
    AsciidocParser::new()
        .parse(
            source,
            "book.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses")
}

fn skipped(source: &str) -> Vec<String> {
    parse(source)
        .skipped
        .into_iter()
        .map(|skipped| skipped.construct)
        .collect()
}

fn document(source: &str) -> Document {
    parse(source).document
}

#[test]
fn an_explicit_section_id_is_reported_and_changes_nothing() {
    let outcome = parse("= T\n\n[#here]\n== One\n\nBody.\n");

    assert_eq!(outcome.skipped.len(), 1, "got: {:?}", outcome.skipped);
    assert_eq!(outcome.skipped[0].construct, r#"id "here""#);
    assert_eq!(outcome.skipped[0].location.line, 3);
    assert_eq!(outcome.document, document("= T\n\n== One\n\nBody.\n"));
}

#[test]
fn every_spelling_of_a_block_id_is_reported() {
    for source in [
        "[#x]\nText.\n",
        "[[x]]\nText.\n",
        "[id=x]\nText.\n",
        "[[x]]\n== Section\n",
        "[discrete#x]\n== Aside\n",
        "[#x]\n----\ncode\n----\n",
        "[#x]\n'''\n",
        "[#x]\n|===\n|a table\n|===\n",
    ] {
        let reported = skipped(source);
        assert!(
            reported.contains(&r#"id "x""#.to_owned()),
            "{source:?} reported {reported:?}"
        );
    }
}

#[test]
fn each_explicit_id_has_an_entry_of_its_own() {
    assert_eq!(
        skipped("[#one]\nFirst.\n\n[#two]\nSecond.\n"),
        [r#"id "one""#, r#"id "two""#]
    );
    assert_eq!(
        skipped("[[one]]\n[#two,id=three]\nText.\n"),
        [r#"id "one""#, r#"id "two""#, r#"id "three""#],
        "three ids on one block are still three ids"
    );
}

#[test]
fn a_generated_section_id_is_not_reported() {
    assert!(skipped("= T\n\n== One\n\nBody.\n\n=== Two\n\nMore.\n").is_empty());
}

#[test]
fn the_document_s_own_id_and_role_are_reported() {
    assert_eq!(
        skipped("[#top.wide]\n= T\n\nBody.\n"),
        [r#"id "top""#, r#"role "wide""#]
    );
}

#[test]
fn a_role_on_a_container_is_reported_and_its_content_kept() {
    let outcome = parse("[.fancy]\n====\nInside.\n====\n");

    assert_eq!(outcome.skipped.len(), 1, "got: {:?}", outcome.skipped);
    assert_eq!(outcome.skipped[0].construct, r#"role "fancy""#);
    assert_eq!(outcome.skipped[0].location.line, 1);
    assert_eq!(outcome.document, document("====\nInside.\n====\n"));
}

#[test]
fn a_role_is_reported_on_every_kind_of_block_that_does_not_honour_it() {
    for source in [
        "[.lead]\n== Section\n",
        "[.lead]\n----\ncode\n----\n",
        "[.lead]\n  indented\n",
        "[.lead]\n* item\n",
        "[NOTE.lead]\nText.\n",
        "[quote.lead]\nText.\n",
    ] {
        assert_eq!(
            skipped(source),
            [r#"role "lead""#],
            "only a paragraph can be a lead paragraph: {source:?}"
        );
    }
}

#[test]
fn the_paragraph_roles_that_are_honoured_are_not_reported() {
    assert!(skipped("[.lead.text-center]\nText.\n").is_empty());
}

#[test]
fn an_option_nothing_acts_on_is_reported_and_its_block_kept() {
    let outcome = parse("[%unbreakable]\nText.\n");

    assert_eq!(outcome.skipped.len(), 1, "got: {:?}", outcome.skipped);
    assert_eq!(outcome.skipped[0].construct, r#"option "unbreakable""#);
    assert_eq!(outcome.document, document("Text.\n"));
}

#[test]
fn an_option_is_reported_on_sections_and_containers_alike() {
    assert_eq!(skipped("[%notitle]\n== S\n"), [r#"option "notitle""#]);
    assert_eq!(
        skipped("[opts=\"a,b\"]\n====\nx\n====\n"),
        [r#"option "a""#, r#"option "b""#]
    );
}

#[test]
fn hard_breaks_are_applied_by_the_parser_and_so_not_reported() {
    for source in [
        "[%hardbreaks]\none\ntwo\n",
        "[NOTE%hardbreaks]\none\ntwo\n",
        "[quote%hardbreaks]\none\ntwo\n",
    ] {
        let outcome = parse(source);
        assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);

        let paragraph = match &outcome.document.body()[0] {
            Block::Paragraph(paragraph) => paragraph,
            Block::Admonition(admonition) => only_paragraph(admonition.body()),
            Block::Quotation(quotation) => only_paragraph(quotation.body()),
            other => panic!("expected a paragraph, got {other:?}"),
        };
        assert!(
            paragraph.text().nodes().contains(&InlineNode::LineBreak),
            "the exemption is only honest if the break is there: {source:?}"
        );
    }
}

/// Whether each block of code in the document is made to fit.
fn fitted(source: &str) -> Vec<bool> {
    parse(source)
        .document
        .body()
        .iter()
        .map(|block| match block {
            Block::Verbatim(verbatim) => verbatim.is_fitted(),
            other => panic!("expected code, got {other:?}"),
        })
        .collect()
}

#[test]
fn code_can_be_made_to_fit_by_its_own_option() {
    for source in [
        "[%autofit]\n----\nx\n----\n",
        "[source%autofit,ruby]\n----\nx\n----\n",
        "[%autofit]\n....\nx\n....\n",
        "[%autofit]\n x\n",
    ] {
        assert_eq!(fitted(source), [true], "{source:?}");
        assert_eq!(skipped(source), [""; 0], "{source:?}");
    }
    assert_eq!(fitted("----\nx\n----\n"), [false]);
}

#[test]
fn an_attribute_makes_all_code_after_it_fit() {
    let source = "----\na\n----\n\n:autofit-option:\n\n----\nb\n----\n\n....\nc\n....\n\n\
                  :autofit-option!:\n\n----\nd\n----\n";

    assert_eq!(fitted(source), [false, true, true, false]);
    assert_eq!(skipped(source), [""; 0]);
}

#[test]
fn a_block_that_is_not_code_is_not_made_to_fit() {
    assert_eq!(
        skipped("[%autofit]\n====\nx\n====\n"),
        [r#"option "autofit""#]
    );
}

fn only_paragraph(blocks: &[Block]) -> &adocpdf_core::document::Paragraph {
    let [Block::Paragraph(paragraph)] = blocks else {
        panic!("expected one paragraph, got {blocks:?}");
    };
    paragraph
}

#[test]
fn hard_breaks_are_reported_where_the_parser_does_not_apply_them() {
    for source in [
        "[%hardbreaks]\n====\none\ntwo\n====\n",
        "[NOTE%hardbreaks]\n====\none\ntwo\n====\n",
        "[%hardbreaks]\nTIP: one\ntwo\n",
        "[%hardbreaks]\n* one\ntwo\n",
        "[%hardbreaks]\n----\none\ntwo\n----\n",
    ] {
        assert_eq!(skipped(source), [r#"option "hardbreaks""#], "{source:?}");
    }
}

#[test]
fn a_comment_s_attributes_go_unreported_with_the_comment() {
    assert!(
        skipped("[comment#x.y%z]\n--\nhidden\n--\n\nText.\n").is_empty(),
        "leaving a comment out is doing what the author asked"
    );
}

#[test]
fn what_is_asked_of_a_list_item_is_reported() {
    for source in [
        "* x\n[#b.r%o]\n* y\n",
        ". x\n[#b.r%o]\n. y\n",
        "a:: x\n[#b.r%o]\nb:: y\n",
        "* [x] x\n[#b.r%o]\n* [ ] y\n",
        "* x\n[#b.r%o]\n** y\n",
    ] {
        assert_eq!(
            skipped(source),
            [r#"id "b""#, r#"role "r""#, r#"option "o""#],
            "{source:?}"
        );
    }
    assert_eq!(skipped(". n\n[[k]]\n. m\n"), [r#"id "k""#]);
}

#[test]
fn an_anchor_at_the_end_of_a_section_title_is_reported_by_its_id() {
    for (title, id) in [
        ("== One [[here]]", "here"),
        ("== One [[here,Label]]", "here"),
        ("== One [[here]] ==", "here"),
        ("== *One* [[a.b-c]]  ", "a.b-c"),
    ] {
        let source = format!("= T\n\n{title}\n\nBody.\n");
        let outcome = parse(&source);

        assert_eq!(outcome.skipped.len(), 1, "{title}: {:?}", outcome.skipped);
        assert_eq!(outcome.skipped[0].construct, format!("id {id:?}"));
        assert_eq!(outcome.skipped[0].location.line, 3);
        let Block::Section(section) = &outcome.document.body()[0] else {
            panic!("expected a section");
        };
        assert_eq!(section.heading().plain_text(), "One");
    }
}

#[test]
fn a_title_with_brackets_of_its_own_has_no_anchor() {
    for title in [
        "== One [x]",
        "== One [[ not an id ]]",
        "== One ==",
        "== One",
    ] {
        let outcome = parse(&format!("= T\n\n{title}\n\nBody.\n"));
        assert!(outcome.skipped.is_empty(), "{title}: {:?}", outcome.skipped);
    }
}

#[test]
fn what_a_document_asks_of_the_pages_or_the_theme_is_reported() {
    for name in [
        "back-cover-image",
        "front-cover-image",
        "hyphens",
        "media",
        "outline",
        "outline-title",
        "outlinelevels",
        "page-background-image",
        "page-background-image-recto",
        "page-foreground-image",
        "page-numbering-style",
        "pdf-folio-placement",
        "running-content-height",
        "title-logo-image",
        "title-page-background-image",
        "title-page-logo-image",
    ] {
        let expected = [format!("attribute {name:?}")];
        assert_eq!(
            skipped(&format!("= T\n:{name}: other\n\nBody.\n")),
            expected
        );
        assert_eq!(
            skipped(&format!("= T\n\nBody.\n\n:{name}: other\n")),
            expected,
            "wherever it stands"
        );
    }
}

#[test]
fn prepress_is_reported_with_what_of_it_is_not_done() {
    assert_eq!(
        skipped("= T\n:media: prepress\n\nBody.\n"),
        [
            "attribute \"media\" with value \"prepress\" (no blank page is added so that a \
             chapter begins on a right-hand page, and pages do not alternate their inner and \
             outer margins)"
        ]
    );
}

#[test]
fn what_a_header_asks_of_its_pages_is_handed_on_as_it_is_written() {
    let outcome = parse(
        "= T\n:pdf-page-size: [8in, 10in]\n:pdf-page-layout: landscape\n\
         :pdf-page-margin:\n:text-align!:\n\nBody.\n",
    );

    assert!(outcome.skipped.is_empty(), "got: {:?}", outcome.skipped);
    let asked = |value: &str, line| {
        Some(Asked {
            value: value.to_owned(),
            location: SourceLocation::new(line, 1),
        })
    };
    assert_eq!(
        outcome.theme,
        ThemeRequest {
            page_size: asked("[8in, 10in]", 2),
            page_layout: asked("landscape", 3),
            page_margin: asked("", 4),
            ..ThemeRequest::default()
        }
    );
}

#[test]
fn what_a_header_asks_of_its_theme_is_handed_on_as_it_is_written() {
    let outcome = parse(
        "= T\n:pdf-theme: brand\n:pdf-themesdir: {docdir}/themes\n\
         :pdf-fontsdir: fonts;GEM_FONTS_DIR\n:media: print\n\nBody.\n",
    );

    let asked = |value: &str, line| {
        Some(Asked {
            value: value.to_owned(),
            location: SourceLocation::new(line, 1),
        })
    };
    assert_eq!(
        outcome.theme,
        ThemeRequest {
            theme: asked("brand", 2),
            themes_dir: asked("{docdir}/themes", 3),
            fonts_dir: asked("fonts;GEM_FONTS_DIR", 4),
            media: asked("print", 5),
            ..ThemeRequest::default()
        }
    );
    let reported: Vec<_> = outcome
        .skipped
        .iter()
        .map(|skip| skip.construct.as_str())
        .collect();
    assert!(
        reported.is_empty(),
        "print picks the theme, and prints the address of a link, and links are \
         reported each on its own: {reported:?}"
    );
}

#[test]
fn what_is_asked_of_the_pages_after_the_header_comes_too_late() {
    for name in [
        "pdf-fontsdir",
        "pdf-page-layout",
        "pdf-page-margin",
        "pdf-page-size",
        "pdf-theme",
        "pdf-themesdir",
        "text-align",
    ] {
        let outcome = parse(&format!("= T\n\nBody.\n\n:{name}: left\n"));

        assert_eq!(outcome.theme, ThemeRequest::default());
        assert_eq!(
            skipped(&format!("= T\n\nBody.\n\n:{name}: left\n")),
            [format!("attribute {name:?} after the header")]
        );
    }
}

#[test]
fn an_attribute_that_asks_for_nothing_is_not_reported() {
    assert!(
        skipped("= T\n:pdf-theme!:\n:media: screen\n:mine: x\n:Title-Page:\n\nBody.\n").is_empty()
    );
}

#[test]
fn an_abstract_is_honoured_on_a_paragraph_and_an_open_block() {
    for block in [
        "[abstract]\nText.\n",
        "[abstract]\n--\nText.\n--\n",
        ".Title\n[abstract]\nText.\n",
        "* a\n+\n[abstract]\nText.\n",
    ] {
        let outcome = parse(&format!("= T\n\n{block}"));

        assert!(
            outcome.skipped.is_empty(),
            "{block:?}: {:?}",
            outcome.skipped
        );
        let document = format!("{:?}", outcome.document);
        assert!(
            document.contains("Abstract") && document.contains("Text."),
            "{block:?}"
        );
    }
    assert!(skipped("= T\n\n[abstract]\n== Summary\n\nText.\n").is_empty());
}

#[test]
fn abstract_on_a_block_that_cannot_be_one_is_reported() {
    for block in [
        "[abstract]\n====\nText.\n====\n",
        "[abstract]\n----\nText.\n----\n",
    ] {
        assert_eq!(
            skipped(&format!("= T\n\n{block}")),
            [r#"block style "abstract""#],
            "{block:?}"
        );
    }
}

#[test]
fn a_style_that_changes_nothing_is_reported() {
    for style in ["partintro", "mine", "example", "stem"] {
        assert_eq!(
            skipped(&format!("= T\n\n[{style}]\nText.\n")),
            [format!("block style {style:?}")]
        );
    }
    for (style, text) in [
        ("normal", " Text."),
        ("quote", "Text."),
        ("verse", "Text."),
        ("NOTE", "Text."),
        ("source", "Text."),
        ("listing", "Text."),
        ("literal", "Text."),
    ] {
        let skipped = skipped(&format!("= T\n\n[{style}]\n{text}\n"));
        assert!(skipped.is_empty(), "{style}: {skipped:?}");
    }
}
