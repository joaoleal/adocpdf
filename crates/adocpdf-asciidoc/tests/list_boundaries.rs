//! Where one list ends and the next begins.
//!
//! Each was checked by rendering the same source with asciidoctor-pdf 2.3.24.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::{Block, InlineNode, InlineStyle, InlineText, List};
use adocpdf_core::presentation::{ListForm, ListMarker};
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

/// The lists of the document with their titles.
fn lists(source: &str) -> Vec<(Option<InlineText>, List)> {
    parse(source)
        .document
        .body()
        .iter()
        .map(|block| match block {
            Block::List(list) => (None, list.clone()),
            Block::Titled { title, block } => match block.as_ref() {
                Block::List(list) => (Some(title.clone()), list.clone()),
                other => panic!("expected a list, got {other:?}"),
            },
            other => panic!("expected a list, got {other:?}"),
        })
        .collect()
}

/// How many items each list has, with its title and the number it starts at.
fn shape(source: &str) -> Vec<(String, usize, usize)> {
    lists(source)
        .into_iter()
        .map(|(title, list)| {
            let title = title.map_or_else(String::new, |title| title.plain_text());
            let start = list.presentation().start().position_of(0);
            (title, list.items().len(), start)
        })
        .collect()
}

#[test]
fn a_title_or_attributes_after_a_blank_line_begin_a_list() {
    let both = [(String::new(), 1, 1), ("Title".to_owned(), 2, 4)];
    for attached in [
        "",
        "+\n<<<\n",
        "+\n'''\n",
        "+\nText.\n",
        "+\n----\nx\n----\n",
    ] {
        for head in [
            ".Title\n[start=4]\n",
            "[start=4]\n.Title\n",
            ".Title\n// Aside.\n[start=4]\n",
            "\n\n.Title\n[start=4]\n\n",
        ] {
            let source = format!("= T\n\n. a\n{attached}\n{head}. b\n. c\n");
            assert_eq!(shape(&source), both, "{source:?}");
        }
    }
}

#[test]
fn nothing_else_after_a_page_break_begins_a_list() {
    for between in [
        "\n",
        "\n\n",
        "\n// Aside.\n",
        "[start=4]\n",
        "\n////\n.Title\n////\n",
    ] {
        let source = format!("= T\n\n. a\n+\n<<<\n{between}. b\n");
        let items: usize = shape(&source).iter().map(|(_, items, _)| items).sum();

        assert_eq!(items, 2, "{source:?}");
        assert!(
            shape(&source)
                .iter()
                .all(|(title, _, start)| title.is_empty() && *start == 1),
            "{source:?}"
        );
    }
    assert_eq!(shape("= T\n\n. a\n+\n<<<\n\n. b\n").len(), 1);
    assert_eq!(shape("= T\n\n. a\n+\n<<<\n[start=4]\n. b\n").len(), 1);
}

#[test]
fn a_list_after_a_page_break_has_its_own_title_and_look() {
    let source = "= T\n:what: thing\n\n* [x] a\n+\n<<<\n\n.One *bold* {what}\n[square]\n* b\n+\n<<<\n\n\
                  .Two\n* [ ] c\n";
    let lists = lists(source);

    assert_eq!(lists.len(), 3);
    let presentation = |index: usize| lists[index].1.presentation();
    assert_eq!(presentation(0).form(), ListForm::Checklist);
    assert_eq!(presentation(1).form(), ListForm::Stacked);
    assert_eq!(presentation(1).marker(), Some(ListMarker::Square));
    assert_eq!(presentation(2).form(), ListForm::Checklist);
    assert_eq!(
        lists[1].0.as_ref().unwrap().nodes(),
        [
            InlineNode::text("One "),
            InlineNode::styled(InlineStyle::Strong, vec![InlineNode::text("bold")]),
            InlineNode::text(" thing"),
        ]
    );
}

#[test]
fn a_nested_list_and_a_description_list_divide_too() {
    assert_eq!(
        shape("= T\n\n. a\n** n\n+\n<<<\n\n[start=5]\n. b\n"),
        [(String::new(), 1, 1), (String::new(), 1, 5)]
    );
    assert_eq!(
        lists("= T\n\na:: x\n+\n<<<\n\n[horizontal]\nb:: y\n")[1]
            .1
            .presentation()
            .form(),
        ListForm::Horizontal
    );
}

#[test]
fn what_such_a_list_asks_for_in_vain_is_reported_where_it_is() {
    let source = "= T\n\n. a\n+\n<<<\n\n[upperroman]\n. b\n";
    let skipped = parse(source).skipped;

    assert_eq!(skipped.len(), 1, "got {skipped:?}");
    assert_eq!(skipped[0].construct, r#"list style "upperroman""#);
    assert_eq!(skipped[0].location.line, 7);
}

#[test]
fn a_list_divided_after_a_page_break_keeps_the_levels_it_was_written_with() {
    // Asciidoctor PDF sets `c` in a list of its own and `d` inside it.
    let blocks = parse("= T\n\n* a\n** b\n+\n<<<\n\n.Title\n** c\n* d\n");
    let [Block::List(outer)] = blocks.document.body() else {
        panic!("expected one list, got {:?}", blocks.document.body());
    };
    let [first, second] = outer.items() else {
        panic!("expected a and d, got {outer:?}");
    };

    let [_, Block::List(before), Block::Titled { title, block }] = first.body() else {
        panic!("expected two lists under a, got {first:?}");
    };
    assert_eq!(before.items().len(), 1);
    assert_eq!(title.plain_text(), "Title");
    assert!(matches!(block.as_ref(), Block::List(after) if after.items().len() == 1));
    assert!(matches!(second.body(), [Block::Paragraph(d)] if d.text().plain_text() == "d"));
}

#[test]
fn a_callout_list_keeps_its_title() {
    // Asciidoctor PDF prints the list without it.
    let lists = lists("= T\n\n.Notes\n<1> first\n<2> second\n");

    assert_eq!(lists[0].0.as_ref().unwrap().plain_text(), "Notes");
    assert_eq!(lists[0].1.items().len(), 2);
}
