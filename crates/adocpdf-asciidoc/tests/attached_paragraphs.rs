//! What a literal or code paragraph attached to a list item takes in, and what
//! comes after it.
//!
//! Each expected outline is what asciidoctor-pdf 2.3.24 makes of the source.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod outline;

use outline::{outline, skipped};

#[test]
fn items_after_the_attributes_of_a_literal_paragraph_are_a_list_in_the_item() {
    for (between, bullets, numbers) in [
        ("[square]\n", "square(b, c)", "1.(b, c)"),
        ("[start=4]\n", "*(b, c)", "4.(b, c)"),
        ("[.role]\n", "*(b, c)", "1.(b, c)"),
        ("[[id]]\n", "*(b, c)", "1.(b, c)"),
        (
            "[square]\n.Title\n",
            "\"Title\" square(b, c)",
            "\"Title\" 1.(b, c)",
        ),
        (
            "[start=4]\n.Title\n",
            "\"Title\" *(b, c)",
            "\"Title\" 4.(b, c)",
        ),
    ] {
        for attached in ["+\n literal\n", "\n literal\n", "+\n\tliteral\n"] {
            for (marker, outer, nested) in [("*", "*", bullets), (".", "1.", numbers)] {
                let source = format!("{marker} a\n{attached}{between}{marker} b\n{marker} c\n");

                assert_eq!(
                    outline(&source),
                    format!("{outer}(a `literal` {nested})"),
                    "{source:?}"
                );
            }
        }
    }
}

#[test]
fn a_literal_paragraph_takes_in_what_follows_it_up_to_its_attributes() {
    for (after, expected) in [
        // The paragraph is read up to a blank line or a `+` line first.
        ("* b\n* c\n", "*(a ` literal/* b/* c`)"),
        (".Title\n* b\n", "*(a ` literal/.Title/* b`)"),
        (
            ".Title\n[square]\n* b\n",
            "*(a ` literal/.Title` square(b))",
        ),
        // And after it the list goes on.
        ("[square]\n* b\n\n* c\n", "*(a `literal` square(b), c)"),
        ("[square]\n** b\n* c\n", "*(a `literal` square(b *(c)))"),
        ("\n* b\n", "*(a `literal`, b)"),
        ("+\nText.\n* b\n", "*(a `literal` Text., b)"),
    ] {
        let source = format!("* a\n+\n literal\n{after}");
        assert_eq!(outline(&source), expected, "{source:?}");
    }
}

#[test]
fn a_code_paragraph_takes_attributes_in_and_ends_at_the_next_item() {
    for style in ["source", "listing", "literal", "source,rust"] {
        for (between, code) in [
            ("", ""),
            ("[square]\n", "/[square]"),
            ("[start=4]\n", "/[start=4]"),
            (".Title\n", "/.Title"),
            ("[square]\n.Title\n", "/[square]/.Title"),
            (".Title\n[square]\n", "/.Title/[square]"),
            ("[#id.role]\nmore\n", "/[#id.role]/more"),
        ] {
            for (marker, outer) in [("*", "*"), (".", "1.")] {
                let source = format!(
                    "{marker} a\n+\n[{style}]\ncode\n{between}{marker} b\n{marker} c\n\nAfter.\n"
                );
                assert_eq!(
                    outline(&source),
                    format!("{outer}(a `code{code}`, b, c) After."),
                    "{source:?}"
                );
                assert_eq!(skipped(&source), [], "{source:?}");
            }
        }
    }
}

#[test]
fn an_item_of_any_list_around_it_ends_a_code_paragraph() {
    assert_eq!(
        outline("* x\n** a\n+\n[source]\ncode\n[square]\n* y\n** z\n"),
        "*(x *(a `code/[square]`), y *(z))"
    );
    assert_eq!(
        outline("* a\n+\n[source]\ncode\n** b\n. c\n* d\n"),
        "*(a `code/** b/. c`, d)",
        "only lists that it is in"
    );
    assert_eq!(
        outline("* a\n+\n[source]\none\n* b\n+\n[source]\ntwo\n* c\n+\n[source]\nthree\n"),
        "*(a `one`, b `two`, c `three`)"
    );
}

#[test]
fn what_looks_like_an_item_in_a_delimited_block_is_not_one() {
    for (source, expected) in [
        ("* a\n+\n----\ncode\n* b\n----\n* c\n", "*(a `code/* b`, c)"),
        (
            "* a\n+\n literal\n[square]\n----\n* b\n----\n* c\n",
            "*(a `literal` `* b` *(c))",
        ),
        (
            "* a\n+\n====\n[source]\ncode\n* b\n====\n* c\n",
            "*(a {`code/* b`}, c)",
        ),
    ] {
        assert_eq!(outline(source), expected, "{source:?}");
    }
}

#[test]
fn attributes_do_not_end_a_description_list_after_an_indented_paragraph() {
    for declared in [
        "[horizontal]\n",
        "[square]\n",
        "[[id]]\n",
        "[square]\n.Title\n",
    ] {
        assert_eq!(
            outline(&format!("a:: x\n+\n literal\n{declared}b:: y\n")),
            "::(a: x `literal`, b: y)",
            "{declared:?}"
        );
    }
    assert_eq!(
        skipped("a:: x\n+\n literal\n[square]\n.Title\nb:: y\n"),
        [
            (r#""[square]", with no block after it"#.to_owned(), 6),
            (r#"".Title", with no block after it"#.to_owned(), 7),
        ]
    );
}

#[test]
fn attributes_end_a_description_list_after_a_blank_line_or_a_code_paragraph() {
    for before in [" literal\n\n", "[source]\nliteral\n"] {
        for declared in ["[horizontal]\n", "[square]\n", "[[id]]\n"] {
            assert!(
                [
                    "::(a: x `literal`) ::(b: y)",
                    "::(a: x `literal`) square(b: y)"
                ]
                .contains(&outline(&format!("a:: x\n+\n{before}{declared}b:: y\n")).as_str()),
                "{before:?} {declared:?}"
            );
        }
    }
    assert_eq!(
        outline("a:: x\n+\n literal\n\n.Title\nb:: y\n"),
        r#"::(a: x `literal`) "Title" ::(b: y)"#
    );
    assert_eq!(
        outline("a:: x\n+\n[source]\ncode\nb:: y\n"),
        "::(a: x `code`, b: y)"
    );
}

#[test]
fn a_term_ends_a_paragraph_in_its_list() {
    for (attached, code) in [
        (" literal\n", "literal"),
        ("   one\n  two\n", " one/two"),
        ("[source]\ncode\n", "code"),
        ("[source]\n code\n", " code"),
    ] {
        let source = format!("a:: x\n+\n{attached}b:: y\n+\n{attached}c:: z\n");
        assert_eq!(
            outline(&source),
            format!("::(a: x `{code}`, b: y `{code}`, c: z)"),
            "{source:?}"
        );
    }
}

#[test]
fn an_indented_paragraph_is_moved_by_the_line_least_far_in() {
    for (body, expected) in [
        ("   one\n  two\n    three\n", "` one/two/  three`"),
        ("  one\n\ttwo\n", "` one/two`"),
        ("* a\n+\n   one\n  two\n", "*(a ` one/two`)"),
        (
            "* a\n+\n  one\n   two\n[square]\n* b\n",
            "*(a `one/ two` square(b))",
        ),
    ] {
        assert_eq!(outline(body), expected, "{body:?}");
    }
}

#[test]
fn what_is_in_a_list_after_a_paragraph_is_reported_once_and_where_it_is() {
    let source = "* a\n+\n literal\n[square]\n* b footnote:[One]\n* [.mine]#c# {nope}\n";
    assert_eq!(
        skipped(source),
        [
            ("footnote".to_owned(), 7),
            (r#"role "mine""#.to_owned(), 8),
            (
                r#"reference to attribute "nope", which is not set"#.to_owned(),
                8
            ),
        ]
    );
    assert!(outline(source).starts_with("*(a `literal` square(b "));

    assert_eq!(
        skipped("* a\n+\n[source]\ncode\n* b\n+\n[.mine]\nText.\n"),
        [(r#"role "mine""#.to_owned(), 9)]
    );
}

#[test]
fn a_list_after_a_paragraph_knows_the_attributes_and_notes_before_it() {
    let source = ":what: thing\n\n* a footnote:[One]\n+\n literal\n[square]\n\
                  * {what} footnote:[Two]\n\nEnd footnote:[Three]\n";
    let outline = outline(source);

    for text in ["a [1]", "thing [2]", "End [3]"] {
        assert!(outline.contains(text), "{text:?} is not in {outline:?}");
    }
}

#[test]
fn paragraphs_inside_one_another_without_end_keep_their_text() {
    let paragraphs: String = (0..60)
        .flat_map(|item| {
            [
                format!("* item{item}\n+\n"),
                format!(" literal{item}\n[square]\n"),
            ]
        })
        .collect();
    let source = paragraphs + "* last\n";
    let outline = outline(&source);

    for item in 0..60 {
        for text in [format!("item{item}"), format!("literal{item}")] {
            assert!(outline.contains(&text), "{text} is lost");
        }
    }
    assert!(outline.contains("last"));
}
