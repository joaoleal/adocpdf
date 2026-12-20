//! The document is converted for PDF, as Asciidoctor PDF converts it.
//!
//! Every expectation was read from Asciidoctor PDF 2.3.24 in the pinned
//! container, from a document printing the attributes and their conditions.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fmt::Write as _;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::Block;
use adocpdf_domain::ports::{Date, DocumentParser};

/// The text of every paragraph of `source`, in order.
fn printed(source: &str) -> Vec<String> {
    let outcome = AsciidocParser::new()
        .parse(
            source,
            "doc.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses");
    let mut found = Vec::new();
    collect(outcome.document.body(), &mut found);
    found
}

fn collect(blocks: &[Block], found: &mut Vec<String>) {
    for block in blocks {
        match block {
            Block::Paragraph(paragraph) => found.push(paragraph.text().plain_text()),
            Block::Section(section) => collect(section.body(), found),
            _ => {}
        }
    }
}

/// A paragraph naming each of `names` for which `ifdef` keeps it.
fn conditions(names: &[&str]) -> String {
    let mut text = String::new();
    for name in names {
        writeln!(text, "ifdef::{name}[{name}]\n").unwrap();
    }
    text
}

#[test]
fn text_kept_for_print_is_printed_and_text_for_html_is_not() {
    let source = format!(
        "= Doc\n\n{}",
        conditions(&[
            "backend-pdf",
            "backend-html5",
            "filetype-pdf",
            "basebackend-html"
        ])
    );

    assert_eq!(
        printed(&source),
        ["backend-pdf", "filetype-pdf", "basebackend-html"]
    );
}

#[test]
fn the_values_read_back_as_asciidoctor_pdf_gives_them() {
    let source = "= Doc\n\n{backend} {outfilesuffix} {filetype} {htmlsyntax}\n";

    assert_eq!(printed(source), ["pdf .pdf pdf html"]);
}

#[test]
fn a_document_cannot_change_the_backend_or_the_suffix() {
    let source = format!(
        "= Doc\n:backend: html5\n:outfilesuffix: .x\n\n{{backend}} {{outfilesuffix}}\n\n{}",
        conditions(&["backend-pdf", "backend-html5"])
    );

    assert_eq!(printed(&source), ["pdf .pdf", "backend-pdf"]);
}

#[test]
fn a_document_can_unset_a_flag_in_its_header_or_its_body() {
    let in_header = format!(
        "= Doc\n:backend-pdf!:\n\n{}",
        conditions(&["backend-pdf", "filetype-pdf"])
    );
    let in_body = format!(
        "= Doc\n\nfirst\n\n:filetype-pdf!:\n:basebackend-html!:\n\n{}",
        conditions(&["backend-pdf", "filetype-pdf", "basebackend-html"])
    );

    assert_eq!(printed(&in_header), ["filetype-pdf"]);
    assert_eq!(printed(&in_body), ["first", "backend-pdf"]);
}

#[test]
fn the_doctype_joins_the_flags() {
    let names = [
        "backend-pdf-doctype-book",
        "basebackend-html-doctype-book",
        "backend-pdf-doctype-article",
        "basebackend-html-doctype-article",
        "basebackend-pdf",
        "basebackend-pdf-doctype-book",
    ];
    let book = format!("= Doc\n:doctype: book\n\n{}", conditions(&names));
    let article = format!("= Doc\n\n{}", conditions(&names));

    assert_eq!(
        printed(&book),
        ["backend-pdf-doctype-book", "basebackend-html-doctype-book"]
    );
    assert_eq!(
        printed(&article),
        [
            "backend-pdf-doctype-article",
            "basebackend-html-doctype-article"
        ]
    );
}
