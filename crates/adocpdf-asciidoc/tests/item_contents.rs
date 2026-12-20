//! What a list item holds, and what it leaves to the blocks around it.
//!
//! Each expected outline is what asciidoctor-pdf 2.3.24 makes of the source.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod outline;

use std::fmt::Write;

use outline::{outline, outline_with, parse, skipped};

#[track_caller]
fn assert_outlines(cases: &[(&str, &str)]) {
    for (source, expected) in cases {
        assert_eq!(outline(source), *expected, "{source:?}");
    }
}

#[test]
fn a_comment_that_looks_like_a_term_is_code_in_a_code_paragraph() {
    for (source, expected) in [
        (
            "a:: x\n+\n[source]\ncode\n// std:: vector\nmore\nb:: y\n",
            "::(a: x `code/// std:: vector/more`, b: y)",
        ),
        (
            "a:: x\n+\n[source]\nint x;\n// std:: move takes it\nreturn x;\nb:: y\n",
            "::(a: x `int x;/// std:: move takes it/return x;`, b: y)",
        ),
        (
            "a:: x\n+\n code\n// std:: vector\n more\nb:: y\n",
            "::(a: x ` code/// std:: vector/ more`, b: y)",
        ),
        // Only a line that begins with it is a comment, so this is a term.
        (
            "a:: x\n+\n  code\n  // std:: vector\n  more\nb:: y\n",
            "::(a: x `code`, // std: vector more, b: y)",
        ),
    ] {
        assert_eq!(outline(source), expected, "{source:?}");
        assert_eq!(skipped(source), [], "{source:?}");
    }
}

#[test]
fn built_in_attributes_are_known_after_an_attached_paragraph() {
    let header = "A Uthor <a@b.c>\n:v: val\n";
    let item = "{author} {firstname} {email} {doctitle} {docname} {v}";
    let set = "A Uthor A a@b.c T book val";
    for (attached, expected) in [
        ("+\n lit\n[square]\n", format!("*(a `lit` square({set}))")),
        ("+\n[source]\nx\n", format!("*(a `x`, {set})")),
        ("", format!("*(a, {set})")),
    ] {
        let body = format!("* a\n{attached}* {item}\n");

        assert_eq!(outline_with(header, &body), expected);
        let outcome = parse(&format!("= T\n{header}\n{body}"));
        assert!(outcome.skipped.is_empty(), "got {:?}", outcome.skipped);
    }
}

#[test]
fn a_document_cannot_change_its_own_name() {
    assert_eq!(outline_with(":docname: mine\n", "{docname}\n"), "book");
}

#[test]
fn counters_go_on_after_an_attached_paragraph() {
    for (source, expected) in [
        (
            "* a $\n+\n lit\n[square]\n* b $\n\nz $\n",
            "*(a 1 `lit` square(b 2)) z 3",
        ),
        (
            "* a $\n+\n[source]\nx\n[square]\n* b $\n\nz $\n",
            "*(a 1 `x/[square]`, b 2) z 3",
        ),
        // However the lines are indented, and whatever is in between.
        ("* a $\n  b $\n+\nc $\n  d $\n", "*(a 1 b 2 c 3 d 4)"),
        ("* a $\n// Aside.\n+\n// Aside.\nb $\n", "*(a 1 b 2)"),
        ("[subs=attributes+]\n a $\n b $\n", "`a 1/b 2`"),
    ] {
        let source = source.replace('$', "{counter:n}");
        assert_eq!(outline(&source), expected, "{source:?}");
    }
}

#[test]
fn a_counter_is_counted_once_where_a_list_looks_ahead() {
    // asciidoc-parser 0.31.3 read these more than once while looking ahead in
    // the list, and printed `a 2`, `b 6`, `z 7`; `T 2`, `z 3`.
    for (source, expected) in [
        ("a $:: x\nb $:: y\n\nz $\n", "::(a 1: x, b 2: y) z 3"),
        ("* a\n+\n.T $\nBody.\n\nz $\n", "*(a \"T 1\" Body.) z 2"),
    ] {
        let source = source.replace('$', "{counter:n}");
        assert_eq!(outline(&source), expected, "{source:?}");
    }
}

#[test]
fn a_footnote_in_an_attached_title_is_numbered_once() {
    // asciidoc-parser 0.31.3 registered the title's footnote more than once,
    // and printed `T [2]`, `b [3]`.
    assert_outlines(&[(
        "* a\n+\n.T footnote:[one]\nb footnote:[two]\n",
        "*(a \"T [1]\" b [2])",
    )]);
}

#[test]
fn footnotes_go_on_after_an_attached_paragraph() {
    assert_outlines(&[
        (
            ". a\n+\n[source]\nx\n. b footnote:[One]\n\nc footnote:[Two]\n",
            "1.(a `x`, b [1]) c [2]",
        ),
        (
            ". a footnote:k[One]\n+\n x\n[square]\n. b footnote:k[]\n\n\
             c footnote:[Two] footnote:k[]\n",
            "1.(a [1] `x` 1.(b [1])) c [2] [1]",
        ),
    ]);
}

#[test]
fn a_code_paragraph_keeps_the_substitutions_it_asks_for() {
    for (body, expected) in [
        (
            "* a\n+\n[source,subs=attributes+]\nx{v}\n[x{v}]\n* b\n",
            "*(a `xval/[xval]`, b)",
        ),
        (
            "* a\n+\n[source,subs=\"attributes\"]\nx{v}\n** b {v}\n* c\n",
            "*(a `xval/** b val`, c)",
        ),
        ("* a\n+\n[source]\nx{v}\n* b {v}\n", "*(a `x{v}`, b val)"),
    ] {
        assert_eq!(outline_with(":v: val\n", body), expected, "{body:?}");
    }
}

#[test]
fn lists_after_paragraphs_stay_in_the_items_they_are_in() {
    assert_outlines(&[(
        "* a\n+\n lit1\n[square]\n** b\n+\n lit2\n[square]\n*** c\n+\n[source]\ncode\n*** d\n",
        "*(a `lit1` square(b `lit2` square(c `code`, d)))",
    )]);

    let item = |level| format!("{} l{level}\n+\n lit\n[square]\n", "*".repeat(level));
    let deep = (1..=12).map(item).collect::<Vec<_>>().concat();
    let expected = (1..=12).rev().fold("end".to_owned(), |inside, level| {
        let inside = format!("l{level} `lit` square({inside})");
        if level == 1 {
            format!("*({inside})")
        } else {
            inside
        }
    });
    assert_eq!(outline(&format!("{deep}* end\n")), expected);
}

#[test]
fn verse_holds_lines_that_look_like_something_else() {
    assert_outlines(&[
        (
            "[verse]\nRoses are red\n[square]\n* b\n",
            "«Roses are red\n[square]\n* b»",
        ),
        (
            "* a\n+\n[verse]\nRoses are red\n[square]\n* b\n",
            "*(a «Roses are red\n[square]», b)",
        ),
    ]);
}

#[test]
fn a_styled_paragraph_is_one_however_it_is_indented() {
    assert_outlines(&[
        ("[verse]\n a footnote:[One]\n  b\n", "«a [1]\nb»"),
        ("* a\n[quote]\ntext\n. b\n* c\n", "*(a «text . b», c)"),
        (
            "* a\n+\n lit\n[quote]\ntext\n. b\n* c\n",
            "*(a `lit` «text . b * c»)",
        ),
        ("* a\n[quote]\n.b\nc\n* d\n", "*(a «.b c», d)"),
        ("* a\n[square]\nb\n* c\n", "*(a b, c)"),
    ]);
    assert_eq!(
        outline_with(":v: val\n", "a\n\n[quote]\n\n b {v}\n"),
        "a «b val»"
    );
}

#[test]
fn blank_lines_in_a_list_inside_another_do_not_divide_it() {
    assert_outlines(&[
        ("* a\n. c\n\n\n. d\n* e\n", "*(a 1.(c, d), e)"),
        ("a:: x\n* c\n\n\n\n* d\nb:: y\n", "::(a: x *(c, d), b: y)"),
        (
            "a;; w\nb::: x\n\n[horizontal]\nc:: y\nd::: z\n.Title\ne:: v\n",
            "::(a: w ::(b: x ::(c: y), d: z \"Title\" ::(e: v)))",
        ),
    ]);
}

#[test]
fn a_list_right_under_an_attached_paragraph_is_in_the_item() {
    assert_outlines(&[
        (
            "* a\n+\n literal\n[.lead]\nA paragraph.\n* b\n",
            "*(a `literal` A paragraph. *(b))",
        ),
        ("* a\n+\nText.\n* b\n", "*(a Text., b)"),
    ]);
}

#[test]
fn a_continuation_is_text_only_where_asciidoctor_has_it_so() {
    assert_outlines(&[
        ("* a\n+\n[square]\n+\nText.\n* b\n", "*(a Text., b)"),
        (
            "* a\n+\n[source]\ncode line\n+ Text.\n* b\n",
            "*(a `code line/+ Text.`, b)",
        ),
        (
            "* a\n+\n[source]\ncode\n[square]\n** m\n+ Text.\n* b\n",
            "*(a `code/[square]/** m/+ Text.`, b)",
        ),
        // The item in the code is one to the reader of lines, so the `+` is its.
        (
            "* a\n+\n[source]\ncode\n[square]\n** m\n+\nText.\n* b\n",
            "*(a `code/[square]/** m` + Text., b)",
        ),
        (
            "* a\n+\n[source]\ncode\n[square]\n** m\n+\n+ Text.\n* b\n",
            "*(a `code/[square]/** m` + + Text., b)",
        ),
        ("* a\n+\n+\nText.\n* b\n", "*(a + Text., b)"),
    ]);
}

#[test]
fn a_comment_is_not_what_a_continuation_attaches() {
    assert_outlines(&[
        ("* a\n+\n// Aside.\nb\n* c\n", "*(a b, c)"),
        ("* a\n+\n////\nAside.\n////\nb\n\n* c\n", "*(a b, c)"),
        ("* a\n+\n////\nAside.\n////\n\n+\nb\n* c\n", "*(a b, c)"),
        // A comment before it leaves nothing for the `+` to attach.
        (
            "a::: b\nc;; d\n\n+\n// Aside.\n----\ncode\n----\ne::: f\n",
            "::(a: b ::(c: d)) `code` ::(e: f)",
        ),
    ]);
}

#[test]
fn a_comment_after_a_blank_line_ends_a_list() {
    for comment in ["//\n", "// Aside.\n", "////\nAside.\n////\n"] {
        for (list, next, expected) in [
            ("* a\n", "* b\n", "*(a) *(b)"),
            ("* a\n** b\n", "** c\n", "*(a *(b)) *(c)"),
            ("* a\n", "  code\n", "*(a) `code`"),
            ("* a\nb::\n", "\nc\n", "*(a ::(b: )) c"),
            ("b::\n", "\nc\n", "::(b: ) c"),
        ] {
            let source = format!("{list}\n{comment}{next}");
            assert_eq!(outline(&source), expected, "{source:?}");
        }
    }
}

#[test]
fn a_block_after_a_term_with_nothing_to_it_is_where_asciidoctor_has_it() {
    assert_outlines(&[
        ("* a\nb::\n\nc::\n\nd\n", "*(a ::(b: , c: )) d"),
        ("b::\n\n\n\nc\n", "::(b: c)"),
        ("b::\n\n.c\nd\n", "::(b: .c d)"),
    ]);
}

#[test]
fn a_heading_in_an_item_or_a_block_is_text() {
    assert_outlines(&[
        ("* a\n+\n== One\n\nb\n", "*(a == One) b"),
        ("* a\n+\n.Title\n== One\n* b\n", r#"*(a "Title" == One, b)"#),
        ("====\n== One\n\nb\n====\n\nc\n", "{== One b} c"),
    ]);
}

#[test]
fn a_style_that_a_heading_or_a_list_cannot_have_makes_no_paragraph_of_it() {
    for style in ["literal", "quote", "verse", "NOTE"] {
        let source = format!("[{style}]\n== One\n\nText.\n");
        assert_eq!(outline(&source), "= One Text.", "{style}");
        assert_eq!(skipped(&source), [(format!("section style {style:?}"), 3)]);
    }
    for style in ["quote", "NOTE", "comment"] {
        let source = format!("[{style}]\n* a\n* b\n");
        assert_eq!(outline(&source), "*(a, b)", "{style}");
        assert_eq!(skipped(&source), [(format!("list style {style:?}"), 3)]);
    }
}

#[test]
fn an_attribute_set_at_the_end_of_an_item_is_not_set() {
    // Asciidoctor sets it together with the block it is above, and none is.
    for (source, expected) in [
        (". a\n+\n:v: new\n. b {v}\n\nc {v}\n", "1.(a, b old) c old"),
        (". a\n+\n[source]\n:v: new\n. b {v}\n", "1.(a, b old)"),
        (". a\n+\n:v: new\nb {v}\n. c\n", "1.(a b new, c)"),
    ] {
        assert_eq!(outline_with(":v: old\n", source), expected, "{source:?}");
    }
    assert_eq!(
        skipped(". a\n+\n:v: new\n. b\n"),
        [(r#"":v: new", with no block after it"#.to_owned(), 5)]
    );
}

#[test]
fn an_attribute_under_the_text_of_a_term_is_not_text() {
    // What comes after it is more of that text, which nothing is set with.
    for (source, line) in [
        ("a:: x\n:v: new\nmore {v}\nb:: {v}\n", 4),
        ("a:: x\n// aside\n:v: new\n more {v}\nb:: {v}\n", 5),
        ("a:: x\n:v: new\n+\nmore {v}\nb:: {v}\n", 4),
    ] {
        let outline = outline_with(":v: old\n", source);
        assert_eq!(outline, "::(a: x more old, b: old)", "{source:?}");
        let skipped = skipped(source);
        assert!(
            skipped.contains(&(r#"":v: new", with no block after it"#.to_owned(), line)),
            "{skipped:?}"
        );
    }
    // A list is a block, and has the new value.
    for (source, expected) in [
        ("a:: x\n:v: new\n* b {v}\n", "::(a: x *(b new))"),
        ("a:: x\n:v: new\nb;; {v}\n", "::(a: x ::(b: new))"),
    ] {
        assert_eq!(outline_with(":v: old\n", source), expected, "{source:?}");
        assert!(skipped(source).is_empty(), "{source:?}");
    }
}

#[test]
fn an_attribute_between_a_list_and_what_is_declared_about_it_leaves_it_a_list() {
    for (source, expected) in [
        (
            "* a\n+\n[start=3]\n:v: new\n. b {v}\n. c\n* d\n",
            "*(a 3.(b new, c), d)",
        ),
        (
            "* a\n+\n.Title\n:v: new\n. b {v}\n* d\n",
            "*(a \"Title\" 1.(b new), d)",
        ),
        (
            "* a\n+\n....\ncode\n....\n:v: new\n. b {v}\n* d\n",
            "*(a `code` 1.(b new), d)",
        ),
    ] {
        assert_eq!(outline_with(":v: old\n", source), expected, "{source:?}");
    }
}

#[test]
fn what_is_declared_about_no_block_is_reported() {
    for (source, construct, line) in [
        ("* a\n+\n[.lead]\n", "[.lead]", 5),
        ("a:: x\n[square]\n", "[square]", 4),
        ("* a\n+\n.Title\n[[id]]\n\n* b\n", "[[id]]", 6),
    ] {
        let expected = (format!("{construct:?}, with no block after it"), line);
        let skipped = skipped(source);
        assert!(skipped.contains(&expected), "{source:?}: {skipped:?}");
    }
}

#[test]
fn a_block_left_open_holds_the_rest_of_the_item() {
    assert_outlines(&[
        ("* a\n+\n----\ncode\n* b\n", "*(a `code/* b`)"),
        ("* a\n+\n====\nb\n\n* c\n", "*(a {b *(c)})"),
    ]);
}

#[test]
fn a_comment_after_a_term_and_two_blank_lines_takes_no_text_with_it() {
    // Asciidoctor takes the end of this comment for the beginning of another
    // and prints nothing of the rest of the document.
    assert_eq!(
        outline("a::\n\n\n////\nAside.\n////\n* b\n\nc\n"),
        "::(a: ) *(b) c"
    );
}

#[test]
fn what_is_too_deep_to_be_set_in_place_is_set_and_reported() {
    // One list after another in the same item, nine items deep.
    let mut source = String::new();
    for level in 1..=12 {
        let marker = "*".repeat(level);
        write!(
            source,
            "{marker} w{level}\n+\n. n{level}\n+\n----\nc{level}\n----\n"
        )
        .unwrap();
    }
    let outline = outline(&source);
    for level in 1..=12 {
        for letter in ["w", "n", "c"] {
            let word = format!("{letter}{level}");
            assert!(outline.contains(&word), "{word} is not in {outline}");
        }
    }

    let item = |level| format!("{} a{level}\n", "*".repeat(level));
    let deep = (1..40).map(item).collect::<Vec<_>>().concat();
    assert!(
        skipped(&deep)
            .iter()
            .any(|(construct, _)| construct == "what is inside more than 32 blocks"),
        "got {:?}",
        skipped(&deep)
    );
}

#[test]
fn a_tenth_list_held_in_place_is_set_beside_the_ninth_and_reported() {
    // Asciidoctor sets `w10` one list further in. Ours can hold eight lists
    // together inside one another, and says where the next one stands.
    let mut source = String::new();
    for level in 1..10 {
        write!(source, "* w{level}\n+\n lit{level}\n[square]\n").unwrap();
    }
    source.push_str("* w10\n");

    let outline = outline(&source);
    assert!(
        outline.ends_with("square(w9 `lit9`, w10)))))))))"),
        "{outline}"
    );
    let found = skipped(&source);
    let expected = "block inside too many lists to be set where it belongs";
    assert!(
        (found.iter()).any(|(construct, line)| construct == expected && *line == 38),
        "{found:?}"
    );
}

#[test]
fn what_is_reported_is_where_it_is_in_the_source() {
    // The lines before it, and its own indentation, are not what the parser
    // is given.
    let source = "* a\n+\n lit\n[square]\n* b\n+\n[source]\nx\n** y\n* c\n+\nd {nope}\n";
    let outcome = parse(&format!("= T\n\n{source}"));
    let places: Vec<(u32, u32)> = (outcome.skipped.iter())
        .map(|skipped| (skipped.location.line, skipped.location.column))
        .collect();
    assert_eq!(places, [(14, 3)]);

    let source = "a:: x\n+\nb\n    c {nope}\n";
    let outcome = parse(&format!("= T\n\n{source}"));
    assert_eq!(outcome.skipped[0].location.line, 6);
}

#[test]
fn conditionals_are_settled_before_lists_are_read() {
    assert_outlines(&[
        (
            "* a\n+\n[source]\ncode\nifdef::nope[]\nno\nendif::[]\n[square]\n* b\n",
            "*(a `code/[square]`, b)",
        ),
        (
            "ifndef::nope[]\n* a\n+\n lit\n[square]\n* b\nendif::[]\n",
            "*(a `lit` square(b))",
        ),
        (
            "* a\n+\n ifdef::x[]\n[square]\n* b\n",
            "*(a `ifdef::x[]` square(b))",
        ),
        (
            "ifdef::nope[]\nendif::[]\n----\n\\ifdef::x[]\n----\n",
            "`ifdef::x[]`",
        ),
    ]);
}
