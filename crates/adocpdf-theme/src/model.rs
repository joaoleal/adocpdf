//! From the settings of a theme to the theme itself.

use std::collections::{BTreeMap, BTreeSet};

use adocpdf_core::geometry::{InvalidPageGeometry, Margins, PageGeometry};
use adocpdf_core::length::Length;
use adocpdf_core::look::{
    AbstractLook, CaptionLook, ContentsLook, FirstLineLook, FooterLook, HeadingLook, Headings,
    LeaderLook, ListLook, Look, Prose, TitlePageLook, TitlePagePart, VerticalAlignment,
};
use adocpdf_core::presentation::Alignment;
use adocpdf_core::style::{
    Color, Decoration, DecorationLine, Distance, Edges, FontStyle, InlineLook, Size, TextChange,
};
use adocpdf_core::theme::{Theme, plain_theme};
use adocpdf_core::typography::{LanguageTag, Typography};

use crate::page::{self, Layout};
use crate::reader::{self, Reader};
use crate::value::Value;

/// What a document asks of its pages, checked, in the place of what its theme
/// says.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Page {
    pub(crate) size: Option<(Length, Length)>,
    pub(crate) layout: Option<Layout>,
    pub(crate) margins: Option<Margins>,
    pub(crate) alignment: Option<Alignment>,
}

/// Builds the theme `reader` reads.
///
/// # Errors
///
/// Returns [`InvalidPageGeometry`] when the margins leave nothing to print on.
/// No one key is to blame for that, so none can be left out instead.
pub(crate) fn theme(reader: &Reader<'_>, asked: &Page) -> Result<Theme, InvalidPageGeometry> {
    let plain = plain_theme();
    let mut typography =
        Typography::new(plain.typography().text.changed(&reader.change(&["base"])));
    typography.alignment = asked
        .alignment
        .or_else(|| reader.alignment("base_text_align"))
        .unwrap_or(Alignment::Left);
    typography.hyphenation = reader.read("base_hyphens", hyphenation).flatten();

    Ok(Theme::new(geometry(reader, asked, &plain)?, typography)
        .with_background(page_color(reader, "page_background_color"))
        .with_look(look(reader)))
}

/// The page, from the document first, then the theme.
fn geometry(
    reader: &Reader<'_>,
    asked: &Page,
    plain: &Theme,
) -> Result<PageGeometry, InvalidPageGeometry> {
    let (width, height) = asked
        .size
        .or_else(|| reader.read("page_size", page_size))
        .unwrap_or_else(|| (plain.geometry().width(), plain.geometry().height()));
    let layout = asked.layout.or_else(|| {
        reader.read("page_layout", |value| match value {
            Value::Text(name) => Layout::named(name),
            _ => None,
        })
    });
    let (width, height) = match layout {
        Some(Layout::Landscape) => (height, width),
        Some(Layout::Portrait) | None => (width, height),
    };
    let margins = asked
        .margins
        .or_else(|| reader.read("page_margin", page_margins))
        .unwrap_or_else(|| plain.geometry().margins());
    PageGeometry::new(width, height, margins)
}

/// The colour `key` gives a page. White is none: paper has it already.
fn page_color(reader: &Reader<'_>, key: &str) -> Option<Color> {
    reader
        .color(key)
        .filter(|color| *color != Color::rgb(0xFF, 0xFF, 0xFF))
}

fn page_size(value: &Value) -> Option<(Length, Length)> {
    match value {
        Value::Text(name) => page::named(name),
        Value::List(sides) => {
            let sides: Vec<f64> = sides.iter().map(reader::measure).collect::<Option<_>>()?;
            match *sides.as_slice() {
                [side] => page::lengths(side, side),
                [width, height, ..] => page::lengths(width, height),
                [] => None,
            }
        }
        _ => None,
    }
}

fn page_margins(value: &Value) -> Option<Margins> {
    let sides: Vec<f64> = match value {
        Value::List(sides) => sides.iter().map(reader::measure).collect::<Option<_>>()?,
        one => vec![reader::measure(one)?],
    };
    page::margins(&sides)
}

/// The language words are divided by, where they are.
#[allow(
    clippy::option_option,
    reason = "not dividing words is an answer, and not the same as a value that is none"
)]
fn hyphenation(value: &Value) -> Option<Option<LanguageTag>> {
    match value {
        Value::Bool(false) => Some(None),
        Value::Bool(true) => Some(LanguageTag::new("en").ok()),
        Value::Text(tag) => LanguageTag::new(&tag.replace('_', "-")).ok().map(Some),
        _ => None,
    }
}

fn look(reader: &Reader<'_>) -> Look {
    Look {
        headings: headings(reader),
        prose: Prose {
            margin_bottom: reader.distance_or_zero("prose_margin_bottom"),
            margin_inner: reader.distance("prose_margin_inner"),
            indent: reader.distance_or_zero("prose_text_indent"),
            indent_inner: reader.distance_or_zero("prose_text_indent_inner"),
        },
        block_margin: reader.distance_or_zero("block_margin_bottom"),
        codespan: reader.inline("codespan"),
        mark: reader.inline("mark"),
        roles: roles(reader),
        caption: CaptionLook {
            text: reader.change(&["caption"]),
            alignment: reader
                .alignment("caption_text_align")
                .or_else(|| reader.alignment("caption_align")),
            background: reader.color("caption_background_color"),
            margin_inside: reader.distance_or_zero("caption_margin_inside"),
            margin_outside: reader.distance_or_zero("caption_margin_outside"),
        },
        abstract_block: abstract_block(reader),
        code: reader.change(&["code"]),
        list: ListLook {
            indent: reader.distance_or_zero("list_indent"),
            item_spacing: reader.distance_or_zero("list_item_spacing"),
        },
        title_page: title_page(reader),
        contents: contents(reader),
        footer: footer(reader),
    }
}

/// The style of something that comes in six ranks, by the keys of the rank and
/// then those of all ranks.
///
/// Unlike other text it takes nothing from around it, so its typeface and size
/// are the base ones where no key says.
fn ranked(reader: &Reader<'_>, category: &str, rank: u8) -> TextChange {
    let own = format!("{category}_h{rank}");
    let mut text = reader.change(&[&own, category]);
    text.family = text
        .family
        .or_else(|| reader.read("base_font_family", reader::family));
    text.size = text.size.or_else(|| {
        reader
            .read("base_font_size", reader::length)
            .map(Size::Fixed)
    });
    text
}

fn headings(reader: &Reader<'_>) -> Headings {
    let distance = |rank: u8, side: &str| {
        let own = format!("heading_h{rank}_{side}");
        let shared = format!("heading_{side}");
        reader
            .first(&[&own, &shared], reader::distance)
            .unwrap_or_default()
    };
    let ranks = RANKS.map(|rank| HeadingLook {
        text: ranked(reader, "heading", rank),
        alignment: reader.first(
            &[&format!("heading_h{rank}_text_align"), "heading_text_align"],
            reader::alignment,
        ),
        margin_top: distance(rank, "margin_top"),
        margin_page_top: distance(rank, "margin_page_top"),
        margin_bottom: distance(rank, "margin_bottom"),
    });
    let min_height_after = reader.distance_or_zero("heading_min_height_after");
    let mut headings = Headings::new(ranks, min_height_after);
    if let Some(alignment) = reader.alignment("heading_h1_text_align") {
        headings.title_alignment = alignment;
    }
    headings
}

/// The ranks of heading there are.
const RANKS: [u8; 6] = [1, 2, 3, 4, 5, 6];

/// The properties a theme can give a role.
const ROLE_PROPERTIES: [&str; 13] = [
    "_background_color",
    "_border_color",
    "_border_offset",
    "_border_radius",
    "_border_width",
    "_font_color",
    "_font_family",
    "_font_size",
    "_font_style",
    "_text_decoration",
    "_text_decoration_color",
    "_text_decoration_width",
    "_text_transform",
];

/// Every role the theme styles, and those that mean something without it.
fn roles(reader: &Reader<'_>) -> BTreeMap<String, InlineLook> {
    let mut roles: BTreeMap<String, InlineLook> = reader
        .settings()
        .iter()
        .filter_map(|(key, _)| role_name(key))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|name| (name.to_owned(), reader.inline(&format!("role_{name}"))))
        .collect();

    let width = reader
        .distance("base_text_decoration_width")
        .or_else(|| Distance::from_points(1.0).ok())
        .unwrap_or_default();
    for (name, line) in [
        ("underline", DecorationLine::Underline),
        ("line-through", DecorationLine::LineThrough),
    ] {
        roles.entry(name.to_owned()).or_insert_with(|| InlineLook {
            text: TextChange {
                decoration: Some(Decoration {
                    line,
                    color: None,
                    width,
                }),
                ..TextChange::default()
            },
            ..InlineLook::default()
        });
    }
    for (name, size, usual) in [
        ("big", "base_font_size_large", BIG),
        ("small", "base_font_size_small", SMALL),
    ] {
        roles.entry(name.to_owned()).or_insert_with(|| InlineLook {
            text: TextChange {
                size: share_of_base(reader, size)
                    .or_else(|| reader.size(&Value::Text(usual.to_owned()))),
                ..TextChange::default()
            },
            ..InlineLook::default()
        });
    }
    roles
}

/// How large `big` text is in a theme that has no word on it.
const BIG: &str = "1.1667em";

/// How large `small` text is in a theme that has no word on it.
const SMALL: &str = "0.8333em";

/// The size `key` has, as a share of the size of body text.
fn share_of_base(reader: &Reader<'_>, key: &str) -> Option<Size> {
    let size = reader.read(key, reader::length)?.points();
    let base = reader.read("base_font_size", reader::length)?.points();
    let share = (size / base * 100_000.0).round() / 100_000.0;
    reader.size(&Value::Text(format!("{share}em")))
}

/// The role a key is about, where it is about one.
///
/// The name ends at the first underscore, as in the reference, so a role with
/// an underscore in its name cannot be styled in either.
fn role_name(key: &str) -> Option<&str> {
    let rest = key.strip_prefix("role_")?;
    let (name, property) = rest.split_at(rest.find('_')?);
    (!name.is_empty() && ROLE_PROPERTIES.contains(&property)).then_some(name)
}

fn abstract_block(reader: &Reader<'_>) -> AbstractLook {
    AbstractLook {
        text: reader.change(&["abstract"]),
        alignment: reader.alignment("abstract_text_align"),
        padding: reader.edges("abstract_padding"),
        first_line: FirstLineLook {
            style: reader.read("abstract_first_line_font_style", reader::style),
            color: reader.color("abstract_first_line_font_color"),
            letter_case: reader
                .read("abstract_first_line_text_transform", reader::letter_case)
                .flatten(),
        },
        title: TextChange {
            // Its lines are as far apart as a heading's, whatever its own
            // category says.
            line_height: reader.first(&["heading_line_height", "base_line_height"], reader::factor),
            ..reader.change(&["abstract_title"])
        },
        title_alignment: reader.alignment("abstract_title_text_align"),
        title_margin_top: reader.distance_or_zero("heading_margin_top"),
        title_margin_bottom: reader.distance_or_zero("heading_margin_bottom"),
    }
}

fn title_page(reader: &Reader<'_>) -> TitlePageLook {
    let part = |name: &str| {
        let key = |property: &str| format!("title_page_{name}_{property}");
        let side = |side: &str| reader.distance_or_zero(&key(&format!("margin_{side}")));
        TitlePagePart {
            hidden: reader.text(&key("display")).as_deref() == Some("none"),
            text: reader.change(&[&format!("title_page_{name}")]),
            margin: Edges {
                top: side("top"),
                right: side("right"),
                bottom: side("bottom"),
                left: side("left"),
            },
        }
    };
    TitlePageLook {
        background: page_color(reader, "title_page_background_color"),
        alignment: reader.alignment("title_page_text_align"),
        text: reader.change(&["title_page"]),
        title_top: reader.read("title_page_title_top", reader::position),
        title: part("title"),
        subtitle: part("subtitle"),
        authors: part("authors"),
        revision: part("revision"),
    }
}

fn contents(reader: &Reader<'_>) -> ContentsLook {
    let mut leader = LeaderLook {
        text: reader.change(&["toc_dot_leader"]),
        levels: reader.read("toc_dot_leader_levels", levels).flatten(),
        ..LeaderLook::default()
    };
    // The dots are upright unless a key says otherwise, whatever the entries
    // are.
    leader.text.style = leader.text.style.or(Some(FontStyle::Normal));
    if let Some(content) = reader.text("toc_dot_leader_content") {
        leader.content = content;
    }
    ContentsLook {
        text: reader.change(&["toc"]),
        title: reader.change(&["toc_title"]),
        title_alignment: reader.alignment("toc_title_text_align"),
        margin_top: reader.distance_or_zero("toc_margin_top"),
        indent: reader.distance_or_zero("toc_indent"),
        hanging_indent: reader.distance_or_zero("toc_hanging_indent"),
        entries: RANKS.map(|rank| ranked(reader, "toc", rank)),
        leader,
    }
}

/// The levels of section named in a list, or every one of them.
#[allow(
    clippy::option_option,
    reason = "every level is an answer, and not the same as a value that is none"
)]
fn levels(value: &Value) -> Option<Option<BTreeSet<u8>>> {
    match value.to_text().as_str() {
        "all" => Some(None),
        "none" => Some(Some(BTreeSet::new())),
        list => list
            .split_whitespace()
            .map(|level| level.parse().ok())
            .collect::<Option<_>>()
            .map(Some),
    }
}

fn footer(reader: &Reader<'_>) -> FooterLook {
    FooterLook {
        text: reader.change(&["footer"]),
        height: reader.distance_or_zero("footer_height"),
        background: reader.color("footer_background_color"),
        border: reader.rule("footer_border"),
        padding: reader.edges("footer_padding"),
        alignment: reader
            .read("footer_vertical_align", |value| match value {
                Value::Text(name) => match name.as_str() {
                    "top" => Some(VerticalAlignment::Top),
                    "middle" => Some(VerticalAlignment::Middle),
                    "bottom" => Some(VerticalAlignment::Bottom),
                    _ => None,
                },
                _ => None,
            })
            .unwrap_or_default(),
    }
}
