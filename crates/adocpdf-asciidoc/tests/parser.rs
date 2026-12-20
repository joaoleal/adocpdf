//! The parser adapter against real AsciiDoc sources.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::Block;
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome};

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

fn paragraphs(blocks: &[Block]) -> Vec<String> {
    blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph(paragraph) => Some(paragraph.text().plain_text()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_document_title_becomes_the_document_title() {
    let outcome = parse("= The Report\n\nOpening words.\n");

    assert_eq!(
        outcome
            .document
            .title()
            .map(|title| title.whole().plain_text()),
        Some("The Report".to_owned())
    );
}

#[test]
fn a_document_without_a_title_has_none() {
    let outcome = parse("Just a paragraph.\n");

    assert!(outcome.document.title().is_none());
}

#[test]
fn paragraphs_carry_their_text() {
    let outcome = parse("= Title\n\nFirst paragraph.\n\nSecond paragraph.\n");

    assert_eq!(
        paragraphs(outcome.document.body()),
        ["First paragraph.", "Second paragraph."]
    );
}

#[test]
fn sections_nest_and_keep_their_levels() {
    let outcome =
        parse("= Title\n\n== Overview\n\nOverview body.\n\n=== Details\n\nDetail body.\n");

    let Block::Section(overview) = &outcome.document.body()[0] else {
        panic!("expected a section, got {:?}", outcome.document.body());
    };
    assert_eq!(overview.heading().plain_text(), "Overview");
    assert_eq!(overview.level().get(), 1);

    let nested = overview
        .body()
        .iter()
        .find_map(|block| match block {
            Block::Section(section) => Some(section),
            _ => None,
        })
        .expect("the subsection must nest inside the section");
    assert_eq!(nested.heading().plain_text(), "Details");
    assert_eq!(nested.level().get(), 2);
}

#[test]
fn a_section_can_declare_a_theme() {
    let outcome = parse("= Title\n\n[theme=wide]\n== Appendix\n\nBody.\n");

    let Block::Section(section) = &outcome.document.body()[0] else {
        panic!("expected a section");
    };
    assert_eq!(
        section.theme().map(adocpdf_core::ThemeId::as_str),
        Some("wide")
    );
}

#[test]
fn a_section_without_a_theme_declares_none() {
    let outcome = parse("= Title\n\n== Plain\n\nBody.\n");

    let Block::Section(section) = &outcome.document.body()[0] else {
        panic!("expected a section");
    };
    assert!(section.theme().is_none());
}

#[test]
fn a_malformed_theme_name_is_reported_rather_than_passed_on() {
    let outcome = parse("= Title\n\n[theme=NotKebab]\n== Appendix\n\nBody.\n");

    let Block::Section(section) = &outcome.document.body()[0] else {
        panic!("expected a section");
    };
    assert!(
        section.theme().is_none(),
        "an unusable name must not travel onward as if it were valid"
    );
    assert!(
        outcome
            .skipped
            .iter()
            .any(|skipped| skipped.construct.contains("theme")),
        "the author must be told, got: {:?}",
        outcome.skipped
    );
}

#[test]
fn an_unsupported_construct_is_skipped_rather_than_fatal() {
    // A table, not a list: lists became supported, so the example moved.
    //
    // The cells are deliberately absent, and that is the requirement rather
    // than an accident of the example moving. An unsupported *inline*
    // construct keeps its text — see `the_text_an_unsupported_construct_carried
    // _is_kept` — because it sits inside a sentence that would otherwise lose a
    // phrase. A block does not: `one` and `two` poured into the paragraph
    // stream would read as prose the author never wrote, in an order they never
    // chose, with nothing left to say it had been a table.
    let outcome = parse("= Title\n\nBefore.\n\n|===\n| one | two\n|===\n\nAfter.\n");

    assert!(
        !outcome.skipped.is_empty(),
        "a table is not supported yet and must be reported"
    );
    assert_eq!(
        paragraphs(outcome.document.body()),
        ["Before.", "After."],
        "the rest of the document must still render, and the cells must not be \
         re-flowed into it"
    );
}

#[test]
fn a_skipped_construct_reports_where_it_was() {
    let outcome = parse("= Title\n\nBefore.\n\n|===\n| a | b\n|===\n");

    let skipped = outcome
        .skipped
        .first()
        .expect("the table must be reported as skipped");

    assert!(
        skipped.location.line > 1,
        "the location must point into the source, got {:?}",
        skipped.location
    );
}

#[test]
fn a_role_written_without_its_dot_is_reported_and_its_text_kept() {
    let outcome = parse("Lead [warning]^x^ end.\n");

    assert_eq!(paragraphs(outcome.document.body()), ["Lead x end."]);
    assert_eq!(
        outcome
            .skipped
            .iter()
            .map(|skipped| skipped.construct.as_str())
            .collect::<Vec<_>>(),
        [r#"role "warning""#]
    );
}

#[test]
fn an_id_on_a_span_is_reported_and_its_text_kept() {
    let outcome = parse("Lead [#here]#x# end.\n");

    assert_eq!(paragraphs(outcome.document.body()), ["Lead x end."]);
    assert_eq!(
        outcome
            .skipped
            .iter()
            .map(|skipped| skipped.construct.as_str())
            .collect::<Vec<_>>(),
        [r#"id "here""#]
    );
}

#[test]
fn a_document_using_only_supported_constructs_skips_nothing() {
    let outcome = parse("= Title\n\nBody.\n\n== Section\n\nMore body.\n");

    assert!(
        outcome.skipped.is_empty(),
        "nothing here is unsupported, got: {:?}",
        outcome.skipped
    );
}

#[test]
fn parsing_the_same_source_twice_gives_the_same_document() {
    let source = "= Title\n\nBody.\n\n== Section\n\nMore.\n";

    assert_eq!(
        parse(source).document,
        parse(source).document,
        "parsing must be reproducible for output to be byte-identical"
    );
}

#[test]
fn an_include_directive_does_not_read_the_file() {
    // Safe mode is the reason: a document must not be able to widen its own
    // access. The include must not appear as resolved content.
    let outcome = parse("= Title\n\ninclude::/etc/passwd[]\n");

    let text = paragraphs(outcome.document.body()).join("\n");
    assert!(
        !text.contains("root:"),
        "no file content may leak into the document, got: {text}"
    );
}

#[test]
fn input_that_looks_malformed_still_produces_a_document() {
    // AsciiDoc has no parse errors: every byte sequence is a valid document,
    // and the upstream parser is total. This is a property of the language, not
    // a gap in the adapter — see the note in the change's design.
    let outcome = AsciidocParser::new()
        .parse(
            "=== \n\n[[[\n\n****\nunclosed\n",
            "broken.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("parsing must return a document rather than an error");

    assert!(
        outcome.document.title().is_none(),
        "the mangled heading is not a document title"
    );
}

// Inline structure, which the adapter used to discard by taking the source
// span for paragraphs and rendered HTML for headings.

use adocpdf_core::document::{InlineNode, InlineStyle, InlineText};

/// The styles applied anywhere within a run of inline content.
fn styles_in(text: &InlineText) -> Vec<InlineStyle> {
    fn walk(nodes: &[InlineNode], found: &mut Vec<InlineStyle>) {
        for node in nodes {
            if let InlineNode::Styled { style, children } = node {
                found.push(*style);
                walk(children, found);
            }
        }
    }
    let mut found = Vec::new();
    walk(text.nodes(), &mut found);
    found
}

#[test]
fn a_bold_word_in_a_paragraph_becomes_a_styled_span() {
    let outcome = parse("A bold *word* here.\n");
    let Block::Paragraph(paragraph) = &outcome.document.body()[0] else {
        panic!("expected a paragraph");
    };

    assert_eq!(paragraph.text().plain_text(), "A bold word here.");
    assert_eq!(styles_in(paragraph.text()), [InlineStyle::Strong]);
}

#[test]
fn a_formatted_document_title_carries_its_formatting_and_no_markup() {
    // The defect this change exists to correct: `doctitle()` returns rendered
    // output, so with the built-in HTML renderer this title reached the page
    // as `<strong>Bold</strong> Title`.
    let outcome = parse("= *Bold* Title\n\nBody.\n");
    let title = outcome
        .document
        .title()
        .expect("the document has a title")
        .whole();

    assert_eq!(title.plain_text(), "Bold Title");
    assert_eq!(styles_in(title), [InlineStyle::Strong]);
    assert!(
        !title.plain_text().contains('<'),
        "no markup may reach the title, got {:?}",
        title.plain_text()
    );
}

#[test]
fn a_heading_and_a_paragraph_agree_on_the_same_inline_source() {
    // The two paths used to disagree: one took the source span, the other took
    // rendered HTML. Given the same inline source they must now produce the
    // same structure.
    let outcome = parse("== A *bold* heading\n\nA *bold* heading\n");
    let Block::Section(section) = &outcome.document.body()[0] else {
        panic!("expected a section");
    };
    let Block::Paragraph(paragraph) = &section.body()[0] else {
        panic!("expected a paragraph inside the section");
    };

    assert_eq!(section.heading().nodes(), paragraph.text().nodes());
}

#[test]
fn every_style_survives_the_adapter() {
    for (source, expected) in [
        ("*a*", InlineStyle::Strong),
        ("_a_", InlineStyle::Emphasis),
        ("`a`", InlineStyle::Monospace),
        ("^a^", InlineStyle::Superscript),
        ("~a~", InlineStyle::Subscript),
        ("#a#", InlineStyle::Highlight),
    ] {
        let outcome = parse(&format!("text {source} text\n"));
        let Block::Paragraph(paragraph) = &outcome.document.body()[0] else {
            panic!("expected a paragraph for {source}");
        };

        assert_eq!(styles_in(paragraph.text()), [expected], "for {source}");
    }
}

#[test]
fn an_attribute_reference_resolves_in_body_text() {
    let outcome = parse(":product: adocpdf\n\nBuilt with {product}.\n");

    assert_eq!(paragraphs(outcome.document.body()), ["Built with adocpdf."]);
}

#[test]
fn unsupported_inline_constructs_are_reported_with_their_block() {
    let outcome = parse(
        "See https://example.com[the site] and image:x.png[a picture].\n\n\
         Then a footnote:[note] on the second paragraph.\n",
    );

    let reported: Vec<&str> = outcome
        .skipped
        .iter()
        .map(|skip| skip.construct.as_str())
        .collect();
    assert_eq!(reported, ["link", "inline image", "footnote"]);

    // Each is attributed to the block it sat in, which is the finest
    // granularity the upstream API allows.
    assert_eq!(outcome.skipped[0].location.line, 1);
    assert_eq!(outcome.skipped[1].location.line, 1);
    assert_eq!(outcome.skipped[2].location.line, 3);
}

#[test]
fn no_markup_from_an_unsupported_construct_reaches_the_text() {
    let outcome = parse(
        ":experimental:\n\nA https://example.com[link], an image:x.png[image], \
         a footnote:[note], a kbd:[Ctrl+C] and a <<ref,cross-reference>>.\n",
    );

    for paragraph in paragraphs(outcome.document.body()) {
        assert!(
            !paragraph.contains('<') && !paragraph.contains("href"),
            "markup reached the page: {paragraph:?}"
        );
    }
}

#[test]
fn the_text_an_unsupported_construct_carried_is_kept() {
    let outcome = parse("See https://example.com[the site].\n");

    assert_eq!(paragraphs(outcome.document.body()), ["See the site."]);
}

#[test]
fn an_undefined_attribute_reference_is_reported_and_left_as_written() {
    let outcome = parse("Built with {nowhere-defined}.\n");

    assert_eq!(
        paragraphs(outcome.document.body()),
        ["Built with {nowhere-defined}."],
        "the reference stays as the author wrote it rather than becoming empty text"
    );

    let reported: Vec<&str> = outcome
        .skipped
        .iter()
        .map(|skip| skip.construct.as_str())
        .collect();
    assert_eq!(reported.len(), 1, "expected one report, got {reported:?}");
    assert!(
        reported[0].contains("nowhere-defined"),
        "the report must name the attribute, got {reported:?}"
    );
}

#[test]
fn a_defined_attribute_is_substituted_and_not_reported() {
    let outcome = parse(":product: adocpdf\n\nBuilt with {product}.\n");

    assert_eq!(paragraphs(outcome.document.body()), ["Built with adocpdf."]);
    assert!(
        outcome.skipped.is_empty(),
        "a resolved reference is not a skipped construct, got {:?}",
        outcome.skipped
    );
}

#[test]
fn a_passthrough_naming_its_substitutions_is_reported_where_it_sits() {
    let outcome = parse("Opening words.\n\nA pass:q[*bold* <b>tag</b>] here.\n");

    assert_eq!(
        paragraphs(outcome.document.body()),
        ["Opening words.", "A *bold* <b>tag</b> here."],
        "the author's own text, with no span and no markup"
    );
    let reported: Vec<_> = outcome
        .skipped
        .iter()
        .map(|skipped| (skipped.construct.as_str(), skipped.location.line))
        .collect();
    assert_eq!(reported, [("passthrough with substitutions", 3)]);
}

#[test]
fn a_plain_passthrough_renders_literally_and_reports_nothing() {
    for source in ["A pass:[*x*] here.\n", "A +++*x*+++ here.\n"] {
        let outcome = parse(source);

        assert_eq!(paragraphs(outcome.document.body()), ["A *x* here."]);
        assert!(
            outcome.skipped.is_empty(),
            "for {source:?}: {:?}",
            outcome.skipped
        );
    }
}

#[test]
fn a_passthrough_cannot_smuggle_in_an_image() {
    // Even with the macros substitution named, the bracket text is kept as the
    // author typed it: the passthrough is reported, not run, so no image is
    // recognised and nothing names a file to read.
    for source in [
        "A pass:q[image:/etc/passwd[]] here.\n",
        "A pass:q,m[image:/etc/passwd[]] here.\n",
    ] {
        let outcome = parse(source);

        assert_eq!(
            paragraphs(outcome.document.body()),
            ["A image:/etc/passwd[] here."],
            "for {source:?}"
        );
        assert!(
            outcome
                .skipped
                .iter()
                .all(|skipped| skipped.construct == "passthrough with substitutions"),
            "no image construct may be reported for {source:?}: {:?}",
            outcome.skipped
        );
    }
}

#[test]
fn a_title_set_by_the_doctitle_attribute_is_the_document_title() {
    // Upstream builds no inline tree for a title that comes from the
    // attribute, only text, so this is the path that falls back to it.
    for (source, title) in [
        (":doctitle: Attr Title\n\nBody.\n", "Attr Title"),
        ("= Line Title\n:doctitle: Override\n\nBody.\n", "Override"),
        (":doctitle: Tom & Jerry <x>\n\nBody.\n", "Tom & Jerry <x>"),
    ] {
        let outcome = parse(source);

        assert_eq!(
            outcome
                .document
                .title()
                .map(|title| title.whole().plain_text()),
            Some(title.to_owned()),
            "for {source:?}"
        );
        assert!(
            outcome.skipped.is_empty(),
            "for {source:?}: {:?}",
            outcome.skipped
        );
    }
}

#[test]
fn a_title_line_keeps_its_formatting() {
    let outcome = parse("= *Bold* Title\n\nBody.\n");

    assert_eq!(
        outcome.document.title().map(|title| title.whole().nodes()),
        Some(
            [
                InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("Bold")]),
                InlineNode::text(" Title"),
            ]
            .as_slice()
        )
    );
}

/// The attribution and citation title of a document's first block.
fn credits(source: &str) -> (Option<String>, Option<String>) {
    let outcome = parse(source);
    let Some(Block::Quotation(quotation)) = outcome.document.body().first() else {
        panic!("expected a quotation from {source:?}");
    };
    (
        quotation.attribution().map(InlineText::plain_text),
        quotation.citation().map(InlineText::plain_text),
    )
}

#[test]
fn a_reference_in_an_attribution_and_a_citation_is_the_character_it_names() {
    for source in [
        "\"Body.\"\n-- Ann &#167; Bob, A &amp; B",
        "[quote, 'Ann &#167; Bob', 'A &amp; B']\n____\nBody.\n____",
        "[quote, Ann &#167; Bob, A &amp; B]\n____\nBody.\n____",
        "[verse, Ann &#167; Bob, A &amp; B]\n____\nBody.\n____",
    ] {
        assert_eq!(
            credits(source),
            (Some("Ann \u{a7} Bob".to_owned()), Some("A & B".to_owned())),
            "for {source:?}"
        );
    }
}

#[test]
fn a_reference_in_a_title_set_by_an_attribute_is_the_character_it_names() {
    let outcome = parse(":doctitle: Ann &#167; Bob\n\nText.\n");

    assert_eq!(
        outcome
            .document
            .title()
            .map(|title| title.whole().plain_text()),
        Some("Ann \u{a7} Bob".to_owned())
    );
}

#[test]
fn an_escaped_reference_is_literal_in_a_paragraph_and_in_an_attribution() {
    // The attribution is read from its tree, as the paragraph is, so an escape
    // works in both. On asciidoc-parser 0.31.3, which had no tree for it, the
    // attribution printed the character.
    for written in [r"\&#167;", "+&#167;+", "+++&#167;+++"] {
        assert_eq!(
            paragraphs(parse(&format!("Ann {written} Bob\n")).document.body()),
            ["Ann &#167; Bob"],
            "for {written:?}"
        );
        assert_eq!(
            credits(&format!("\"Body.\"\n-- Ann {written} Bob")).0,
            Some("Ann &#167; Bob".to_owned()),
            "for {written:?}"
        );
    }
    assert_eq!(
        credits("[quote, 'Ann \\&#167; Bob']\n____\nBody.\n____").0,
        Some("Ann &#167; Bob".to_owned()),
        "in a single-quoted value"
    );
}

#[test]
fn a_bibliography_entry_shows_its_label_once() {
    let outcome = parse("[bibliography]\n* [[[ann]]] Ann Smith\n* [[[bob,2]]] Bob\n");
    let Some(Block::List(list)) = outcome.document.body().first() else {
        panic!("expected a list");
    };

    let entries: Vec<String> = list
        .items()
        .iter()
        .flat_map(|item| paragraphs(item.body()))
        .collect();
    assert_eq!(entries, ["[ann] Ann Smith", "[2] Bob"]);

    let reported: Vec<&str> = outcome
        .skipped
        .iter()
        .map(|skip| skip.construct.as_str())
        .collect();
    assert!(
        reported.contains(&"anchor \"ann\"") && reported.contains(&"anchor \"bob\""),
        "got {reported:?}"
    );
}

#[test]
fn an_anchor_in_an_attribution_shows_nothing_and_is_reported() {
    let outcome = parse("\"Body.\"\n-- [[ann]]Ann\n");

    assert_eq!(
        credits("\"Body.\"\n-- [[ann]]Ann\n").0,
        Some("Ann".to_owned())
    );
    let reported: Vec<&str> = outcome
        .skipped
        .iter()
        .map(|skip| skip.construct.as_str())
        .collect();
    assert_eq!(reported, ["anchor \"ann\""]);
}

/// The text of a document's first block, whatever kind it is.
fn first_text(source: &str) -> String {
    match parse(source).document.body().first() {
        Some(Block::Paragraph(paragraph)) => paragraph.text().plain_text(),
        Some(Block::Verbatim(verbatim)) => verbatim.content().to_owned(),
        Some(Block::Quotation(quotation)) => paragraphs(quotation.body()).concat(),
        other => panic!("unexpected first block {other:?} from {source:?}"),
    }
}

#[test]
fn a_block_without_replacements_keeps_its_documents_references_literal() {
    // What Asciidoctor PDF prints for each. `{co}` is the document's own value,
    // which only the replacements substitution turns into a reference; `{cpp}`
    // is predefined, and is always one.
    for (subs, seen) in [
        ("subs=attributes", "&#167;|C++|\u{a7}"),
        ("subs=\"specialchars,attributes\"", "&#167;|C++|&#167;"),
        ("subs=\"attributes,replacements\"", "\u{a7}|C++|\u{a7}"),
        ("subs=normal", "\u{a7}|C++|\u{a7}"),
    ] {
        let content = "{co}|{cpp}|&#167;";
        for source in [
            format!("[{subs}]\n----\n{content}\n----\n"),
            format!("[{subs}]\n....\n{content}\n....\n"),
            format!("[{subs}]\n{content}\n"),
            format!("[{subs}]\n[verse]\n{content}\n"),
        ] {
            assert_eq!(
                first_text(&format!(":co: &#167;\n\n{source}")),
                seen,
                "for {source:?}"
            );
        }
    }
}

#[test]
fn an_indented_block_without_replacements_is_left_as_written() {
    // The parser says where each attribute was, except in a block it took an
    // indent off. `{co}` is right there; `{cpp}` should read `C++`, and stays
    // a code because it cannot be told from `{co}`.
    assert_eq!(
        first_text(":co: &#167;\n\n[subs=attributes]\n {co}|{cpp}\n"),
        "&#167;|C&#43;&#43;"
    );
    assert_eq!(
        first_text(":co: &#167;\n\n[subs=normal]\n {co}|{cpp}\n"),
        "\u{a7}|C++"
    );
}

#[test]
fn a_paragraph_that_removes_replacements_keeps_its_documents_references_literal() {
    assert_eq!(
        first_text(":co: &#167;\n\n[subs=-replacements]\n{co}|{cpp}\n"),
        "&#167;|C++"
    );
    assert_eq!(
        first_text(":co: &#167;\n\n[subs=-macros]\n{co}|{cpp}\n"),
        "\u{a7}|C++"
    );
}

#[test]
fn an_ordinary_listing_shows_references_as_written() {
    for source in [
        "----\n{co}|{cpp}|&#167;\n----\n",
        "....\n{co}|{cpp}|&#167;\n....\n",
        " {co}|{cpp}|&#167;\n",
    ] {
        assert_eq!(
            first_text(&format!(":co: &#167;\n\n{source}")),
            "{co}|{cpp}|&#167;",
            "for {source:?}"
        );
    }
}

#[test]
fn an_attribute_reference_gives_its_character_wherever_text_is_read() {
    // `{co}` is the document's own and `{rsquo}` is predefined.
    for (place, source) in [
        ("a paragraph", "X{co}{rsquo}Y"),
        ("a section heading", "== X{co}{rsquo}Y"),
        ("a block title", ".X{co}{rsquo}Y\nBody."),
        ("a listing's title", ".X{co}{rsquo}Y\n----\nbody\n----"),
        ("a list item", "* X{co}{rsquo}Y"),
        ("a nested list item", ". One\n.. X{co}{rsquo}Y"),
        ("a term", "X{co}{rsquo}Y:: Description."),
        ("a description", "Term:: X{co}{rsquo}Y"),
        ("a quotation", "____\nX{co}{rsquo}Y\n____"),
        ("a verse", "[verse]\nX{co}{rsquo}Y"),
        ("an attribution", "\"Body.\"\n-- X{co}{rsquo}Y"),
        ("a citation", "\"Body.\"\n-- Ann, X{co}{rsquo}Y"),
        ("an admonition", "NOTE: X{co}{rsquo}Y"),
        ("an admonition block", "[NOTE]\n====\nX{co}{rsquo}Y\n===="),
        ("a link's text", "https://example.com[X{co}{rsquo}Y]"),
        ("a bold span", "*X{co}{rsquo}Y*"),
        ("an italic span", "_X{co}{rsquo}Y_"),
        ("a monospace span", "`X{co}{rsquo}Y`"),
        ("nested spans", "`*_X{co}{rsquo}Y_*`"),
        ("an image's text", "image:a.png[X{co}{rsquo}Y]"),
    ] {
        let outcome = parse(&format!(":co: &#167;\n\n{source}\n"));
        let document = format!("{:?}", outcome.document);

        assert!(
            document.contains("\"X\u{a7}\u{2019}Y\""),
            "in {place}, got {document}"
        );
    }
}

#[test]
fn an_attribute_reference_gives_its_character_in_the_document_title() {
    let outcome = parse(":co: &#167;\n= X{co}{rsquo}Y\n\nBody.\n");

    assert_eq!(
        outcome
            .document
            .title()
            .map(|title| title.whole().plain_text()),
        Some("X\u{a7}\u{2019}Y".to_owned())
    );
}

#[test]
fn a_counter_in_a_block_attribute_line_advances_once_for_the_block_and_its_text() {
    // An approved difference: Asciidoctor PDF gives the anchors req-1 and
    // req-2 too, but prints "Requirement 1" twice.
    // `$` and `@` stand for the counter and the reference, which would read
    // as formatting arguments if they were written out here.
    let source = "[#req-$]\nRequirement @: log in.\n\n[#req-$]\nRequirement @: log out.\n"
        .replace('$', "{counter:req}")
        .replace('@', "{req}");
    let outcome = parse(&source);

    assert_eq!(
        paragraphs(outcome.document.body()),
        ["Requirement 1: log in.", "Requirement 2: log out."]
    );
    let ids: Vec<&str> = outcome
        .skipped
        .iter()
        .map(|skip| skip.construct.as_str())
        .filter(|construct| construct.starts_with("id "))
        .collect();
    assert_eq!(ids, ["id \"req-1\"", "id \"req-2\""]);
}

#[test]
fn a_listing_keeps_the_line_a_concealed_index_term_left_blank() {
    // Asciidoctor PDF strips blank lines at a listing's ends before the
    // index term is converted, so the line the term stood on stays, empty,
    // at the top of the box.
    assert_eq!(
        first_text("[subs=+macros]\n----\n(((term)))\ncode\n----\n"),
        "\ncode"
    );
}

#[test]
fn a_verbatim_paragraph_drops_lines_left_blank_at_its_ends() {
    // Asciidoctor trims a verbatim block's blank ends after substitution,
    // paragraphs included.
    for style in ["source", "listing", "literal"] {
        assert_eq!(
            first_text(&format!(
                "[{style},subs=+attributes]\n{{empty}}\ncode\n{{empty}}\n"
            )),
            "code",
            "{style}"
        );
    }
}

#[test]
fn an_indented_literal_paragraph_drops_lines_left_blank_at_its_ends() {
    assert_eq!(
        first_text("[subs=+attributes]\n {empty}\n code\n {empty}\n"),
        "code"
    );
}

#[test]
fn an_empty_passthrough_leaves_no_line_at_a_verbatim_blocks_ends() {
    // Asciidoctor restores passthroughs before it looks for blank lines, so
    // one that passes nothing through leaves its line blank, and the line
    // goes.
    for pass in ["pass:[]", "pass:q[]", "++++++", "+++ +++"] {
        for source in [
            format!("[subs=+macros]\n----\n{pass}\ncode\n{pass}\n----\n"),
            format!("[listing,subs=+macros]\n{pass}\ncode\n{pass}\n"),
            format!("[subs=+macros]\n {pass}\n code\n {pass}\n"),
        ] {
            assert_eq!(first_text(&source), "code", "{source:?}");
        }
    }
}

#[test]
fn a_line_a_substitution_leaves_blank_goes_from_a_listings_ends() {
    for line in ["{empty}", "{sp}", "{counter2:x}"] {
        let source = format!("[subs=+attributes]\n----\n{line}\ncode\n{line}\n----\n");
        assert_eq!(first_text(&source), "code", "{source:?}");
    }
}

#[test]
fn a_verbatim_block_keeps_the_line_an_index_term_or_anchor_held_at_either_end() {
    // Asciidoctor looks for blank lines while an index term or an anchor is
    // still a tag, so the line it stood on is not blank and stays, empty, in
    // the box.
    for held in ["(((term)))", "indexterm:[term]", "[[x]]", "anchor:x[]"] {
        let first = format!("[subs=+macros]\n----\n{held}\ncode\n----\n");
        assert_eq!(first_text(&first), "\ncode", "{first:?}");
        let last = format!("[subs=+macros]\n----\ncode\n{held}\n----\n");
        assert_eq!(first_text(&last), "code\n", "{last:?}");
        let indented = format!("[subs=+macros]\n {held}\n code\n");
        assert_eq!(first_text(&indented), "\ncode", "{indented:?}");
    }
}

#[test]
fn a_listing_whose_only_line_held_an_index_term_or_anchor_holds_that_line() {
    // Its content is empty, as an empty listing's is, but the line is kept,
    // and Asciidoctor PDF draws it.
    let verbatim = |source: &str| match parse(source).document.body().first() {
        Some(Block::Verbatim(verbatim)) => verbatim.clone(),
        other => panic!("unexpected first block {other:?} from {source:?}"),
    };
    for held in ["(((term)))", "[[x]]"] {
        for source in [
            format!("[subs=+macros]\n----\n{held}\n----\n"),
            format!("[subs=+macros]\n {held}\n"),
        ] {
            let held = verbatim(&source);
            assert_eq!(held.content(), "", "{source:?}");
            assert!(!held.is_empty(), "{source:?}");
        }
    }
    assert!(verbatim("----\n----\n").is_empty());
    assert!(verbatim("[subs=+attributes]\n----\n{empty}\n----\n").is_empty());
}

#[test]
fn trimming_stops_at_the_first_line_an_index_term_holds() {
    assert_eq!(
        first_text("[subs=\"+attributes,+macros\"]\n----\n{empty}\n(((t)))\n{empty}\ncode\n----\n"),
        "\n\ncode"
    );
}

#[test]
fn a_line_showing_a_footnote_or_a_visible_index_term_is_not_blank() {
    for (shown, text) in [("footnote:[n]", "[1]"), ("indexterm2:[t]", "t")] {
        let source = format!("[subs=+macros]\n----\n{shown}\ncode\n----\n");
        assert_eq!(first_text(&source), format!("{text}\ncode"), "{source:?}");
    }
}

#[test]
fn a_line_holding_only_a_no_break_space_stays_at_a_verbatim_blocks_ends() {
    // Asciidoctor reads a line as blank with Ruby's `rstrip`, which takes
    // ASCII whitespace only.
    assert_eq!(
        first_text("[subs=+attributes]\n----\n{nbsp}\ncode\n{nbsp}\n----\n"),
        "\u{a0}\ncode\n\u{a0}"
    );
}

#[test]
fn a_listing_full_of_anchors_or_index_terms_is_mapped_in_moments() {
    // Each one notes the line it stood on, and finding that line must not
    // mean reading back over every line before it.
    for held in ["[[a]]", "(((t)))"] {
        let source = format!(
            "[subs=+macros]\n----\n{}----\n",
            format!("{held}\n").repeat(20_000)
        );
        let started = std::time::Instant::now();
        let text = first_text(&source);
        let elapsed = started.elapsed();
        assert_eq!(text, "\n".repeat(19_999), "{held}");
        assert!(elapsed.as_secs() < 2, "{held}: {elapsed:?}");
    }
}
