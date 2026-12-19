//! What a theme asks of blocks, where the reference corpus cannot show it:
//! themes that are not the default, and what the end of a page does to a block.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use adocpdf_core::block_look::Border;
use adocpdf_core::look::VerticalAlignment;
use adocpdf_core::presentation::Alignment;
use adocpdf_core::style::{Color, Distance, Edges, LineStyle, RuleStyle, TextChange};
use layout::{Page, Shape, changed};

const RED: Color = Color::rgb(0xFF, 0, 0);

/// The left and right edges of the text of the default theme.
const SIDES: (f64, f64) = (48.24, 547.04);

/// The foot of the text of the default theme.
const FOOT: f64 = 793.65;

fn pt(points: f64) -> Distance {
    Distance::from_points(points).unwrap()
}

fn same(one: f64, other: f64) -> bool {
    (one - other).abs() < 0.02
}

/// What is drawn on `page` in `color`.
fn drawn<'a>(page: &'a Page, color: &str) -> Vec<&'a Shape> {
    page.shapes
        .iter()
        .filter(|shape| shape.color == color)
        .collect()
}

const fn border(widths: Edges, style: LineStyle) -> Border {
    Border {
        widths,
        color: RED,
        style,
    }
}

const fn all(width: Distance) -> Edges {
    Edges {
        top: width,
        right: width,
        bottom: width,
        left: width,
    }
}

#[test]
fn a_border_is_drawn_in_the_style_its_theme_names() {
    for (style, strokes, dashed) in [
        (LineStyle::Solid, vec![3.0], false),
        (LineStyle::Dashed, vec![3.0], true),
        (LineStyle::Dotted, vec![3.0], true),
        (LineStyle::Double, vec![1.0, 1.0], false),
    ] {
        let themes = changed(|look| look.example.frame.border = Some(border(all(pt(3.0)), style)));
        let pages = layout::render_with("====\nInside.\n====\n", &themes);
        let lines = drawn(&pages[0], "FF0000");

        let widths: Vec<_> = lines.iter().map(|line| line.stroke.unwrap()).collect();
        assert_eq!(widths, strokes, "{style:?}");
        assert!(lines.iter().all(|line| line.dashed == dashed), "{style:?}");
        let text = layout::run_containing(&pages[0], "Inside.");
        assert!(
            same(text.x, SIDES.0 + 12.0),
            "the text stays in its place, not at {} for {style:?}",
            text.x
        );
    }
}

#[test]
fn a_border_is_as_thick_on_each_side_as_its_theme_says() {
    let widths = Edges {
        top: pt(1.0),
        bottom: pt(4.0),
        ..Edges::default()
    };
    let themes = changed(|look| {
        look.example.frame.border = Some(border(widths, LineStyle::Solid));
        look.example.frame.radius = Distance::ZERO;
    });
    let pages = layout::render_with("====\nInside.\n====\n", &themes);
    let mut lines = drawn(&pages[0], "FF0000");
    lines.sort_by(|one, other| one.place[1].total_cmp(&other.place[1]));

    let [above, below] = lines.as_slice() else {
        panic!("two lines and not {lines:?}");
    };
    for (line, width) in [(above, 1.0), (below, 4.0)] {
        assert!(
            same(line.stroke.unwrap_or(line.place[3]), width),
            "{line:?}"
        );
        assert!(line.place[2] > 498.0, "across the whole width: {line:?}");
    }
}

/// The lines a quotation's rule in `style` draws.
fn quotation_rule(style: LineStyle) -> Vec<Shape> {
    let themes = changed(|look| {
        look.quote.bar = Some(RuleStyle {
            width: pt(6.0),
            color: RED,
            style,
        });
    });
    let pages = layout::render_with("[quote]\n____\nInside.\n____\n", &themes);
    drawn(&pages[0], "FF0000").into_iter().cloned().collect()
}

#[test]
fn a_quotation_with_a_double_rule_has_one_line_as_the_reference_draws_it() {
    let double = quotation_rule(LineStyle::Double);

    assert_eq!(double.len(), 1, "{double:?}");
    assert_eq!(double, quotation_rule(LineStyle::Solid));
    assert!(
        same(double[0].stroke.unwrap_or(double[0].place[2]), 6.0),
        "{double:?}"
    );
}

/// The lines between an admonition's label and its text in `style`, 3 points
/// wide, and where the text begins.
fn column_rule(style: LineStyle) -> (Vec<Shape>, f64) {
    let themes = changed(|look| {
        look.admonition.rule = Some(RuleStyle {
            width: pt(3.0),
            color: RED,
            style,
        });
    });
    let pages = layout::render_with("NOTE: Inside.\n", &themes);
    let mut lines: Vec<Shape> = drawn(&pages[0], "FF0000").into_iter().cloned().collect();
    lines.sort_by(|one, other| one.place[0].total_cmp(&other.place[0]));
    (lines, layout::run_containing(&pages[0], "Inside.").x)
}

#[test]
fn an_admonition_with_a_double_rule_has_two_lines_as_thick_as_it_twice_that_apart() {
    let (solid, text) = column_rule(LineStyle::Solid);
    let (double, beside) = column_rule(LineStyle::Double);

    let [one] = solid.as_slice() else {
        panic!("one line and not {solid:?}");
    };
    let [left, right] = double.as_slice() else {
        panic!("two lines and not {double:?}");
    };
    for line in [left, right] {
        assert!(same(line.stroke.unwrap_or(line.place[2]), 3.0), "{line:?}");
        assert!(same(line.place[3], one.place[3]), "as tall: {line:?}");
    }
    assert!(
        same(left.place[0], one.place[0] - 3.0),
        "{left:?} and {one:?}"
    );
    assert!(
        same(right.place[0], one.place[0] + 3.0),
        "{right:?} and {one:?}"
    );
    assert!(same(beside, text), "the text stays where it was");
}

#[test]
fn a_thematic_break_can_be_a_double_line() {
    let themes = changed(|look| {
        look.thematic_break.rule = Some(RuleStyle {
            width: pt(6.0),
            color: RED,
            style: LineStyle::Double,
        });
    });
    let pages = layout::render_with("Above.\n\n'''\n\nBelow.\n", &themes);
    let lines = drawn(&pages[0], "FF0000");

    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines.iter().all(|line| line.stroke == Some(2.0)));
}

/// A listing of eighty lines that begins halfway down a page.
fn long_listing() -> String {
    let before = "Line.\n\n".repeat(16);
    let code: Vec<_> = (1..=80).map(|row| format!("row {row}")).collect();
    format!("{before}----\n{}\n----\n", code.join("\n"))
}

#[test]
fn a_long_listing_is_in_its_box_on_every_page() {
    let pages = layout::render(&long_listing());
    let boxes: Vec<_> = pages.iter().map(|page| drawn(page, "F5F5F5")).collect();

    assert_eq!(pages.len(), 3);
    for (page, boxes) in pages.iter().zip(&boxes) {
        let background = boxes
            .iter()
            .find(|shape| shape.stroke.is_none())
            .expect("a background on each page");
        let [left, top, width, height] = background.place;
        assert!(same(left, SIDES.0) && same(left + width, SIDES.1));
        for row in page.runs.iter().filter(|run| run.text.starts_with("row")) {
            assert!(
                row.y - row.size > top - 2.0 && row.y < top + height,
                "{:?} at {} is in none of {:?}",
                row.text,
                row.y,
                background.place
            );
        }
    }
    for (page, boxes) in boxes[..2].iter().enumerate() {
        let [_, top, _, height] = boxes[0].place;
        assert!((top + height - FOOT).abs() < 0.5, "to the foot of {page}");
    }
    for boxes in &boxes[1..] {
        assert!(same(boxes[0].place[1], 36.0), "from the top on");
    }
    let rows: usize = pages
        .iter()
        .map(|page| page.text().matches("row").count())
        .sum();
    assert_eq!(rows, 80);
}

#[test]
fn the_edges_where_a_page_divides_a_box_are_dashed() {
    let pages = layout::render(&long_listing());
    let dashes: Vec<Vec<f64>> = pages
        .iter()
        .map(|page| {
            let lines = page.shapes.iter().filter(|shape| shape.dashed);
            lines.map(|line| line.place[1]).collect()
        })
        .collect();

    let [first, middle, last] = dashes.as_slice() else {
        panic!("three pages and not {dashes:?}");
    };
    assert!(
        first.len() == 1 && (first[0] - FOOT).abs() < 0.5,
        "{first:?}"
    );
    assert_eq!(middle.len(), 2, "{middle:?}");
    assert!(last.len() == 1 && (last[0] - 36.0).abs() < 0.5, "{last:?}");
}

#[test]
fn an_admonition_over_two_pages_has_one_label_and_its_rule_on_both() {
    let body = "A paragraph of the note.\n\n".repeat(40);
    let pages = layout::render(&format!("[NOTE]\n====\n{body}====\n"));

    assert_eq!(pages.len(), 2);
    let labels = pages
        .iter()
        .flat_map(|page| &page.runs)
        .filter(|run| run.text == "NOTE")
        .count();
    assert_eq!(labels, 1);
    let rules: Vec<_> = pages
        .iter()
        .map(|page| drawn(page, "EEEEEE"))
        .inspect(|rules| assert_eq!(rules.len(), 1, "{rules:?}"))
        .map(|rules| rules[0].place)
        .collect();
    assert!(same(rules[0][0], rules[1][0]), "the same rule: {rules:?}");
    assert!((rules[0][1] + rules[0][3] - FOOT).abs() < 0.5, "{rules:?}");
    let second = layout::run_containing(&pages[1], "A paragraph");
    assert!(second.x > rules[1][0], "the text is behind it");
}

#[test]
fn a_theme_can_set_the_label_of_warnings_apart() {
    let themes = changed(|look| {
        look.admonition.kinds.warning = TextChange {
            color: Some(RED),
            ..TextChange::default()
        };
    });
    let pages = layout::render_with("WARNING: One.\n\nNOTE: Two.\n", &themes);
    let color = |text| layout::run_containing(&pages[0], text).color.clone();

    assert_eq!(color("WARNING"), "FF0000");
    assert_eq!(color("NOTE"), "333333");
    assert_eq!(color("One."), "333333");
}

#[test]
fn a_theme_can_put_labels_elsewhere_in_a_wider_column() {
    let source = "[TIP]\n====\nOne.\n\nTwo.\n\nThree.\n====\n";
    let of = |place, alignment| {
        let themes = changed(|look| {
            look.admonition.label_place = place;
            look.admonition.label_alignment = alignment;
            look.admonition.label_min_width = pt(100.0);
        });
        let pages = layout::render_with(source, &themes);
        let label = layout::run_containing(&pages[0], "TIP").clone();
        let text = layout::run_containing(&pages[0], "One.").clone();
        assert!(
            (135.0..161.0).contains(&(text.x - SIDES.0)),
            "the text is beside the wide column, at {}",
            text.x
        );
        (label.x, label.y)
    };
    let top = of(VerticalAlignment::Top, Alignment::Left);
    let middle = of(VerticalAlignment::Middle, Alignment::Center);
    let bottom = of(VerticalAlignment::Bottom, Alignment::Right);

    assert!(top.1 < middle.1 && middle.1 < bottom.1);
    assert!(top.0 < middle.0 && middle.0 < bottom.0);
}

#[test]
fn a_quotation_says_only_what_it_is_told_of_its_source() {
    let cite = |source: &str| {
        let pages = layout::render(source);
        let lines = pages[0].line_texts();
        assert_eq!(lines[0], "Inside.");
        lines.get(1).cloned()
    };

    assert_eq!(cite("[quote]\n____\nInside.\n____\n"), None);
    assert_eq!(
        cite("[quote, Ann, A Work]\n____\nInside.\n____\n").as_deref(),
        Some("— Ann, A Work")
    );
    assert_eq!(
        cite("[quote, Ann]\n____\nInside.\n____\n").as_deref(),
        Some("— Ann")
    );
    assert_eq!(
        cite("[quote, , A Work]\n____\nInside.\n____\n"),
        None,
        "a work alone is not named"
    );
}

/// The sizes and the lines of a listing made to fit.
fn fitted(code: &str) -> (Vec<f64>, Vec<String>) {
    let pages = layout::render(&format!("[%autofit]\n----\n{code}\n----\n"));
    for run in &pages[0].runs {
        assert!(run.right() < SIDES.1 - 10.0, "{run:?} is in the box");
    }
    let mut sizes: Vec<_> = pages[0].runs.iter().map(|run| run.size).collect();
    sizes.dedup();
    (sizes, pages[0].line_texts())
}

/// `words` words of ten characters with the space after each.
fn line_of(words: usize) -> String {
    vec!["012345678"; words].join(" ")
}

#[test]
fn a_line_slightly_too_long_makes_its_listing_smaller() {
    // 476.8 points hold 86 characters in the usual size.
    let (sizes, lines) = fitted(&format!("{}\nshort", line_of(9) + "01234"));

    assert_eq!(lines.len(), 2, "each on one line: {lines:?}");
    let [size] = sizes.as_slice() else {
        panic!("one size and not {sizes:?}");
    };
    assert!((9.0..11.0).contains(size), "{size}");
}

#[test]
fn a_line_far_too_long_wraps_in_the_least_size() {
    let least = layout::built_in_themes()
        .default_theme()
        .look()
        .code
        .least_size
        .unwrap()
        .points();
    let (sizes, lines) = fitted(&line_of(40));

    assert_eq!(sizes, [least]);
    assert!(lines.len() > 1);
}

#[test]
fn lines_that_fit_are_as_they_would_be_without_the_option() {
    let places = |option: &str| {
        let pages = layout::render(&format!("{option}----\none\n  two\n----\n\nAfter.\n"));
        let runs = pages[0].runs.iter();
        runs.map(|run| (run.text.clone(), run.x, run.y, run.size))
            .collect::<Vec<_>>()
    };

    assert_eq!(places("[%autofit]\n"), places(""));
}

#[test]
fn a_term_with_no_room_for_its_description_begins_the_next_page() {
    let mut apart = 0;
    let mut moved = 0;
    for lines in 1..=14 {
        // Each space is a little lower than the one before, down to the foot.
        let source = format!(
            "{}----\n{}\n----\n\nTerm:: The description.\n",
            "Line.\n\n".repeat(21),
            "x\n".repeat(lines).trim_end()
        );
        let pages = layout::render(&source);
        let page_of = |text: &str| pages.iter().position(|page| page.text().contains(text));
        apart += usize::from(page_of("Term") != page_of("The description."));
        moved += usize::from(page_of("Term") == Some(1));
    }

    assert_eq!(apart, 0, "a term is never left behind");
    assert!(moved > 0 && moved < 14, "{moved} begin a page");
}

#[test]
fn a_theme_sets_the_markers_of_lists_and_not_their_text() {
    let red = || TextChange {
        color: Some(RED),
        ..TextChange::default()
    };
    let themes = changed(|look| {
        look.list.numeral = red();
        look.list.markers.disc = red();
        look.list.markers.checked = red();
        look.list.item_spacing = pt(40.0);
    });
    let pages = layout::render_with(
        "* One\n* Two\n\n. First\n\n//-\n\n* [x] Done\n* [ ] Open\n",
        &themes,
    );
    let color = |text| layout::run_containing(&pages[0], text).color.clone();

    for marker in ["•", "1.", "☑"] {
        assert_eq!(color(marker), "FF0000", "{marker}");
    }
    for text in ["One", "First", "Done", "☐"] {
        assert_eq!(color(text), "333333", "{text}");
    }
    let y = |text| layout::run_containing(&pages[0], text).y;
    assert!(y("Two") - y("One") > 50.0, "the items are further apart");
}

/// Blocks inside one another as a long guide might hold them: an example
/// with a sidebar, a list in it, a quotation in an item, and so on down to a
/// note, eight levels in all. The engine can box only so many inside one
/// another, and this is more than that.
const NESTED: &str = "\
====
Level 1.

****
Level 2.

* Level 3.
+
____
Level 4.

=====
Level 5.

*****
Level 6.

[NOTE]
======
Level 7.

______
Level 8.

Innermost.
______
======
*****
=====
____
****
====
";

#[test]
fn blocks_nested_beyond_what_can_be_boxed_still_have_their_text() {
    let nested = 8;
    let markup = layout::markup(NESTED);
    let boxed = markup.matches("grid(columns: (100%,), ").count();
    assert!(
        boxed < nested,
        "{boxed} of {nested} are boxed; the fixture no longer goes past what can be"
    );

    let pages = layout::render(NESTED);
    let lines: Vec<String> = pages
        .iter()
        .flat_map(Page::line_texts)
        .map(|line| line.trim().to_owned())
        .collect();

    assert!(lines.iter().any(|line| line == "Innermost."), "{lines:?}");
    for depth in 1..=8 {
        let text = format!("Level {depth}.");
        assert!(
            lines.iter().any(|line| line.ends_with(&text)),
            "{text} in {lines:?}"
        );
    }
    assert_eq!(
        lines.iter().filter(|line| line.contains("NOTE")).count(),
        1,
        "{lines:?}"
    );
}

#[test]
fn the_fourth_admonition_inside_one_another_has_its_label_above_its_text() {
    let mut source = "Level 4.".to_owned();
    for depth in (1..=3).rev() {
        let fence = "=".repeat(4 + depth);
        source = format!("Level {depth}.\n\n[NOTE]\n{fence}\n{source}\n{fence}");
    }
    let source = format!("[NOTE]\n====\n{source}\n====\n");
    let pages = layout::render(&source);
    let page = &pages[0];
    let labels: Vec<_> = page
        .runs
        .iter()
        .filter(|run| run.text.contains("NOTE"))
        .collect();
    let text = |depth: u8| layout::run_containing(page, &format!("Level {depth}."));

    assert_eq!(labels.len(), 4, "{labels:?}");
    for depth in 1..=3 {
        let beside = labels
            .iter()
            .filter(|label| label.right() < text(depth).x)
            .count();
        assert!(beside >= usize::from(depth), "level {depth}: {labels:?}");
    }
    let fourth = text(4);
    assert!(
        labels
            .iter()
            .any(|label| (label.x - fourth.x).abs() < 0.01 && label.y < fourth.y),
        "{labels:?} {fourth:?}"
    );
}
