//! From the settings of a theme to the theme itself.

use std::collections::{BTreeMap, BTreeSet};

use adocpdf_core::block_look::{
    AdmonitionKinds, AdmonitionLook, BreakLook, CodeLook, DescriptionLook, ListLook, Markers,
    QuoteLook, SidebarLook,
};
use adocpdf_core::geometry::{InvalidPageGeometry, Margins, PageGeometry};
use adocpdf_core::length::Length;
use adocpdf_core::look::{
    AbstractLook, CaptionLook, ContentsLook, FirstLineLook, FooterLook, HeadingLook, Headings,
    LeaderLook, Look, Prose, TitlePageLook, TitlePagePart,
};
use adocpdf_core::presentation::Alignment;
use adocpdf_core::style::{
    Color, Decoration, DecorationLine, Distance, Edges, FontStyle, InlineLook, RuleStyle, Size,
    TextChange,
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
    typography.hyphenation = hyphens(reader);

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

/// How a theme asks for words to be divided.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Hyphens {
    /// In this language.
    In(LanguageTag),
    /// Not at all.
    Not,
    /// In a language the engine has no patterns for, by the reference's name.
    Undivided(&'static str),
    /// In the document's language, as it wrote it, which is not known.
    Unknown(String),
}

/// The languages of `text-hyphen` 1.5.0, which the reference divides words
/// with, and the engine's name for each. Where the engine has no patterns
/// there is none.
const LANGUAGES: [(&str, Option<&str>); 36] = [
    ("ca", Some("ca")),
    ("cs", Some("cs")),
    ("da", Some("da")),
    ("de", Some("de")),
    ("de1", Some("de")),
    ("de2", Some("de")),
    ("en_uk", Some("en-gb")),
    ("en_us", Some("en-us")),
    ("es", Some("es")),
    ("et", Some("et")),
    ("eu", None),
    ("fi", Some("fi")),
    ("fr", Some("fr")),
    ("ga", None),
    ("hr", Some("hr")),
    ("hsb", None),
    ("hu", Some("hu")),
    ("hu1", Some("hu")),
    ("hu2", Some("hu")),
    ("ia", None),
    ("id", None),
    ("is", Some("is")),
    ("it", Some("it")),
    ("la", Some("la")),
    ("lt", Some("lt")),
    ("mn", Some("mn")),
    ("ms", None),
    ("nl", Some("nl")),
    ("no", Some("no")),
    ("no1", Some("no")),
    ("no2", Some("no")),
    ("pl", Some("pl")),
    ("pt", Some("pt")),
    ("ru", Some("ru")),
    ("sk", Some("sk")),
    ("sv", Some("sv")),
];

/// The language words are divided in, and the report of a language in
/// which they are not.
fn hyphens(reader: &Reader<'_>) -> Option<LanguageTag> {
    const KEY: &str = "base_hyphens";
    let read = |value: &Value| hyphenation(value, reader.language());
    match reader.read(KEY, read)? {
        Hyphens::In(tag) => Some(tag),
        Hyphens::Not => None,
        Hyphens::Undivided(name) => {
            reader.note(
                KEY,
                format!("{name:?}, a language whose words are not divided here"),
            );
            None
        }
        Hyphens::Unknown(language) => {
            reader.note(
                KEY,
                format!("set to take the document's language, {language:?}, which is not known"),
            );
            reader
                .inherited(KEY, |value| match read(value)? {
                    Hyphens::In(tag) => Some(Some(tag)),
                    Hyphens::Not | Hyphens::Undivided(_) => Some(None),
                    Hyphens::Unknown(_) => None,
                })
                .flatten()
        }
    }
}

/// The language words are divided in, read as the reference reads it: text
/// in any case, with a hyphen for an underscore. `true`, empty text and any
/// value but text and `false` are the document's `language`, and `en` and
/// no language at all are `en_us`. A name in the theme that `text-hyphen`
/// does not have is none, as the reference stops there.
fn hyphenation(value: &Value, language: Option<&str>) -> Option<Hyphens> {
    let (written, the_document_s) = match value {
        Value::Bool(false) => return Some(Hyphens::Not),
        Value::Text(name) if !name.is_empty() => (name.as_str(), false),
        _ => (language.unwrap_or_default(), true),
    };
    let name = written.trim().replace('-', "_").to_ascii_lowercase();
    let name = if name.is_empty() || name == "en" {
        "en_us"
    } else {
        name.as_str()
    };
    match LANGUAGES.iter().find(|(known, _)| *known == name) {
        Some((_, Some(tag))) => LanguageTag::new(tag).ok().map(Hyphens::In),
        Some((known, None)) => Some(Hyphens::Undivided(known)),
        None if the_document_s => Some(Hyphens::Unknown(written.to_owned())),
        None => None,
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
        code: CodeLook {
            block: reader.block("code"),
            least_size: reader.first(
                &["code_font_size_min", "base_font_size_min"],
                reader::length,
            ),
        },
        example: reader.block("example"),
        sidebar: sidebar(reader),
        admonition: admonition(reader),
        quote: quote(reader, "quote"),
        verse: quote(reader, "verse"),
        thematic_break: BreakLook {
            rule: thematic_break(reader),
            padding: reader.edges("thematic_break_padding"),
        },
        list: list(reader),
        description: DescriptionLook {
            term: reader.change(&["description_list_term"]),
            term_spacing: reader.distance_or_zero("description_list_term_spacing"),
            indent: reader.distance_or_zero("description_list_description_indent"),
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
        .or_else(|| reader.read("base_font_family", |value| reader.family(value)));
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

fn sidebar(reader: &Reader<'_>) -> SidebarLook {
    SidebarLook {
        block: reader.block("sidebar"),
        title: TextChange {
            // Its lines are as far apart as a heading's, whatever its own
            // category says.
            line_height: reader.first(&["heading_line_height", "base_line_height"], reader::factor),
            ..reader.change(&["sidebar_title"])
        },
        title_alignment: reader.first(
            &["sidebar_title_text_align", "heading_text_align"],
            reader::alignment,
        ),
        title_margin_bottom: reader.distance_or_zero("heading_margin_bottom"),
    }
}

fn admonition(reader: &Reader<'_>) -> AdmonitionLook {
    let usual = AdmonitionLook::default();
    let label = |kind: &str| reader.change(&[&format!("admonition_label_{kind}")]);
    AdmonitionLook {
        block: reader.block("admonition"),
        rule: reader.rule("admonition_column_rule"),
        label: reader.change(&["admonition_label"]),
        kinds: AdmonitionKinds {
            note: label("note"),
            tip: label("tip"),
            important: label("important"),
            caution: label("caution"),
            warning: label("warning"),
        },
        label_alignment: reader
            .alignment("admonition_label_text_align")
            .unwrap_or(usual.label_alignment),
        label_place: reader
            .read("admonition_label_vertical_align", reader::place_in_height)
            .unwrap_or(usual.label_place),
        label_min_width: reader.distance_or_zero("admonition_label_min_width"),
        label_padding: reader.read("admonition_label_padding", reader::edges),
    }
}

/// How quotations are set, or verses.
fn quote(reader: &Reader<'_>, category: &str) -> QuoteLook {
    let mut block = reader.block(category);
    let bar = reader.rule_as_thick_as(
        &format!("{category}_border_left_width"),
        &format!("{category}_border"),
    );
    // One takes the place of the other, unless there is a background to draw
    // the border with.
    if bar.is_some() && block.frame.background.is_none() {
        block.frame.border = None;
    }
    QuoteLook {
        block,
        bar,
        cite: reader.change(&[&format!("{category}_cite")]),
    }
}

fn list(reader: &Reader<'_>) -> ListLook {
    let color = reader.color("list_marker_font_color");
    let marker = |categories: &[&str]| {
        let mut change = reader.change(categories);
        change.color = change.color.or(color);
        change
    };
    let bullet = |kind: &str| marker(&[&format!("ulist_marker_{kind}"), "ulist_marker"]);
    ListLook {
        indent: reader.distance_or_zero("list_indent"),
        item_spacing: reader.distance_or_zero("list_item_spacing"),
        alignment: reader.alignment("list_text_align"),
        numeral: marker(&["olist_marker"]),
        markers: Markers {
            disc: bullet("disc"),
            circle: bullet("circle"),
            square: bullet("square"),
            checked: bullet("checked"),
            unchecked: bullet("unchecked"),
        },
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

/// The rule of a thematic break. The reference strokes it in the colour
/// strokes have, black, where the theme gives none, and half a point thick
/// where it gives no width; the colour every other border falls back on is
/// not asked.
fn thematic_break(reader: &Reader<'_>) -> Option<RuleStyle> {
    let color = match reader.read("thematic_break_border_color", reader::paint) {
        Some(color) => color?,
        None => Color::BLACK,
    };
    let width = match reader.distance("thematic_break_border_width") {
        Some(width) => width,
        None => Distance::from_points(HAIRLINE).ok()?,
    };
    if width.points() <= 0.0 {
        return None;
    }
    Some(RuleStyle {
        width,
        color,
        style: reader.line_style("thematic_break_border"),
    })
}

/// How thick, in points, the reference draws a rule it is given no width
/// for.
const HAIRLINE: f64 = 0.5;

fn contents(reader: &Reader<'_>) -> ContentsLook {
    let mut leader = LeaderLook {
        text: reader.change(&["toc_dot_leader"]),
        levels: reader.read("toc_dot_leader_levels", levels).flatten(),
        ..LeaderLook::default()
    };
    // The dots are upright unless a key says otherwise, whatever the entries
    // are.
    leader.text.style = leader.text.style.or(Some(FontStyle::Normal));
    // The reference has no limit; a leader is repeated along every entry, and
    // one of hundreds of thousands of characters takes minutes and gigabytes
    // to set.
    let most = reader.limits().leader;
    if let Some(content) = reader.text_of_at_most("toc_dot_leader_content", most, "toc-leader") {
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
            .read("footer_vertical_align", reader::place_in_height)
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use adocpdf_core::look::HeadingRank;
    use adocpdf_core::style::{FontStyle, LineStyle};

    use super::*;
    use crate::reader::Meaningless;
    use crate::settings::File;
    use crate::{library, yaml};

    /// The look of the default theme with what `file` changes, and each key it
    /// has that means nothing, with its line.
    fn changed(file: &str) -> (Look, Vec<(String, usize)>) {
        let mut settings = library::settings("default").unwrap();
        settings
            .read(
                &yaml::read(file).unwrap().unwrap(),
                &File {
                    name: Rc::from("my-theme.yml"),
                    ships: false,
                    literal: false,
                },
                &mut crate::budget::Budget::default(),
            )
            .unwrap();
        let reader = Reader::new(&settings);
        let look = look(&reader);
        let meaningless = reader.into_meaningless();
        (
            look,
            meaningless
                .into_iter()
                .map(|key| (key.key, key.place.line))
                .collect(),
        )
    }

    fn look_of(file: &str) -> Look {
        let (look, meaningless) = changed(file);
        assert_eq!(meaningless, []);
        look
    }

    fn pt(points: f64) -> Distance {
        Distance::from_points(points).unwrap()
    }

    const RED: Color = Color::rgb(0xFF, 0, 0);

    #[test]
    fn every_kind_of_block_takes_its_look_from_its_own_category() {
        for category in ["code", "example", "sidebar", "admonition", "quote", "verse"] {
            let look = look_of(&format!(
                "{category}:\n  font-color: FF0000\n  background-color: FF0000\n  \
                 border-color: FF0000\n  border-width: 2\n  border-style: dashed\n  \
                 border-left-width: 0\n  border-radius: 3\n  padding: [1, 2, 3, 4]\n"
            ));
            let blocks = [
                ("code", &look.code.block),
                ("example", &look.example),
                ("sidebar", &look.sidebar.block),
                ("admonition", &look.admonition.block),
                ("quote", &look.quote.block),
                ("verse", &look.verse.block),
            ];
            for (name, block) in blocks {
                let border = block.frame.border;
                let changed = block.text.color == Some(RED)
                    && block.frame.background == Some(RED)
                    && border.is_some_and(|border| {
                        border.color == RED
                            && border.uniform() == Some(pt(2.0))
                            && border.style == LineStyle::Dashed
                    })
                    && block.frame.radius == pt(3.0)
                    && block.frame.padding
                        == Edges {
                            top: pt(1.0),
                            right: pt(2.0),
                            bottom: pt(3.0),
                            left: pt(4.0),
                        };
                assert_eq!(
                    changed,
                    name == category,
                    "{name} for {category}: {block:?}"
                );
            }
        }
    }

    #[test]
    fn a_leader_of_more_than_100_characters_is_reported_and_the_shipped_one_kept() {
        let at_most = look_of(&format!(
            "toc:\n  dot-leader-content: '{}'\n",
            "-".repeat(100)
        ));
        assert_eq!(at_most.contents.leader.content, "-".repeat(100));

        let (look, meaningless) = changed(&format!(
            "toc:\n  dot-leader-content: '{}'\n",
            "-".repeat(101)
        ));
        assert_eq!(meaningless, [("toc_dot_leader_content".to_owned(), 2)]);
        assert_eq!(
            look.contents.leader.content,
            look_of("toc:\n  indent: 15\n").contents.leader.content
        );
    }

    #[test]
    fn a_border_with_a_thickness_for_each_side_has_square_corners() {
        let look = look_of("example:\n  border-width: [1, 0, 2, 0]\n  border-radius: 5\n");
        let frame = look.example.frame;

        assert_eq!(
            frame.border.unwrap().widths,
            Edges {
                top: pt(1.0),
                right: pt(0.0),
                bottom: pt(2.0),
                left: pt(0.0),
            }
        );
        assert_eq!(frame.radius, Distance::ZERO);
    }

    #[test]
    fn a_border_with_no_thickness_or_no_colour_is_none() {
        for change in ["border-width: 0", "border-color: transparent"] {
            let look = look_of(&format!("example:\n  {change}\n"));
            assert_eq!(look.example.frame.border, None, "{change}");
        }
    }

    #[test]
    fn a_border_style_that_is_none_is_reported_and_leaves_the_one_there_was() {
        let (look, meaningless) = changed("example:\n  border-style: wavy\n");

        assert_eq!(meaningless, [("example_border_style".to_owned(), 2)]);
        assert_eq!(look.example, look_of("example:\n  padding: 12\n").example);
    }

    #[test]
    fn the_rule_beside_a_quotation_and_a_border_around_it_exclude_each_other() {
        let barred = look_of("quote:\n  border-width: 1\n").quote;
        assert!(barred.bar.is_some() && barred.block.frame.border.is_none());

        let framed = look_of("quote:\n  border-width: 1\n  border-left-width: 0\n").quote;
        assert!(framed.bar.is_none() && framed.block.frame.border.is_some());

        let both = look_of("quote:\n  border-width: 1\n  background-color: FF0000\n").quote;
        assert!(both.bar.is_some() && both.block.frame.border.is_some());
    }

    #[test]
    fn the_label_of_one_kind_of_admonition_can_be_set_apart() {
        let look = look_of(
            "admonition:\n  label:\n    min-width: 50\n    vertical-align: top\n    \
             text-align: left\n    padding: 7\n    warning:\n      font-color: FF0000\n",
        );
        let admonition = look.admonition;

        assert_eq!(admonition.kinds.warning.color, Some(RED));
        assert_eq!(admonition.kinds.note, TextChange::default());
        assert_eq!(admonition.label.style, Some(FontStyle::Bold));
        assert_eq!(admonition.label_min_width, pt(50.0));
        assert_eq!(admonition.label_alignment, Alignment::Left);
        assert_eq!(
            admonition.label_place,
            adocpdf_core::look::VerticalAlignment::Top
        );
        assert_eq!(admonition.label_padding.unwrap().left, pt(7.0));
    }

    #[test]
    fn the_markers_of_lists_can_be_set_apart() {
        let list = look_of(
            "list:\n  indent: 30\n  item-spacing: 2\n  marker-font-color: FF0000\n\
             olist:\n  marker-font-style: bold\n\
             ulist:\n  marker:\n    disc:\n      font-color: 00FF00\n",
        )
        .list;

        assert_eq!((list.indent, list.item_spacing), (pt(30.0), pt(2.0)));
        assert_eq!(list.numeral.color, Some(RED));
        assert_eq!(list.numeral.style, Some(FontStyle::Bold));
        assert_eq!(list.markers.disc.color, Some(Color::rgb(0, 0xFF, 0)));
        assert_eq!(list.markers.square.color, Some(RED));
    }

    #[test]
    fn a_merged_brand_colours_a_heading_set_in_italic() {
        let look = look_of(
            "brand: &brand\n  font-color: FF0000\nheading:\n  <<: *brand\n  font-style: italic\n",
        );

        let heading = &look.headings.of(HeadingRank::CHAPTER).text;
        assert_eq!(heading.color, Some(RED));
        assert_eq!(heading.style, Some(FontStyle::Italic));
    }

    #[test]
    fn a_thematic_break_without_a_colour_is_black_and_half_a_point_thick() {
        let settings = library::settings("base").unwrap();
        let reader = Reader::new(&settings);

        let rule = look(&reader).thematic_break.rule.unwrap();

        assert_eq!((rule.color, rule.width), (Color::BLACK, pt(0.5)));
        let transparent = look_of("thematic-break:\n  border-color: transparent\n");
        assert_eq!(transparent.thematic_break.rule, None);
    }

    #[test]
    fn description_lists_and_thematic_breaks_have_keys_of_their_own() {
        let look = look_of(
            "description-list:\n  term-font-color: FF0000\n  term-spacing: 9\n  \
             description-indent: 40\n\
             thematic-break:\n  border-color: FF0000\n  border-width: 3\n  \
             border-style: double\n  padding: 1\n",
        );

        assert_eq!(look.description.term.color, Some(RED));
        assert_eq!(look.description.term_spacing, pt(9.0));
        assert_eq!(look.description.indent, pt(40.0));
        let rule = look.thematic_break.rule.unwrap();
        assert_eq!((rule.color, rule.width), (RED, pt(3.0)));
        assert_eq!(rule.style, LineStyle::Double);
        assert_eq!(look.thematic_break.padding.top, pt(1.0));
    }

    /// The theme the default makes with each of `files` read after it, the
    /// last as `my-theme.yml` and those before it as its parents, for a
    /// document in `language`, and what is reported of it.
    fn after(files: &[&str], language: Option<&str>) -> (Theme, Vec<Meaningless>) {
        let mut settings = library::settings("default").unwrap();
        let names = ["grandparent-theme.yml", "parent-theme.yml", "my-theme.yml"];
        for (file, name) in files.iter().zip(&names[names.len() - files.len()..]) {
            settings
                .read(
                    &yaml::read(file).unwrap().unwrap(),
                    &File {
                        name: Rc::from(*name),
                        ships: false,
                        literal: false,
                    },
                    &mut crate::budget::Budget::default(),
                )
                .unwrap();
        }
        let reader = Reader::new(&settings).speaking(language);
        let theme = theme(&reader, &Page::default()).unwrap();
        (theme, reader.into_meaningless())
    }

    /// The language words are divided in under `theme`.
    fn language_of(theme: &Theme) -> Option<String> {
        theme
            .typography()
            .hyphenation
            .as_ref()
            .map(|tag| tag.as_str().to_owned())
    }

    /// The language words are divided in under a theme that extends the
    /// default and sets `base_hyphens` to `value`, and what is reported of
    /// it.
    fn hyphens(value: &str) -> (Option<String>, Vec<Meaningless>) {
        let (theme, reported) = after(&[&format!("base:\n  hyphens: {value}\n")], None);
        (language_of(&theme), reported)
    }

    /// Each key reported, with its file and line.
    fn places(reported: &[Meaningless]) -> Vec<(&str, &str, usize)> {
        reported
            .iter()
            .map(|key| (key.key.as_str(), &*key.place.file, key.place.line))
            .collect()
    }

    #[test]
    fn a_value_that_means_nothing_keeps_the_one_the_parent_theme_gave() {
        let (theme, reported) = after(
            &["base:\n  font-size: 12\n", "base:\n  font-size: abc\n"],
            None,
        );
        assert!((theme.typography().text.size.points() - 12.0).abs() < 1e-9);
        assert_eq!(places(&reported), [("base_font_size", "my-theme.yml", 2)]);
    }

    #[test]
    fn a_value_that_means_nothing_after_a_parent_s_null_keeps_the_null() {
        let (parent, _) = after(&["base:\n  font-color: ~\n"], None);
        let (theme, reported) = after(
            &["base:\n  font-color: ~\n", "base:\n  font-color: zzz\n"],
            None,
        );
        assert_eq!(
            theme.typography().text.color,
            parent.typography().text.color
        );
        assert_eq!(places(&reported), [("base_font_color", "my-theme.yml", 2)]);

        let (theme, _) = after(
            &[
                "base:\n  hyphens: de\n",
                "base:\n  hyphens: ~\n",
                "base:\n  hyphens: en-GB\n",
            ],
            None,
        );
        assert_eq!(language_of(&theme), None);
    }

    #[test]
    fn a_language_that_means_nothing_keeps_the_one_the_parent_theme_gave() {
        let (theme, reported) = after(
            &["base:\n  hyphens: de\n", "base:\n  hyphens: en-GB\n"],
            None,
        );
        assert_eq!(language_of(&theme).as_deref(), Some("de"));
        assert_eq!(places(&reported), [("base_hyphens", "my-theme.yml", 2)]);
    }

    #[test]
    fn true_is_the_document_s_language() {
        for (lang, language) in [
            (None, "en-us"),
            (Some("de"), "de"),
            (Some("EN-us"), "en-us"),
            (Some("en"), "en-us"),
            (Some(""), "en-us"),
            (Some("pt"), "pt"),
        ] {
            let (theme, reported) = after(&["base:\n  hyphens: true\n"], lang);
            assert_eq!(language_of(&theme).as_deref(), Some(language), "{lang:?}");
            assert_eq!(reported, [], "{lang:?}");
        }
    }

    #[test]
    fn a_named_language_is_not_the_document_s() {
        let (theme, _) = after(&["base:\n  hyphens: fr\n"], Some("de"));
        assert_eq!(language_of(&theme).as_deref(), Some("fr"));
    }

    #[test]
    fn a_document_s_language_the_reference_does_not_know_is_reported_and_the_inherited_kept() {
        let (theme, reported) = after(
            &["base:\n  hyphens: de\n", "base:\n  hyphens: true\n"],
            Some("xx"),
        );
        assert_eq!(language_of(&theme).as_deref(), Some("de"));
        assert_eq!(places(&reported), [("base_hyphens", "my-theme.yml", 2)]);
        let why = reported[0].why.as_deref().unwrap_or_default();
        assert!(why.contains(r#""xx""#), "{why}");
    }

    #[test]
    fn a_language_is_read_as_the_reference_s_hyphenation_library_names_it() {
        for (value, language) in [
            ("en_us", "en-us"),
            ("EN-US", "en-us"),
            ("en", "en-us"),
            ("''", "en-us"),
            ("true", "en-us"),
            // Anything but text is the document's language, here none.
            ("12", "en-us"),
            ("en_uk", "en-gb"),
            ("de1", "de"),
            ("de2", "de"),
            ("hu1", "hu"),
            ("no2", "no"),
            ("pt", "pt"),
            ("sv", "sv"),
        ] {
            let (read, reported) = hyphens(value);
            assert_eq!(read.as_deref(), Some(language), "{value}");
            assert_eq!(reported, [], "{value}");
        }
    }

    #[test]
    fn false_divides_no_word() {
        assert_eq!(hyphens("false"), (None, vec![]));
    }

    #[test]
    fn a_language_the_reference_does_not_know_is_reported_and_the_inherited_kept() {
        for value in ["en-GB", "pt_BR", "xx", "en_gb"] {
            let (read, reported) = hyphens(value);
            assert_eq!(read, None, "{value}");
            let keys: Vec<_> = reported
                .iter()
                .map(|key| (key.key.as_str(), key.place.line, key.why.is_none()))
                .collect();
            assert_eq!(keys, [("base_hyphens", 2, true)], "{value}");
        }
    }

    #[test]
    fn a_language_the_engine_cannot_divide_is_accepted_and_reported_once() {
        for value in ["eu", "ga", "hsb", "ia", "id", "ms"] {
            let (read, reported) = hyphens(value);
            assert_eq!(read, None, "{value}");
            assert_eq!(reported.len(), 1, "{value}");
            let why = reported[0].why.as_deref().unwrap_or_default();
            assert!(why.contains("words are not divided"), "{value}: {why}");
        }
    }
}
