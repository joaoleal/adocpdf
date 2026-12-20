//! Where blocks begin and end outside lists as well as in them, and what is
//! left of what the reading puts in the source.
//!
//! Each expected outline is what asciidoctor-pdf 2.3.24 makes of the source.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod outline;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_domain::limits::DocumentLimits;
use adocpdf_domain::ports::{Date, DocumentParser};
use outline::{outline, outline_with, parse, skipped};

#[track_caller]
fn assert_outlines(cases: &[(&str, &str)]) {
    for (source, expected) in cases {
        assert_eq!(outline(source), *expected, "{source:?}");
    }
}

#[test]
fn a_term_can_be_a_colon_or_a_semicolon() {
    assert_outlines(&[
        (":::\n", "::(:: )"),
        ("::::\n", "::(:: )"),
        (";;;\n", "::(;: )"),
        (";;; x\n", "::(;: x)"),
        ("a::::: x\n", "::(a:: x)"),
        ("a;;; x\n", "::(a;: x)"),
        (
            "Before.\n\n::: note\nText\n:::\n",
            "Before. ::(:: note Text ::(:: ))",
        ),
        ("::: a\n::: b\n", "::(:: a ::(:: b))"),
        ("* a\n::: b\n* c\n", "*(a ::(:: b), c)"),
        ("* a\n+\n;;;\n* b\n", "*(a ::(;: ), b)"),
    ]);
}

#[test]
fn a_verse_in_a_quote_does_not_end_it() {
    assert_outlines(&[
        (
            "[quote, Emerson]\n____\nHe said:\n\n[verse]\nA foolish consistency\n\
             is the hobgoblin\n____\n\nEnd.\n",
            "«He said: «A foolish consistency\nis the hobgoblin»» End.",
        ),
        (
            "[quote]\n____\na\n\n[quote]\n_____\nb\n\n[verse]\nc\n_____\n\nd\n____\n\ne\n",
            "«a «b «c»» d» e",
        ),
    ]);
}

#[test]
fn a_paragraph_of_code_does_not_end_what_is_around_it() {
    // The delimiter in it is text, and so is none that the reading may use.
    assert_outlines(&[
        ("----\nx\n----\n[source]\ny\n----\nz\n", "`x` `y/----/z`"),
        (
            "....\nx\n....\n* a\n+\n lit\n....\nz\n",
            "`x` *(a `lit` `z`)",
        ),
        (
            "--\n[source]\na\n\n[listing]\nb\n--\n\n[literal]\nc\n\nd\n",
            "{`a` `b`} `c` d",
        ),
    ]);
}

#[test]
fn a_comment_paragraph_ends_where_something_else_begins() {
    assert_outlines(&[
        (
            "[comment]\nto do\n[NOTE]\nCareful with this.\n\nAfter.\n",
            "!(Careful with this.) After.",
        ),
        (
            "[comment]\nto do it\n----\ncode\n----\nAfter.\n",
            "`code` After.",
        ),
        (
            "* a\n+\n[comment]\nto do\n[NOTE]\nCareful.\n* b\n",
            "*(a !(Careful.), b)",
        ),
        ("[comment]\nto do\n+\nAfter.\n", "+ After."),
    ]);
}

#[test]
fn a_comment_in_an_indented_line_after_the_text_of_a_term_is_text() {
    assert_outlines(&[
        (
            "RAM:: The memory,\n  which is fast.\n// TODO: check this\n",
            "::(RAM: The memory, which is fast. // TODO: check this)",
        ),
        ("a:: b\n  c\n// d\ne\n// f\n", "::(a: b c // d e // f)"),
        ("a:: b\n// c\n  d\n// e\n", "::(a: b d // e)"),
        // Nothing in it begins an item, and what comes after it still does.
        ("a:: b\n  c\n// d:: e\nf\n", "::(a: b c // d:: e f)"),
        (
            "a:: b\n  c\n// d;; e::\nf;; g\n",
            "::(a: b c // d;; e:: ::(f: g))",
        ),
        (
            "a:: b\n  c\n// * d\n* e\n// f\n* g\n",
            "::(a: b c // * d *(e, g))",
        ),
        ("* q\na:: b\n  c\n// d\n* r\n", "*(q ::(a: b c // d), r)"),
        // The same holds under a block in the item.
        (
            "a:: b\n+\n----\nx\n----\n  c\n// d\ne\n",
            "::(a: b `x` c // d e)",
        ),
        // What is in it is replaced as in other text.
        ("a:: b\n  c\n// *d* {sp}\ne\n", "::(a: b c // d e)"),
    ]);
}

#[test]
fn a_comment_is_left_out_of_any_other_text() {
    assert_outlines(&[
        ("a:: b\nc\n// d\ne\n", "::(a: b c e)"),
        ("a::\n  b\n// c\n  d\n", "::(a: b d)"),
        ("a::\nb\n// c\nd\n", "::(a: b d)"),
        ("a::\n\n  b\n// c\n", "::(a: b)"),
        ("* a\n  b\n// c\n", "*(a b)"),
        (". a\n  b\n// c\n", "1.(a b)"),
        ("a:: b\n* c\n  d\n// e\n", "::(a: b *(c d))"),
        ("a:: b\n+\nc\n// d\n", "::(a: b c)"),
        ("a:: b\n[NOTE]\n  c\n// d\n", "::(a: b) !(c)"),
        ("a:: b\n  c\n////\nd\n////\ne\n", "::(a: b c) e"),
        ("a\n// b\nc\n", "a c"),
    ]);
}

#[test]
fn a_comment_in_an_indented_paragraph_is_code() {
    assert_outlines(&[
        ("  a\n// b\n", "`  a/// b`"),
        ("* a\n\n  b\n// c\n", "*(a `  b/// c`)"),
        ("a:: b\n[.role]\n  c\n// d\n", "::(a: b) `  c/// d`"),
    ]);
}

#[test]
fn a_conditional_after_a_comment_is_settled() {
    assert_outlines(&[
        (
            "[comment]\n* a\nifdef::nope[]\nb\nendif::[]\n\\ifdef::x[]\n* c\n",
            "*(a ifdef::x[], c)",
        ),
        (
            "[comment]\nto do it\n****\na\nifdef::nope[]\nb\nendif::[]\n\\ifdef::x[]\n****\n",
            "{a ifdef::x[]}",
        ),
        (
            "[comment]\na:: b\n\n+\n\\ifdef::x[]\n",
            "::(a: b ifdef::x[])",
        ),
        // In the comment it is not looked at, however the comment begins.
        ("[comment]\n\na\nifdef::nope[]\nb\n\nc\nendif::[]\n", "c"),
        (
            "[comment]\n// x\na\nifdef::nope[]\nb\n\nc\nendif::[]\nd\n",
            "c d",
        ),
        (
            "[comment]\n:x: y\na\nifdef::nope[]\nb\n\nc\nendif::[]\n",
            "c",
        ),
        (
            "[comment]\n\\ifdef::x[]\na\nifdef::nope[]\nb\n\nc\nendif::[]\n",
            "c",
        ),
        ("[comment]\nto do\nendif::[]\n\nAfter.\n", "After."),
        ("[comment]\n--\nifdef::nope[]\n--\n\nAfter.\n", "After."),
        (
            "ifdef::nope[]\n[comment]\nto do\nendif::[]\nAfter.\n",
            "After.",
        ),
    ]);
    let source = "[comment]\n* a\nifdef::nope[]\nb\nendif::[]\n* c {nope}\n";
    assert!(
        (skipped(source).iter()).any(|(construct, line)| construct.contains("nope") && *line == 8),
        "{:?}",
        skipped(source)
    );
}

#[test]
fn a_conditional_is_settled_in_a_comment_that_ends_with_its_item() {
    // Asciidoctor settles all there is in an item before it finds comments in
    // it. What ends the comment is past the item, and begins another.
    let note = "////\nTODO ask\n\nifdef::nope[]\nsecret\nendif::[]\n////\n\nend\n";
    let given = "////\nTODO ask\n\nifndef::nope[]\nsaid\nendif::[]\n////\n\nend\n";
    let short = "////\nTODO ask\n\nifdef::nope[secret]\n////\n\nend\n";
    let alone = "////\nTODO ask\n\nendif::[]\n////\n\nend\n";
    for (before, list) in [
        ("* a\n+\n b\n", "*(a `b`)"),
        (". a\n+\n b\n", "1.(a `b`)"),
        ("x:: a\n+\n b\n", "::(x: a `b`)"),
        ("* a\n\n b\n", "*(a `b`)"),
        ("* z\n* a\n+\n b\n", "*(z, a `b`)"),
    ] {
        for (comment, after) in [(note, ""), (given, " said"), (short, ""), (alone, "")] {
            let source = format!("{before}{comment}");
            assert_eq!(outline(&source), format!("{list}{after}"), "{source:?}");
        }
    }
    // Outside an item it is not looked at.
    assert_eq!(outline(&format!(" b\n\n{note}")), "`b` end");
}

#[test]
fn a_conditional_is_settled_in_the_item_after_a_comment() {
    let hidden = "ifdef::nope[]\nsecret\nendif::[]\n";
    let shown = "ifndef::nope[]\nsaid\nendif::[]\n";
    for (first, next, last, expected) in [
        (". a\n", ". b\n", ". c\n", "1.(a, b{}, c) end"),
        ("* a\n", "* b\n", "* c\n", "*(a, b{}, c) end"),
        ("* a\n** b\n", "* c\n", "* d\n", "*(a *(b), c{}, d) end"),
    ] {
        for (conditional, says) in [
            (hidden, ""),
            (shown, " said"),
            ("ifdef::nope[secret]\n", ""),
        ] {
            let source = format!("{first}[comment]\ncheck\n{next}{conditional}{last}\nend\n");
            assert_eq!(outline(&source), expected.replace("{}", says), "{source:?}");
        }
    }
}

#[test]
fn a_conditional_is_settled_in_a_comment_inside_a_block_or_an_item() {
    assert_outlines(&[
        (
            "* a\n+\n////\nifdef::nope[]\n////\nsecret\nendif::[]\n////\n* b\n",
            "*(a, b)",
        ),
        (
            "====\na\n\n////\nifdef::nope[]\n////\n\nsecret\nendif::[]\n////\n\nb\n====\n",
            "{a b}",
        ),
        ("* a\n[comment]\n--\nifdef::nope[secret]\n--\n", "*(a) {}"),
    ]);
}

#[test]
fn an_attribute_under_a_later_item_is_set_after_the_conditionals_there() {
    let asks = "ifdef::x[]\nwrong\nendif::[]\nifndef::x[]\nright\nendif::[]\n\nend\n";
    for (before, list) in [
        ("* a\n+\n----\nc\n----\n:x: y\n\n", "*(a `c`)"),
        ("* z\n* a\n+\n----\nc\n----\n:x: y\n\n", "*(z, a `c`)"),
        (
            ". z\n. y\n. a\n+\n----\nc\n----\n:x: y\n\n",
            "1.(z, y, a `c`)",
        ),
        (
            "t:: z\nu:: a\n+\n----\nc\n----\n:x: y\n\n",
            "::(t: z, u: a `c`)",
        ),
        ("* z\n* a\n+\n--\n:x: 1\n\nc\n--\n\n", "*(z, a {c})"),
    ] {
        let source = format!("{before}{asks}");
        assert_eq!(outline(&source), format!("{list} right end"), "{source:?}");
    }
    // With a value that the header gives it, which the entry does not change.
    let source = "= T\n:os: win\n\n* z\n* a\n+\n----\nx\n----\n:os: linux\n\n\
                  ifeval::[\"{os}\" == \"win\"]\nWindows text.\nendif::[]\n\nend\n";
    let parsed = parse(source);
    assert_eq!(
        outline::outline_of(parsed.document.body()),
        "*(z, a `x`) Windows text. end"
    );
}

#[test]
fn an_attribute_in_an_item_is_set_before_what_comes_after_the_item() {
    assert_outlines(&[
        (
            "a:: b\n+\n:x: y\nc::\nifndef::x[]\nwrong\nendif::[]\nd\n",
            "::(a: b, c: d)",
        ),
        (
            "a:: b\n+\n[comment]\n+\n:x: y\nc::\nifndef::x[]\nwrong\nendif::[]\nd\n",
            "::(a: b, c: d)",
        ),
        (
            "* a\nb\n[NOTE]\n:x: y\n\nifndef::x[before]\nifdef::x[right]\n",
            "*(a b) before right",
        ),
        (
            "* a\n:y: z\n[comment]\n:x: y\n====\nifdef::x[right]\n====\n",
            "*(a :y: z) {right}",
        ),
        (
            "[NOTE]\na:: b\n:x: y\n\n// c\nifdef::x[right]\n",
            "::(a: b) right",
        ),
        // These are the text of the item.
        (
            "* a\n// c\n[square]\n:x: y\n* b\nifdef::x[wrong]\n",
            "*(a :x: y, b)",
        ),
        (
            "a::\n.b\n:x: y\n[[id]]\nifdef::x[]\nwrong\nendif::[]\nc\n",
            "::(a: .b :x: y) c",
        ),
        (
            "* a\nb:: c\n:x: y\n\n[verse]\nifndef::x[]\nwrong\n",
            "*(a ::(b: c))",
        ),
        // The comment goes on behind where it is set.
        (
            "a:: b\n:x: y\n[comment]\nc\nifdef::nope[]\n\n* d\n",
            "::(a: b) *(d)",
        ),
        (
            "a:: b\n:x: y\n[comment]\nifndef::nope[c]\nifdef::nope[]\n\n* d\n",
            "::(a: b) *(d)",
        ),
    ]);
}

#[test]
fn a_line_that_only_looks_like_an_attribute_sets_none() {
    assert_outlines(&[
        (
            "----\n\nifndef::nope[:x: y]\nifdef::x[wrong]\nz\n----\n",
            "`:x: y/z`",
        ),
        (
            "a::\n\nifndef::nope[:x: y]\nifdef::x[wrong]\n",
            "::(a: :x: y)",
        ),
        (
            "[quote]\na::\n\n:x: y\nifdef::x[]\n* wrong\nendif::[]\n",
            "::(a: :x: y)",
        ),
    ]);
}

#[test]
fn text_after_a_comment_under_an_item_is_still_the_text_of_the_item() {
    assert_outlines(&[
        ("* a\n[comment]\nb\n+\nc\n", "*(a c)"),
        ("* a\n[comment]\nb\n+\nc\nd:: e\n", "*(a c d:: e)"),
        (
            "* a\n[comment]\nb\n+\n[comment]\n--\nx\n--\n+\nc\n. d\n",
            "*(a c . d)",
        ),
        ("* a\n[comment]\nb\n\n+\n////\nx\n////\nc\n", "*(a c)"),
        ("* a\nb::\n\n+\n////\n\nc\n", "*(a ::(b: ) c)"),
        ("* a\n[[id]]\n+\n////\nx\n////\n+\nb\n", "*(a b)"),
    ]);
}

#[test]
fn a_note_or_a_quotation_after_a_comment_under_an_item_is_no_text_of_it() {
    let quote = "\"b c\"\n-- d\n";
    for (block, expected) in [
        ("NOTE: b\n", "!(b)"),
        ("TIP: b\nc\n", "!(b c)"),
        ("IMPORTANT:\tb\n", "!(b)"),
        (".t\nWARNING: b\n", "\"t\" !(b)"),
        (quote, "«b c»"),
        ("> b\n", "«b»"),
    ] {
        for (above, around) in [
            ("* a\n[comment]\nx\n+\n", "*(a {}, z)"),
            ("* a\n[comment]\nx\n\n+\n", "*(a {}, z)"),
            ("* a\n[comment]\nx\n+\n\n", "*(a {}, z)"),
            ("* a\n\n+\n[comment]\nx\n+\n", "*(a {}, z)"),
            ("* a\n+\n[comment]\n--\nx\n--\n+\n", "*(a {}, z)"),
            (
                "* a\n[comment]\nx\nifdef::y[]\ny\nendif::[]\n+\n",
                "*(a {}, z)",
            ),
            ("* a\n** b\n[comment]\nx\n+\n", "*(a *(b {}, z))"),
            (". a\n[comment]\nx\n+\n", "1.(a {}, z)"),
            ("a::\n\n\n[comment]\nx\n+\n", "::(a: {}, z: )"),
        ] {
            let next = match around {
                _ if around.starts_with("::") => "z::\n",
                _ if around.contains("*(b") => "** z\n",
                _ if around.starts_with('1') => ". z\n",
                _ => "* z\n",
            };
            let source = format!("{above}{block}{next}");
            let expected = around.replace("{}", expected);
            assert_eq!(outline(&source), expected, "{source:?}");
        }
    }
    // It is text where nothing says otherwise, as it is without the comment.
    assert_outlines(&[
        ("* a\n[comment]\nx\n+\nNOTE:b\n", "*(a NOTE:b)"),
        ("* a\n[comment]\nx\n+\n\"b\"\nc\n", "*(a \"b\" c)"),
        ("* a\nNOTE: b\n", "*(a NOTE: b)"),
    ]);
}

#[test]
fn an_attribute_in_a_comment_under_an_item_is_not_set_after_a_continuation() {
    let after = "* d\nifdef::x[]\nwrong\nendif::[]\ne\n";
    assert_outlines(&[
        (
            &format!(". a\n[comment]\n+\n:x: y\n====\nb\n====\n* c\n\n[comment]\n{after}"),
            "1.(a {b} *(c)) *(d e)",
        ),
        (
            &format!(". a\n[comment]\n\n+\n:x: y\n====\nb\n====\n* c\n\n{after}"),
            "1.(a {b} *(c, d e))",
        ),
    ]);
}

#[test]
fn a_comment_after_a_term_with_no_text_leaves_the_term_alone() {
    for (block, expected) in [
        ("== b\n\nc\n", "= b c"),
        ("b\n", "b"),
        ("NOTE: b\n", "!(b)"),
        ("<<<\n", "<<<"),
        (".t\nb\n", "\"t\" b"),
        ("\"b c\"\n-- d\n", "«b c»"),
        (".t\n----\nb\n----\n", "\"t\" `b`"),
    ] {
        for (above, around) in [
            ("a::\n\n[comment]\nx\n\n", "::(a: )"),
            ("a::\n\n\n[comment]\nx\n\n", "::(a: )"),
            ("a::\n\n\n\n[comment]\nx\n\n\n", "::(a: )"),
            ("a:: b\nc::\n\n\n[comment]\nx\n\n", "::(a: b, c: )"),
            (
                "a::\n\n\n[comment]\nx\nifdef::y[]\ny\nendif::[]\n\n",
                "::(a: )",
            ),
            ("* a\nb::\n\n+\n[comment]\nx\n\n", "*(a ::(b: ))"),
        ] {
            let source = format!("{above}{block}");
            let expected = format!("{around} {expected}");
            assert_eq!(outline(&source), expected, "{source:?}");
        }
    }
    for (block, construct) in [
        ("|===\n|b\n|===\n", "table"),
        ("toc::[]\n", "table of contents"),
        ("image::b.png[]\n", "image, video or audio block"),
    ] {
        let source = format!("a::\n\n\n[comment]\nx\n\n{block}");
        assert_eq!(outline(&source), "::(a: )", "{source:?}");
        assert_eq!(skipped(&source), [(construct.to_owned(), 9)], "{source:?}");
    }
}

#[test]
fn what_comes_after_a_comment_stays_in_the_item_it_is_in() {
    let comment = "////\nx\n////\n";
    for (source, expected) in [
        ("a:: b\n* c\n+\n{}+\n{}d\n", "::(a: b *(c d))"),
        ("* a\n. b\n+\n{}// x\nc:: d\n", "*(a 1.(b ::(c: d)))"),
        ("* a\n** b\n{}", "*(a *(b))"),
        (". a\n* b\n+\n{}[comment]\n+\n* c\n", "1.(a *(b, c))"),
        (". a\n* b\n+\n{}.x\n* c\n", "1.(a *(b, c))"),
        ("* a\n[source]\n+\n{}:x: y\nb:: c\n", "*(a ::(b: c))"),
        ("** a\n[comment]\n+\n{}[square]\n- b\n", "*(a square(b))"),
        (". a\n[comment]\n+\n{}+\n[comment]\n* b\n", "1.(a *(b))"),
        (
            "a::: b\n+\n c\n{}* d\n{}+\n{}a::: e\n",
            "::(a: b `c` *(d), a: e)",
        ),
        (". a\n+\n[comment]\nb\n====\nc\n====\n", "1.(a) {c}"),
    ] {
        let source = source.replace("{}", comment);
        assert_eq!(outline(&source), expected, "{source:?}");
    }
}

#[test]
fn a_term_is_text_in_a_verse_with_substitutions() {
    assert_outlines(&[
        (
            "a:: b\n[verse,subs=attributes]\n.c\nd:: e\n",
            "::(a: b) \"c\" «d:: e»",
        ),
        (
            "a:: b\n[verse,subs=attributes]\nd\n  e:: f\n",
            "::(a: b) «d\ne:: f»",
        ),
    ]);
}

#[test]
fn a_second_continuation_at_the_end_of_a_term_is_not_set() {
    assert_outlines(&[
        ("* a\nb::\n+\n+\n\nc\n", "*(a ::(b: )) c"),
        ("a::\n+\n+\n\nb\n", "::(a: ) b"),
    ]);
}

#[test]
fn what_is_declared_where_no_block_comes_changes_nothing_after_it() {
    assert_outlines(&[
        (
            "* a\nb::\n[comment]\n:x: y\n* c\n\nd\n",
            "*(a ::(b: ), c) d",
        ),
        (
            "** a\nb::\n[comment]\n:x: y\n* c\n\nd\n",
            "*(a ::(b: ) *(c)) d",
        ),
        ("a::\n\n\n[source]\n[verse]\n:!p:\n", "::(a: )"),
        (". a\nb::\n[verse]\n\n:x: y\n* c\n", "1.(a ::(b: )) *(c)"),
        (
            ". a\nb::: c\n\n+\n[[id]]\n////\nd\n////\n====\ne\n====\n",
            "1.(a ::(b: c)) {e}",
        ),
        // A title right under a term is text, with a comment above it as well.
        ("a::\n// b\n+\n.c\n\nd\n", "::(a: .c d)"),
        ("a::\n// b\n+\n.c\n* d\n", "::(a: .c *(d))"),
    ]);
}

#[test]
fn a_conditional_is_settled_where_code_looks_like_a_comment() {
    assert_outlines(&[
        (
            "----\n[comment]\nx\nifdef::nope[]\nb\nendif::[]\n\\ifdef::x[]\n----\n",
            "`[comment]/x/ifdef::x[]`",
        ),
        (
            "----\n//////////\nint x;\nifdef::nope[]\nb\nendif::[]\n----\n\n\
             ifdef::nope[]\nc\nendif::[]\nd\n",
            "`///////////int x;` d",
        ),
        (
            "[source]\na\n////\nifdef::nope[]\nb\nendif::[]\nc\n\nd\n",
            "`a//////c` d",
        ),
        (
            "--\na\n\n[comment]\n--\n++++\nifdef::nope[]\nb\nendif::[]\nc\n++++\n",
            "{a} `c`",
        ),
        ("[comment]\n<<<\nifdef::nope[]\nb\nendif::[]\nc\n", "<<< c"),
        (
            "[comment]\n// x\n[listing]\n----\nifdef::nope[]\nb\nendif::[]\nc\n----\n",
            "`c`",
        ),
    ]);
}

#[test]
fn a_conditional_asks_for_the_attributes_set_before_it() {
    let asks = "ifdef::x[]\na\nendif::[]\nifndef::x[]\nb\nendif::[]\n";
    for (before, expected) in [
        ("== H\n:x: y\n", "= H a"),
        ("----\nc\n----\n:x: y\n", "`c` a"),
        ("// c\n:x: y\n", "a"),
        // It is code, or text.
        ("----\n\n:x: y\n----\n", "`:x: y` b"),
        ("c\n:x: y\n\n", "c :x: y b"),
        // The conditionals in a block are settled before the attributes are set.
        ("====\n:x: y\nifdef::x[c]\n\nd\n====\n", "{d} a"),
        ("====\nc\n\n:x: y\nifdef::x[d]\n====\n", "{c} a"),
        ("* c\n+\n:x: y\nd\n\nifdef::x[* e]\n* f\n", "*(c d, f a)"),
        ("* c\n+\n:x: y\nd\n\ne\n", "*(c d) e a"),
        ("c:: d\n:x: y\nifdef::x[e]\n\n====\n====\n", "::(c: d) {} a"),
        // What a conditional leaves out is nothing above an attribute.
        ("ifdef::nope[]\nc\nendif::[]\n:x: y\n\n", "a"),
        ("ifdef::nope[]\n----\nendif::[]\n:x: y\n\n", "a"),
        (
            "ifdef::nope[]\n:x: z\nendif::[]\nifndef::nope[]\n:x: y\nendif::[]\n\n",
            "a",
        ),
        ("ifndef::nope[]\nc\nendif::[]\n:x: y\n\n", "c :x: y b"),
        ("[verse]\nifdef::nope[]\nc\nendif::[]\n:x: y\n\n", "«a»"),
        // After what stands there is text.
        ("+\n:x: y\n\n", "+ :x: y b"),
        ("c::\n\n:x: y\n\n====\n====\n", "::(c: :x: y) {} b"),
    ] {
        assert_eq!(outline(&format!("{before}{asks}")), expected, "{before:?}");
    }
    // Without a title too, where the parser would have a header.
    for (source, expected) in [
        ("a\n:x: y\n\nifdef::x[b]\nc\n", "a :x: y c"),
        ("* a\n:x: y\nifdef::x[b]\nc\n", "*(a :x: y c)"),
        (":x: y\na\nifdef::x[b]\nc\n", "a b c"),
    ] {
        let parsed = parse(source);
        assert_eq!(
            outline::outline_of(parsed.document.body()),
            expected,
            "{source:?}"
        );
    }
}

#[test]
fn what_marks_a_line_as_text_is_never_printed() {
    let header = ":v: val\n";
    for (source, expected) in [
        ("[pass]\n+\nb\n", "+ b"),
        ("* a\n+\n[subs=none]\n+\nb\n* c\n", "*(a b, c)"),
        ("* a\n+\n[subs=none]\n+\n* b\n", "*(a, b)"),
        ("[subs=none]\n+\nb {v}\n", "+ b {v}"),
        (
            "[verse,subs=none]\na\n* b {v}\n.c\n\nd\n",
            "«a\n* b {v}\n.c» d",
        ),
        (
            "* a\n+\n \\include::x.adoc[]\n[square]\n* b\n",
            "*(a `\\include::x.adoc[]` square(b))",
        ),
    ] {
        assert_eq!(outline_with(header, source), expected, "{source:?}");
    }
    // Not even where the author has the same name for something.
    assert_eq!(
        outline_with(":textmark0: mine\n", "+\n{textmark0} {textmark1}\n"),
        "+ mine {textmark1}"
    );
}

#[test]
fn a_byte_order_mark_is_not_part_of_the_first_line() {
    let parsed = parse("\u{feff}* a\n+\npara\n* b\n{nope}\n");
    assert_eq!(parsed.skipped[0].location.line, 5);
    assert_eq!(
        format!("{:?}", parsed.document.body()),
        format!("{:?}", parse("* a\n+\npara\n* b\n{nope}\n").document.body())
    );
}

#[test]
fn a_table_left_open_prints_no_delimiter() {
    for (source, expected, line) in [
        ("para\n|===\n| a\n", "para", 4),
        ("* a\n|===\n| a\n", "*(a)", 4),
        ("* a\n+\npara\n|===\n| a\n", "*(a para)", 6),
        ("para\n\n,===\na\n", "para", 5),
    ] {
        assert_eq!(outline(source), expected, "{source:?}");
        assert_eq!(skipped(source), [("table".to_owned(), line)], "{source:?}");
    }
}

#[test]
fn code_has_no_blank_lines_at_its_ends() {
    assert_outlines(&[
        ("----\n\n\nx\n\ny\n\n----\n", "`x//y`"),
        ("----\n\nx\n", "`x`"),
        ("....\n\n  x\n....\n", "`  x`"),
    ]);
}

#[test]
fn each_line_that_is_passed_over_is_reported_once() {
    let reported = |construct: &str, line| (construct.to_owned(), line);
    assert_eq!(
        skipped("* a\n\n[NOTE]\n* b\n* c\n"),
        [reported(r#"list style "NOTE""#, 5)]
    );
    assert_eq!(
        skipped("* a\n\n[.foo]\n\n[.foo]\n* b\n"),
        [reported(r#"role "foo""#, 5), reported(r#"role "foo""#, 7)]
    );
    assert_eq!(
        skipped("[%x]\n[%x]\nb\n"),
        [reported(r#"option "x""#, 3), reported(r#"option "x""#, 4)]
    );
    // Two in a line are two things to say.
    assert_eq!(skipped("a footnote:[b] c footnote:[d]\n").len(), 2);
}

#[test]
fn a_report_names_the_line_that_asks_for_it() {
    let reported = |construct: &str, line| (construct.to_owned(), line);
    let unset = r#"reference to attribute "nope", which is not set"#;
    for (source, expected) in [
        (
            "====\n* a\n.b {nope}\n c {nope}\n====\n",
            vec![reported(unset, 5), reported(unset, 6)],
        ),
        (
            "[square]\n[style]\n* a\n",
            vec![reported(r#"list style "style""#, 4)],
        ),
        (
            "====\n* a\n[horizontal]\n* b\n====\n",
            vec![reported(r#"block style "horizontal""#, 5)],
        ),
        (
            ".Title\n[style]\n== H\n\na\n",
            vec![
                reported(r#"title "Title""#, 3),
                reported(r#"section style "style""#, 4),
            ],
        ),
    ] {
        let mut skipped = skipped(source);
        skipped.sort_by_key(|(_, line)| *line);
        assert_eq!(skipped, expected, "{source:?}");
    }
}

#[test]
fn a_report_names_the_line_whatever_the_conditionals_leave_out() {
    let kept = "ifndef::nope[]\na\nendif::[]\n\n";
    let left_out = "ifdef::nope[]\nb\nendif::[]\n\n";
    let lines = |source: &str| -> Vec<u32> {
        let mut lines: Vec<u32> = (skipped(source).into_iter().map(|(_, line)| line)).collect();
        lines.sort_unstable();
        lines
    };
    assert_eq!(lines(&format!("{kept}{left_out}{{nope}}\n")), [11]);
    assert_eq!(
        lines(&format!("{kept}{left_out}* a\n+\nb {{nope}}\n")),
        [13]
    );
    assert_eq!(
        lines(&format!("{left_out}[%x]\nc\n\n{kept}[%y]\nd\n")),
        [7, 14]
    );
    assert_eq!(lines("ifndef::nope[{nope}]\n\n[%x]\na\n"), [3, 5]);
    assert_eq!(lines("include::x.adoc[]\n\n[%x]\na\n"), [3, 5]);
}

/// The body of `source` as [`outline`] gives it, settling its conditionals at
/// most `rounds` times.
fn outline_in_rounds(body: &str, rounds: usize) -> String {
    let limits = DocumentLimits {
        conditional_rounds: rounds,
        ..DocumentLimits::default()
    };
    let parsed = AsciidocParser::new()
        .parse(
            &format!("= T\n\n{body}"),
            "book.adoc",
            Date::new(2026, 8, 16).unwrap(),
            &limits,
        )
        .expect("the source parses");
    outline::outline_of(parsed.document.body())
}

#[test]
fn the_conditionals_are_settled_as_many_times_as_the_limit_allows() {
    // A conditional takes `[comment]` out only once the one before it is
    // settled, so the last one is settled in the second round.
    let source = ":nope: 1\nifdef::nope[]\n[comment]\nifdef::nope[x]\n+\nifndef::nope[]\n";

    assert_eq!(outline_in_rounds(source, 1), "+ ifndef::nope[]");
    assert_eq!(outline_in_rounds(source, 2), "+");
    assert_eq!(
        outline_in_rounds(source, DocumentLimits::default().conditional_rounds),
        "+"
    );
    assert_eq!(outline(source), "+");
}
