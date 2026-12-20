//! What the doctype makes of a document: its parts, its signifiers, and what
//! is reported when the doctype is not one this renderer sets.
//!
//! Every expected heading was checked against `Section#numbered_title(formal:
//! true)` in asciidoctor-pdf 2.3.28.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, Doctype, InlineText};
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

/// A book with `attributes` in its header, and `body` after it.
fn book(attributes: &str, body: &str) -> String {
    format!("= T\n:doctype: book\n{attributes}\n{body}")
}

/// Every part and section heading, indented by how deeply it is nested, a part
/// marked as one.
fn headings(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    collect(parse(source).document.body(), 0, &mut found);
    found
}

fn collect(blocks: &[Block], depth: usize, found: &mut Vec<String>) {
    for block in blocks {
        let (kind, signifier, number, title, body) = match block {
            Block::Part(part) => (
                "part: ",
                part.signifier(),
                part.number().map(|number| format!("{number}:")),
                part.heading(),
                part.body(),
            ),
            Block::Section(section) => (
                "",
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

        let text = [
            signifier.map(InlineText::plain_text),
            number,
            Some(title.plain_text()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
        found.push(format!("{}{kind}{text}", "  ".repeat(depth)));
        collect(body, depth + 1, found);
    }
}

fn skipped(source: &str) -> Vec<(String, u32)> {
    parse(source)
        .skipped
        .into_iter()
        .map(|skipped| (skipped.construct, skipped.location.line))
        .collect()
}

const TWO_PARTS: &str = "= p\n\n== a\n\n== b\n\n= q\n\n== c\n\n=== d\n\n== e\n";

#[test]
fn a_part_holds_its_chapters() {
    let source = book("", TWO_PARTS);

    assert_eq!(parse(&source).document.doctype(), Doctype::Book);
    assert_eq!(
        headings(&source),
        ["part: p", "  a", "  b", "part: q", "  c", "    d", "  e"]
    );
    assert_eq!(skipped(&source), []);
}

#[test]
fn parts_are_numbered_without_numbering_the_sections() {
    assert_eq!(
        headings(&book(":partnums:\n", TWO_PARTS)),
        [
            "part: Part I: p",
            "  a",
            "  b",
            "part: Part II: q",
            "  c",
            "    d",
            "  e"
        ]
    );
}

#[test]
fn a_numbered_section_before_the_first_part_is_counted_with_the_parts() {
    let body = |marks: &str| format!("{marks} x\n\n= P\n\n== c\n\n= Q\n\n== d\n");

    assert_eq!(
        headings(&book(":sectnums:\n:partnums:\n", &body("==="))),
        [
            "1. x",
            "part: Part II: P",
            "  Chapter 1. c",
            "part: Part III: Q",
            "  Chapter 2. d"
        ]
    );
    for (attributes, body) in [
        (":partnums:\n", body("===")),
        // A chapter has a count of its own.
        (":sectnums:\n:partnums:\n", body("==")),
    ] {
        let headings = headings(&book(attributes, &body));
        assert!(
            headings.contains(&"part: Part I: P".to_owned()),
            "{attributes:?}: {headings:?}"
        );
    }
}

#[test]
fn chapters_count_across_parts_that_have_no_number() {
    assert_eq!(
        headings(&book(":sectnums:\n", TWO_PARTS)),
        [
            "part: p",
            "  Chapter 1. a",
            "  Chapter 2. b",
            "part: q",
            "  Chapter 3. c",
            "    3.1. d",
            "  Chapter 4. e"
        ]
    );
}

#[test]
fn the_document_chooses_the_signifiers() {
    let body = "= p\n\n== a\n";
    for (attributes, part, chapter) in [
        (
            ":part-signifier: Teil\n:chapter-signifier: Kapitel\n",
            "part: Teil I: p",
            "  Kapitel 1. a",
        ),
        (
            ":part-signifier!:\n:chapter-signifier!:\n",
            "part: I: p",
            "  1. a",
        ),
        (
            ":part-signifier:\n:chapter-signifier:\n",
            "part: I: p",
            "  1. a",
        ),
    ] {
        assert_eq!(
            headings(&book(
                &format!(":partnums:\n:sectnums:\n{attributes}"),
                body
            )),
            [part, chapter],
            "under {attributes:?}"
        );
    }
}

#[test]
fn only_a_numbered_chapter_has_a_signifier() {
    assert_eq!(
        headings(&book(
            ":sectnums:\n",
            "[preface]\n== a\n\n== b\n\n=== c\n\n[appendix]\n== d\n\n=== e\n"
        )),
        ["a", "Chapter 1. b", "  1.1. c", "Appendix A: d", "  A.1. e"]
    );
    assert_eq!(
        headings("= T\n:sectnums:\n:partnums:\n\n== a\n"),
        ["1. a"],
        "and an article has none at all"
    );
}

#[test]
fn an_appendix_written_beside_the_parts_is_a_chapter_beside_them() {
    assert_eq!(
        headings(&book(
            ":sectnums:\n:partnums:\n",
            "= p\n\n== a\n\n[appendix]\n= x\n\n=== y\n\n[appendix]\n= z\n\n= q\n\n== b\n"
        )),
        [
            "part: Part I: p",
            "  Chapter 1. a",
            "Appendix A: x",
            "  A.1. y",
            "Appendix B: z",
            "part: Part II: q",
            "  Chapter 2. b"
        ]
    );
}

#[test]
fn a_level_zero_heading_in_an_article_is_a_section() {
    let outcome = parse("= T\n\n= p\n\n== a\n");

    assert_eq!(outcome.document.doctype(), Doctype::Article);
    let Block::Section(section) = &outcome.document.body()[0] else {
        panic!("expected a section, got {:?}", outcome.document.body()[0]);
    };
    assert_eq!(section.level().get(), 1);
}

#[test]
fn a_manual_page_is_an_article_with_its_header_reported() {
    let source = "= cmd(1)\n:doctype: manpage\n:manname: cmd\n:manpurpose: does it\n\n\
                  == Synopsis\n\ncmd\n";

    assert_eq!(parse(source).document.doctype(), Doctype::Article);
    assert_eq!(headings(source), ["Synopsis"]);
    assert_eq!(
        skipped(source),
        [
            (r#"doctype "manpage""#.to_owned(), 2),
            (r#"attribute "manname""#.to_owned(), 3),
            (r#"attribute "manpurpose""#.to_owned(), 4),
        ]
    );
    assert_eq!(
        skipped("= cmd(1)\n:doctype: manpage\n:manvolnum: 1\n\nText.\n")[1],
        (r#"attribute "manvolnum""#.to_owned(), 3)
    );
}

#[test]
fn any_other_doctype_is_an_article_and_reported() {
    for doctype in ["inline", "letter"] {
        let source = format!("= T\n:doctype: {doctype}\n\n== a\n\nText.\n");

        assert_eq!(parse(&source).document.doctype(), Doctype::Article);
        assert_eq!(headings(&source), ["a"]);
        assert_eq!(skipped(&source), [(format!("doctype {doctype:?}"), 2)]);
    }
}

#[test]
fn neither_doctype_this_renderer_sets_is_reported() {
    for doctype in ["article", "book"] {
        assert_eq!(skipped(&format!("= T\n:doctype: {doctype}\n\nText.\n")), []);
    }
    // What a manual page would print is nothing to any other document.
    assert_eq!(skipped("= T\n:manname: cmd\n\nText.\n"), []);
}

#[test]
fn a_section_directly_under_a_numbered_part_takes_its_numeral() {
    let body = "= P\n\n=== Deep One\n\n==== Deeper\n\n=== Deep Two\n\n== Chapter\n\n=== In it\n\n\
                = Q\n\n=== Deep\n";

    let deep: Vec<String> = headings(&book(":sectnums:\n:partnums:\n", body))
        .into_iter()
        .map(|heading| heading.trim_start().to_owned())
        .collect();
    assert_eq!(
        deep,
        [
            "part: Part I: P",
            "I.1. Deep One",
            "I.1.1. Deeper",
            "I.2. Deep Two",
            "Chapter 1. Chapter",
            "1.1. In it",
            "part: Part II: Q",
            "II.1. Deep"
        ]
    );

    // Asciidoctor prints `.1.` here, a number with its first half missing.
    let deep = headings(&book(":sectnums:\n", "= P\n\n=== Deep\n\n==== Deeper\n"));
    assert_eq!(deep[1].trim_start(), "1. Deep");
    assert_eq!(deep[2].trim_start(), "1.1. Deeper");
}
