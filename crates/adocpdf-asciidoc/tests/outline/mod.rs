//! A document's body in one line, to compare with what another tool makes of
//! the same source.

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, BreakKind, List, ListKind};
use adocpdf_core::presentation::ListMarker;
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome};

pub(crate) fn parse(source: &str) -> ParseOutcome {
    AsciidocParser::new()
        .parse(
            source,
            "book.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses")
}

/// The body after `= T` and a blank line: a list as `*(a, b)` with its marker
/// or its first number in front, code between backquotes with `/` for a line
/// ending, a block in `{}`, a quotation in `«»`, a note as `!()`, a page break as `<<<`, and a
/// title as `"Title"`.
pub(crate) fn outline(body: &str) -> String {
    outline_with("", body)
}

/// The same, with these lines in the header.
pub(crate) fn outline_with(header: &str, body: &str) -> String {
    outline_of(parse(&format!("= T\n{header}\n{body}")).document.body())
}

/// The same for a body that is parsed already.
pub(crate) fn outline_of(body: &[Block]) -> String {
    body.iter()
        .map(outline_of_block)
        .collect::<Vec<_>>()
        .join(" ")
}

fn outline_of_block(block: &Block) -> String {
    match block {
        Block::Paragraph(paragraph) => paragraph.text().plain_text(),
        Block::Verbatim(code) => format!("`{}`", code.content().replace('\n', "/")),
        Block::Titled { title, block } => {
            format!("{:?} {}", title.plain_text(), outline_of_block(block))
        }
        Block::Container(container) => format!("{{{}}}", outline_of(container.body())),
        Block::Quotation(quotation) => format!("«{}»", outline_of(quotation.body())),
        Block::Admonition(note) => format!("!({})", outline_of(note.body())),
        Block::List(held) => outline_of_list(held),
        Block::Break(BreakKind::Page) => "<<<".to_owned(),
        Block::Section(section) => format!(
            "= {} {}",
            section.heading().plain_text(),
            outline_of(section.body())
        ),
        other => panic!("not expected here: {other:?}"),
    }
}

fn outline_of_list(list: &List) -> String {
    let start = list.presentation().start().position_of(0);
    let marker = match (list.kind(), list.presentation().marker()) {
        (ListKind::Ordered, _) => format!("{start}."),
        (ListKind::Description, _) => "::".to_owned(),
        (_, Some(ListMarker::Square)) => "square".to_owned(),
        _ => "*".to_owned(),
    };
    let items: Vec<String> = list
        .items()
        .iter()
        .map(|item| {
            let term = (item.term()).map_or_else(String::new, |term| term.plain_text() + ": ");
            term + &outline_of(item.body())
        })
        .collect();
    format!("{marker}({})", items.join(", "))
}

/// What is reported of the same body, and on which line.
pub(crate) fn skipped(body: &str) -> Vec<(String, u32)> {
    (parse(&format!("= T\n\n{body}")).skipped.into_iter())
        .map(|skipped| (skipped.construct, skipped.location.line))
        .collect()
}
