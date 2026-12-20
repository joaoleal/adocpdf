//! Which of a document's attribute entries decide what: those of the header,
//! those standing before a heading, or the last one there is.
//!
//! Each was checked by rendering the same source with asciidoctor-pdf 2.3.24.
//! What a heading says in front of its title is settled there when the table of
//! contents is set, if it is one the contents lists: entries further on change
//! only the headings it does not list.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, ContentsDepth, Doctype, InlineText, TableOfContents};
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

fn skipped(source: &str) -> Vec<(String, u32)> {
    parse(source)
        .skipped
        .into_iter()
        .map(|skipped| (skipped.construct, skipped.location.line))
        .collect()
}

/// The contents the document has, wherever it is.
fn contents(source: &str) -> Option<TableOfContents> {
    fn find(blocks: &[Block]) -> Option<TableOfContents> {
        blocks.iter().find_map(|block| match block {
            Block::Contents(contents) => Some(contents.clone()),
            Block::Section(section) => find(section.body()),
            Block::Part(part) => find(part.body()),
            _ => None,
        })
    }
    find(parse(source).document.body())
}

/// Every heading with what is set before it, in document order.
fn headings(source: &str) -> Vec<String> {
    fn collect(blocks: &[Block], found: &mut Vec<String>) {
        for block in blocks {
            let (signifier, number, title, body) = match block {
                Block::Part(part) => (
                    part.signifier(),
                    part.number().map(|number| format!("{number}:")),
                    part.heading(),
                    part.body(),
                ),
                Block::Section(section) => (
                    section.signifier(),
                    section
                        .caption()
                        .map(InlineText::plain_text)
                        .or_else(|| section.number().map(ToString::to_string)),
                    section.heading(),
                    section.body(),
                ),
                _ => continue,
            };
            let words = [
                signifier.map(InlineText::plain_text),
                number,
                Some(title.plain_text()),
            ];
            found.push(words.into_iter().flatten().collect::<Vec<_>>().join(" "));
            collect(body, found);
        }
    }

    let mut found = Vec::new();
    collect(parse(source).document.body(), &mut found);
    found
}

#[test]
fn the_body_cannot_take_the_contents_away_or_move_it() {
    for entry in [":toc!:", ":toc: macro", ":toc: preamble", ":toc2!:"] {
        let source = format!("= T\n:toc:\n\n== A\n\n{entry}\n\n=== B\n");

        assert!(contents(&source).is_some(), "{entry}");
        let name = entry.trim_matches(':').split(['!', ':']).next().unwrap();
        assert_eq!(
            skipped(&source),
            [(format!("attribute {name:?} after the header"), 6)]
        );
    }
}

#[test]
fn the_body_cannot_ask_for_contents() {
    let source = "= T\n\n== A\n\n:toc:\n\n== B\n";

    assert_eq!(contents(source), None);
    assert_eq!(
        skipped(source),
        [(r#"attribute "toc" after the header"#.to_owned(), 5)]
    );
}

#[test]
fn the_body_cannot_change_how_deep_the_contents_goes() {
    let source = "= T\n:toc:\n:toclevels: 3\n\n== A\n\n:toclevels: 1\n\n=== B\n";

    assert_eq!(
        contents(source),
        Some(
            TableOfContents::new(ContentsDepth::new(3).unwrap())
                .with_title(InlineText::new("Table of Contents"))
                .placed_before_body()
        )
    );
    assert_eq!(
        skipped(source),
        [(r#"attribute "toclevels" after the header"#.to_owned(), 7)]
    );
}

#[test]
fn the_contents_is_headed_by_what_the_document_says_last() {
    for entry in [":toc:", ":toc: macro"] {
        let source = format!("= T\n{entry}\n\n== A\n\ntoc::[]\n\n:toc-title: Late\n\n== B\n");
        let contents = contents(&source).unwrap();

        assert_eq!(contents.title(), Some(&InlineText::new("Late")), "{entry}");
    }
    let source = "= T\n:toc:\n\n== A\n\n:toc-title!:\n\n== B\n";
    assert_eq!(contents(source).unwrap().title(), None);
}

#[test]
fn the_body_cannot_change_the_doctype() {
    let source = "= T\n:doctype: book\n\n= P\n\n:doctype: article\n\n== A\n";
    let outcome = parse(source);

    assert_eq!(outcome.document.doctype(), Doctype::Book);
    assert!(matches!(outcome.document.body()[0], Block::Part(_)));
    assert_eq!(
        skipped(source),
        [(r#"attribute "doctype" after the header"#.to_owned(), 6)]
    );
}

#[test]
fn the_body_cannot_change_the_revision() {
    let source =
        "= T\nAnn\nv1, May\n\n:revnumber: 2\n:revremark: late\n:version-label: V\n\nBody.\n";
    let document = parse(source).document;
    let revision = document.revision();

    assert_eq!(revision.number(), Some(&InlineText::new("1")));
    assert_eq!(revision.date(), Some(&InlineText::new("May")));
    assert_eq!(revision.remark(), None);
    assert_eq!(revision.label(), Some(&InlineText::new("Version")));
}

#[test]
fn the_later_of_a_revision_line_and_an_entry_is_the_one_that_counts() {
    let number = |source: &str| {
        let document = parse(source).document;
        document.revision().number().map(InlineText::plain_text)
    };

    assert_eq!(
        number("= T\nAnn\nv1\n:revnumber: 2\n\nBody.\n").as_deref(),
        Some("2")
    );
    assert_eq!(
        number(":revnumber: 2\n= T\nAnn\nv1\n\nBody.\n").as_deref(),
        Some("1")
    );
}

#[test]
fn part_numbers_and_signifiers_are_what_holds_at_each_heading() {
    assert_eq!(
        headings(
            "= T\n:doctype: book\n:sectnums:\n:partnums:\n\n= P\n\n== A\n\n\
             :partnums!:\n:chapter-signifier: Kap\n:appendix-caption: Annex\n\n= Q\n\n== B\n\n\
             [appendix]\n== C\n\n:partnums:\n:part-signifier: Teil\n\n= R\n"
        ),
        [
            "Part I: P",
            "Chapter 1. A",
            "Q",
            "Kap 2. B",
            "Annex A: C",
            "Teil II: R"
        ]
    );
}

#[test]
fn the_contents_settles_what_the_headings_it_lists_say() {
    let chapters = "== A\n\n:chapter-signifier: Kap\n\n== B\n\n";
    let book =
        |entries: &str, body: &str| format!("= T\n:doctype: book\n:sectnums:\n{entries}\n{body}");

    assert_eq!(
        headings(&book(":toc:\n", chapters)),
        ["Chapter 1. A", "Chapter 2. B"]
    );
    let macros = format!("{chapters}toc::[]\n\n:chapter-signifier: Cap\n\n== C\n");
    assert_eq!(
        headings(&book(":toc: macro\n", &macros)),
        ["Chapter 1. A", "Kap 2. B", "Kap 3. C"]
    );
    // A contents of parts alone has no say in the chapters.
    let parts = format!("= P\n\n{chapters}:part-signifier: Teil\n\n= Q\n\n== C\n");
    assert_eq!(
        headings(&book(":partnums:\n:toc:\n:toclevels: 0\n", &parts)),
        [
            "Part I: P",
            "Chapter 1. A",
            "Kap 2. B",
            "Part II: Q",
            "Kap 3. C"
        ]
    );
}

#[test]
fn a_name_is_the_same_however_it_is_cased() {
    let source = "= T\n:Toc: macro\n:TocLevels: 1\n:SectNums: all\n\n\
                  [glossary]\n== A\n\ntoc::[]\n\n:SectNums!:\n\n== B\n";

    assert_eq!(headings(source), ["1. A", "B"]);
    assert_eq!(
        contents(source).unwrap().depth(),
        ContentsDepth::new(1).unwrap()
    );
    assert_eq!(skipped(source), []);
    assert_eq!(
        skipped("= T\n\n== A\n\n:Toc: macro\n"),
        [(r#"attribute "toc" after the header"#.to_owned(), 5)]
    );
}

#[test]
fn contents_attributes_place_it_as_the_language_says() {
    let at_the_top = |source: &str| matches!(parse(source).document.body()[0], Block::Contents(_));
    let body = "\nWords.\n\n== A\n\ntoc::[]\n";

    for header in [
        ":toc: left",
        ":toc2:",
        ":toc:\n:toc-position: right",
        ":toc: macro\n:toc-placement: auto\n:toc-position: top",
    ] {
        assert!(at_the_top(&format!("= T\n{header}\n{body}")), "{header}");
    }
    for header in [
        ":toc: macro",
        ":toc:\n:toc-placement: macro",
        ":toc:\n:toc-placement!:",
        ":toc:\n:toc-placement: preamble",
    ] {
        assert!(!at_the_top(&format!("= T\n{header}\n{body}")), "{header}");
        assert!(
            contents(&format!("= T\n{header}\n\n== A\n\ntoc::[]\n")).is_some()
                || header.ends_with("preamble"),
            "{header}"
        );
    }
}

#[test]
fn a_depth_that_is_no_number_is_one() {
    let depth = |value: &str| {
        contents(&format!("= T\n:toc:\n:toclevels:{value}\n\n== A\n"))
            .unwrap()
            .depth()
    };

    for (value, expected) in [
        (" abc", 1),
        ("", 1),
        (" -3", 1),
        (" 2x", 2),
        (" 3", 3),
        (" 9", 5),
    ] {
        assert_eq!(
            depth(value),
            ContentsDepth::new(expected).unwrap(),
            "{value:?}"
        );
    }
}

#[test]
fn a_book_whose_only_top_section_is_an_appendix_lists_it() {
    let source = "= T\n:doctype: book\n:toc:\n:toclevels: 0\n\n[appendix]\n= X\n\n== next\n";

    assert_eq!(
        contents(source).unwrap().depth(),
        ContentsDepth::new(1).unwrap(),
        "there is no part to list alone"
    );
}

#[test]
fn appendix_letters_go_on_from_the_last_one_issued() {
    assert_eq!(
        headings(
            "= T\n:doctype: book\n:appendix-number: C\n\n[appendix]\n== X\n\n= P\n\n== a\n\n\
             [appendix]\n= Y\n\n[appendix]\n== Z\n"
        ),
        ["Appendix D: X", "P", "a", "Appendix E: Y", "Appendix F: Z"]
    );
    assert_eq!(
        headings("= T\n:doctype: book\n:appendix-number: C\n\n[appendix]\n= Y\n"),
        ["Appendix D: Y"],
        "an appendix the parser does not see first"
    );
}

#[test]
fn the_date_of_the_document_is_the_one_given_for_the_render() {
    // Asciidoctor prints when the source file was last changed. Nothing of the
    // file but its text reaches the page here.
    let body = parse("{docdate}, {doctime}, {docdatetime}, {docyear}\n").document;
    let Some(Block::Paragraph(paragraph)) = body.body().first() else {
        panic!("not a paragraph: {body:?}");
    };

    assert_eq!(
        paragraph.text().plain_text(),
        "2026-08-16, 00:00:00 UTC, 2026-08-16 00:00:00 UTC, 2026"
    );
}

#[test]
fn an_attribute_in_an_attribution_prints_the_character_it_names() {
    // Asciidoctor prints `&#167;`, the code the entry was written with.
    for name in ["Ann {co}", "\"Ann {co}\""] {
        let source = format!(":co: &#167;\n\n[quote, {name}]\na\n");
        let document = parse(&source).document;
        let [Block::Quotation(quotation)] = document.body() else {
            panic!("not a quotation: {document:?}");
        };
        let attribution = quotation.attribution().map(InlineText::plain_text);
        assert_eq!(attribution.as_deref(), Some("Ann \u{a7}"), "{name}");
    }
}

#[test]
fn an_escape_inside_a_passthrough_in_an_entry_is_not_printed() {
    // Asciidoctor prints the backslash and the character.
    let document = parse(":x: pass:[\\&#167;]\n\n{x}\n").document;
    let [Block::Paragraph(paragraph)] = document.body() else {
        panic!("not a paragraph: {document:?}");
    };
    assert_eq!(paragraph.text().plain_text(), "&#167;");
}
