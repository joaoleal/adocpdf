//! Writing the pages themselves: their size and colour, what numbers them, the
//! foot of each, and the table of contents, which is about pages too.

use std::fmt::Write as _;

use adocpdf_core::look::{ContentsLook, FooterLook, HeadingRank, VerticalAlignment};
use adocpdf_core::style::{Color, Factor, TextStyle};
use adocpdf_core::theme::Theme;
use adocpdf_domain::document_plan::{PageMark, PageStart, Pagination};

use crate::markup::string_literal;
use crate::style::{Arguments, Styles, color, half_leading, listed, points, strokes_across};

/// What stands between the dots of the contents and a page number: a space a
/// quarter as large as the dots. No key of a theme changes it, in Asciidoctor
/// PDF either.
const SPACER_SIZE: f64 = 0.25;

/// What the page numbers of the contents are given room for.
const WIDEST_NUMBER: &str = "000";

/// The label the engine can find `mark` by.
pub(crate) const fn label_of(mark: PageMark) -> &'static str {
    match mark {
        PageMark::Count => "count",
        PageMark::Footer => "footer",
    }
}

/// An expression for the page something starts at, or `none` if it never does.
fn first_page(start: PageStart, mark: PageMark) -> String {
    if start.marked {
        format!(
            "query(<{}>).map(it => it.location().page() + {}).at(0, default: none)",
            label_of(mark),
            start.skipped
        )
    } else {
        format!("1 + {}", start.skipped)
    }
}

/// Writes what numbers the pages: a function that gives a page's number and how
/// to write it, which the footer and the table of contents both ask, and a
/// function that draws the footer.
///
/// The footer is the document's. It names everything about its text, so a
/// section set in another theme leaves it as it is.
pub(crate) fn pagination(
    out: &mut String,
    pagination: Pagination,
    theme: &Theme,
    styles: &Styles<'_>,
) {
    let _ = writeln!(
        out,
        "#let folio(at) = {{\n  let first = {}\n  \
         if first != none and at >= first {{ (\"1\", at - first + 1) }} \
         else {{ (\"i\", at) }}\n}}",
        first_page(pagination.counted_from, PageMark::Count)
    );
    let look = &theme.look().footer;
    let drawn = pagination
        .footer_from
        .filter(|_| look.height.points() > 0.0)
        .map(|start| foot(look, start, &theme.typography().text, styles));
    let _ = writeln!(
        out,
        "#let foot(across, before, after, below) = {}",
        drawn.unwrap_or_else(|| "none".to_owned())
    );
    out.push_str(DIVISIONS);
}

/// What the edges of a box look like where a page divides it.
///
/// Only once everything is laid out is it known which boxes are divided, so
/// each one that is says so at its end, and each page draws what is on it.
const DIVISIONS: &str = "\
#let divided = state(\"divided\", ())
#let divisions(first, last) = context {
  let at = here().page()
  for cut in divided.final() {
    let dashes(down) = place(
      top + left,
      dx: cut.left,
      dy: down,
      line(length: cut.right - cut.left, stroke: cut.stroke),
    )
    if at > cut.from and at <= cut.to { dashes(first + cut.shift) }
    if at >= cut.from and at < cut.to { dashes(last - cut.shift) }
  }
}
";

/// The room the footer's text has, of the `height` below its rule, and how
/// its letters are set. The room is measured once, as Asciidoctor PDF
/// measures it: with the base font at the base size and the footer's line
/// height, the leading and the font's gap above a line are taken off. The line
/// is as tall as its letters reach, without that gap.
fn footer_text(
    look: &FooterLook,
    around: &TextStyle,
    styles: &Styles<'_>,
    height: f64,
) -> (f64, Arguments) {
    let style = around.changed(&look.text);
    let base = TextStyle {
        line_height: style.line_height,
        ..around.clone()
    };
    let room = styles
        .reach(around)
        .line_gap
        .mul_add(around.size.points(), base.leading());
    let inside = height - look.padding.top.points() - look.padding.bottom.points() - room;
    let reach = styles.reach(&style);
    let size = style.size.points();
    let mut letters = styles.arguments(&style, false);
    for (name, value) in &mut letters {
        match *name {
            "top-edge" => *value = points(reach.ascent * size),
            "bottom-edge" => *value = points(-reach.descent * size),
            _ => {}
        }
    }
    (inside, letters)
}

/// The foot of a page, as an expression that draws it in the margin below the
/// text, measured from the foot of the page upwards.
///
/// The rule lies along the top edge, half of it on either side. The text is
/// placed as Asciidoctor PDF places it: in a box below the padding and half the
/// rule, as tall as the footer less those and less the room a line of the
/// document's base text takes above and below itself at the footer's line
/// height. In the box the line is as tall as its letters reach, without the
/// gap its font asks for between lines, and stands at the top, in the middle
/// or at the bottom.
fn foot(look: &FooterLook, start: PageStart, around: &TextStyle, styles: &Styles<'_>) -> String {
    let border = look.border.map_or(0.0, |rule| rule.width.points()) / 2.0;
    let padding = look.padding;
    let height = look.height.points();
    let (inside, letters) = footer_text(look, around, styles, height - border);
    let vertical = match look.alignment {
        VerticalAlignment::Top => "top",
        VerticalAlignment::Middle => "horizon",
        VerticalAlignment::Bottom => "bottom",
    };
    // With a background both it and the rule span the page, and not only the
    // text.
    let (from, length) = if look.background.is_some() {
        ("-before", "across")
    } else {
        ("0pt", "across - before - after")
    };
    let mut drawn = String::new();
    if let Some(background) = look.background {
        let _ = write!(
            drawn,
            "\n    place(top + left, dx: {from}, dy: edge, \
             rect(width: {length}, height: {}, fill: {}))",
            points(height),
            color(background)
        );
    }
    for (lower, stroke) in look.border.iter().flat_map(strokes_across) {
        let _ = write!(
            drawn,
            "\n    place(top + left, dx: {from}, dy: edge + {}, \
             line(length: {length}, stroke: {stroke}))",
            points(lower),
        );
    }
    format!(
        "context {{\n  let at = here().page()\n  let first = {}\n  \
         if first != none and at >= first {{\n    let edge = below - {}\n    \
         let (pattern, number) = folio(at){drawn}\n    \
         place(top + left, dx: {}, dy: edge + {}, \
         block(width: across - before - after - {}, height: {}, \
         align((if calc.odd(number) {{ right }} else {{ left }}) + {vertical}, \
         text({}, numbering(pattern, number)))))\n  }}\n}}",
        first_page(start, PageMark::Footer),
        points(height),
        points(padding.left.points()),
        points(padding.top.points() + border),
        points(padding.left.points() + padding.right.points()),
        points(inside),
        listed(&letters),
    )
}

/// The colour of a page. One without is told so, or it would keep that of the
/// page before.
fn paper(background: Option<Color>) -> String {
    background.map_or_else(|| "auto".to_owned(), color)
}

/// Sets the pages that follow. The engine begins a new one for it.
pub(crate) fn set(out: &mut String, theme: &Theme) {
    let geometry = theme.geometry();
    let margins = geometry.margins();
    let [width, height] = [geometry.width(), geometry.height()].map(|side| points(side.points()));
    let [top, right, bottom, left] = [margins.top, margins.right, margins.bottom, margins.left]
        .map(|side| points(side.points()));
    let background = paper(theme.background());
    let _ = writeln!(
        out,
        "#set page(width: {width}, height: {height}, \
         margin: (top: {top}, right: {right}, bottom: {bottom}, left: {left}), fill: {background}, \
         footer-descent: 0pt, footer: foot({width}, {left}, {right}, {bottom}), \
         foreground: divisions({top}, {height} - {bottom}))"
    );
}

/// Colours the pages that follow, or leaves them as they are. The engine begins
/// a new one for it.
pub(crate) fn fill(out: &mut String, background: Option<Color>) {
    let _ = writeln!(out, "#set page(fill: {})", paper(background));
}

/// Writes the entries of the table of contents, where the text around them is
/// set in `around`.
///
/// Set by hand because the engine's own entry repeats the heading, at the
/// heading's size and with its signifier. The rule is kept to this one outline
/// by the block around it. Only headings to be listed are outlined, so the
/// engine is given no depth of its own to apply.
///
/// An entry is as wide as the text less the room for a page number, which is
/// beside its last line with the dots that lead to it.
pub(crate) fn contents(
    out: &mut String,
    look: &ContentsLook,
    around: &TextStyle,
    styles: &Styles<'_>,
) {
    let ranks: Vec<_> = HeadingRank::ALL
        .iter()
        .map(|rank| entry_style(look, *rank, around, styles))
        .collect();
    let leader = leader_style(look, around);
    let spacer = TextStyle {
        size: Factor::new(SPACER_SIZE).map_or(leader.size, |share| leader.size.times(share)),
        ..leader.clone()
    };
    let _ = writeln!(
        out,
        "#{{\n  let ranks = (\n    {},\n  )\n  \
         show outline.entry: it => {{\n    \
         let (rank, title) = it.element.supplement.value\n    \
         let look = ranks.at(rank - 1)\n    \
         set text(..look.text)\n    \
         set par(leading: look.leading, justify: false, hanging-indent: {})\n    \
         context {{\n      \
         let room = measure({}).width\n      \
         let number = numbering(..folio(it.element.location().page()))\n      \
         let end = if look.leads {{\n        \
         box(width: 1fr, align(right, repeat(justify: false, text({}, {}))))\n        \
         h(measure(text({}, \"\\u{{a0}}\")).width)\n        number\n      }} else {{ number }}\n      \
         block(above: 0pt, below: 0pt, inset: (left: {} * (it.level - 1), right: room, bottom: look.leading), \
         link(it.element.location(), {{\n        title\n        \
         box(width: 1fr, layout(line => box(width: line.width + room, align(right, end))))\n      \
         }}))\n    }}\n  }}\n  outline(title: none, indent: 0pt)\n}}",
        ranks.join(",\n    "),
        points(look.hanging_indent.points()),
        string_literal(WIDEST_NUMBER),
        listed(&styles.arguments(&leader, false)),
        string_literal(&look.leader.content),
        listed(&styles.arguments(&spacer, false)),
        points(look.indent.points()),
    );
}

/// How the entries of one rank are set, as an engine dictionary.
fn entry_style(
    look: &ContentsLook,
    rank: HeadingRank,
    around: &TextStyle,
    styles: &Styles<'_>,
) -> String {
    let style = around.changed(look.entry(rank));
    format!(
        "(text: ({}), leading: {}, leads: {})",
        listed(&styles.arguments(&style, false)),
        points(half_leading(&style)),
        look.leader.reaches(rank) && !look.leader.content.is_empty(),
    )
}

/// The style of the dots, which is that of the contents with changes.
fn leader_style(look: &ContentsLook, around: &TextStyle) -> TextStyle {
    around.changed(&look.text).changed(&look.leader.text)
}
