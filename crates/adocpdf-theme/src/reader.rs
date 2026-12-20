//! Reading checked values from the settings of a theme.

use std::cell::RefCell;
use std::collections::BTreeSet;

use adocpdf_core::block_look::{BlockLook, Border, BoxLook};
use adocpdf_core::length::Length;
use adocpdf_core::look::VerticalAlignment;
use adocpdf_core::presentation::Alignment;
use adocpdf_core::style::{
    Color, Decoration, DecorationLine, Distance, Edges, Factor, FontStyle, InlineBorder,
    InlineLook, LetterCase, LineStyle, Place as Position, RuleStyle, Size, TextChange,
};
use adocpdf_core::typography::FontFamily;
use adocpdf_domain::limits::{ThemeLimits, raise};

use crate::arithmetic::points;
use crate::page::four;
use crate::settings::{Place, Setting, Settings};
use crate::value::Value;

/// A key whose value means nothing for what it sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Meaningless {
    /// The key, as the reference's guide writes it when flat.
    pub(crate) key: String,
    /// What it has.
    pub(crate) value: String,
    /// Why it means nothing, where saying what it has does not say.
    pub(crate) why: Option<String>,
    /// Where it has it.
    pub(crate) place: Place,
}

/// What a theme asks a piece of text to be, by the words for it.
const STYLES: [(&str, FontStyle); 5] = [
    ("normal", FontStyle::Normal),
    ("bold", FontStyle::Bold),
    ("italic", FontStyle::Italic),
    ("bold_italic", FontStyle::BoldItalic),
    // Italic, and without the bold of the text around it: see
    // `InlineLook::replaces_face`.
    ("normal_italic", FontStyle::Italic),
];

/// Reads settings, and keeps what it could make nothing of.
///
/// A value that means nothing counts as the one its key had before, so one
/// mistake in an author's file costs one property and never a page.
#[derive(Debug)]
pub(crate) struct Reader<'a> {
    settings: &'a Settings,
    meaningless: RefCell<Vec<Meaningless>>,
    /// Every key asked for, whether it had anything or not: the keys that are
    /// honoured.
    asked: RefCell<BTreeSet<String>>,
    /// The limits of the render.
    limits: ThemeLimits,
    /// The language the document is written in, as it wrote it.
    language: Option<String>,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(settings: &'a Settings) -> Self {
        Self {
            settings,
            meaningless: RefCell::new(Vec::new()),
            asked: RefCell::new(BTreeSet::new()),
            limits: ThemeLimits::default(),
            language: None,
        }
    }

    /// The same, for a document written in `language`.
    pub(crate) fn speaking(mut self, language: Option<&str>) -> Self {
        self.language = language.map(str::to_owned);
        self
    }

    /// The language the document is written in, as it wrote it.
    pub(crate) fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    /// The same, within `limits`.
    pub(crate) const fn within(mut self, limits: &ThemeLimits) -> Self {
        self.limits = *limits;
        self
    }

    /// The limits it reads within.
    pub(crate) const fn limits(&self) -> &ThemeLimits {
        &self.limits
    }

    /// What nothing could be made of, and every key that was asked for.
    pub(crate) fn finish(self) -> (Vec<Meaningless>, BTreeSet<String>) {
        (self.meaningless.into_inner(), self.asked.into_inner())
    }

    /// The settings it reads from.
    pub(crate) const fn settings(&self) -> &'a Settings {
        self.settings
    }

    /// Everything nothing could be made of.
    #[cfg(test)]
    pub(crate) fn into_meaningless(self) -> Vec<Meaningless> {
        self.meaningless.into_inner()
    }

    /// What `key` has as `read` understands it, where it has anything.
    pub(crate) fn read<T>(&self, key: &str, read: impl Fn(&Value) -> Option<T>) -> Option<T> {
        if !self.asked.borrow().contains(key) {
            self.asked.borrow_mut().insert(key.to_owned());
        }
        let setting = self.settings.get(key)?;
        if setting.value == Value::Null {
            return None;
        }
        if let Some(value) = read(&setting.value) {
            return Some(value);
        }
        let mut meaningless = self.meaningless.borrow_mut();
        // Several things can be read from one key, and one report is enough.
        if !meaningless.iter().any(|known| known.key == key) {
            meaningless.push(Meaningless {
                key: key.to_owned(),
                value: setting.value.to_text(),
                why: None,
                place: setting.place.clone(),
            });
        }
        before(setting).find_map(read)
    }

    /// What `key` had before its value, as `read` understands it: the latest
    /// earlier value that means something.
    pub(crate) fn inherited<T>(&self, key: &str, read: impl Fn(&Value) -> Option<T>) -> Option<T> {
        before(self.settings.get(key)?).find_map(read)
    }

    /// Reports `key` for `why`, though what it has is taken.
    pub(crate) fn note(&self, key: &str, why: String) {
        let Some(setting) = self.settings.get(key) else {
            return;
        };
        let mut meaningless = self.meaningless.borrow_mut();
        if !meaningless.iter().any(|known| known.key == key) {
            meaningless.push(Meaningless {
                key: key.to_owned(),
                value: setting.value.to_text(),
                why: Some(why),
                place: setting.place.clone(),
            });
        }
    }

    /// The text `key` has, where it is at most `most` characters long, the
    /// limit called `limit`. Longer text is reported by its length, and the
    /// latest text the key had before that is short enough counts in its
    /// place.
    pub(crate) fn text_of_at_most(&self, key: &str, most: usize, limit: &str) -> Option<String> {
        let text = self.text(key)?;
        let length = text.chars().count();
        if length <= most {
            return Some(text);
        }
        let setting = self.settings.get(key)?;
        let mut meaningless = self.meaningless.borrow_mut();
        meaningless.retain(|known| known.key != key);
        meaningless.push(Meaningless {
            key: key.to_owned(),
            value: String::new(),
            why: Some(format!(
                "{length} characters long, more than the {most} it may be; {}",
                raise(limit)
            )),
            place: setting.place.clone(),
        });
        drop(meaningless);
        before(setting)
            .map(Value::to_text)
            .find(|text| text.chars().count() <= most)
    }

    /// What the first of `keys` to have anything has.
    pub(crate) fn first<T>(&self, keys: &[&str], read: impl Fn(&Value) -> Option<T>) -> Option<T> {
        keys.iter().find_map(|key| self.read(key, &read))
    }

    /// A typeface, where it is one there can be.
    ///
    /// `Symbol` and `ZapfDingbats` are in every PDF reader, and the reference
    /// names them without holding them; the layout engine cannot, and nothing
    /// stands in for them. Without a catalog that gives them files they mean
    /// nothing here, and the typeface before stays.
    pub(crate) fn family(&self, value: &Value) -> Option<FontFamily> {
        let family = family(value)?;
        let built_in = BUILT_IN.contains(&family.as_str());
        (!built_in || self.settings.catalog.contains_key(family.as_str())).then_some(family)
    }

    pub(crate) fn distance(&self, key: &str) -> Option<Distance> {
        self.read(key, distance)
    }

    /// The distance of `key`, or none at all.
    pub(crate) fn distance_or_zero(&self, key: &str) -> Distance {
        self.distance(key).unwrap_or_default()
    }

    pub(crate) fn color(&self, key: &str) -> Option<Color> {
        self.read(key, paint).flatten()
    }

    pub(crate) fn alignment(&self, key: &str) -> Option<Alignment> {
        self.read(key, alignment)
    }

    pub(crate) fn edges(&self, key: &str) -> Edges {
        self.read(key, edges).unwrap_or_default()
    }

    /// The text `key` has. A number is text too.
    pub(crate) fn text(&self, key: &str) -> Option<String> {
        self.read(key, |value| Some(value.to_text()))
    }

    /// What a category says about its text, each property from the first of
    /// `categories` to have it.
    pub(crate) fn change(&self, categories: &[&str]) -> TextChange {
        let keys = |property: &str| -> Vec<String> {
            categories
                .iter()
                .map(|category| format!("{category}_{property}"))
                .collect()
        };
        TextChange {
            family: self.any(&keys("font_family"), |value| self.family(value)),
            size: self.any(&keys("font_size"), |value| self.size(value)),
            style: self.any(&keys("font_style"), style),
            color: self.any(&keys("font_color"), paint).flatten(),
            line_height: self.any(&keys("line_height"), factor),
            kerning: self.any(&keys("font_kerning"), |value| match word(value)? {
                "normal" => Some(true),
                "none" => Some(false),
                _ => None,
            }),
            letter_case: self.any(&keys("text_transform"), letter_case),
            decoration: self.decoration(categories),
        }
    }

    fn any<T>(&self, keys: &[String], read: impl Fn(&Value) -> Option<T>) -> Option<T> {
        keys.iter().find_map(|key| self.read(key, &read))
    }

    /// The line a category draws along its text, if it asks for one.
    fn decoration(&self, categories: &[&str]) -> Option<Decoration> {
        let find = |property: &str| {
            categories
                .iter()
                .map(|category| format!("{category}_text_decoration{property}"))
                .collect::<Vec<_>>()
        };
        let line = self.any(&find(""), |value| match word(value)? {
            "underline" => Some(Some(DecorationLine::Underline)),
            "line-through" => Some(Some(DecorationLine::LineThrough)),
            "none" => Some(None),
            _ => None,
        })??;
        Some(Decoration {
            line,
            color: self.any(&find("_color"), paint).flatten(),
            width: self
                .any(&find("_width"), distance)
                .or_else(|| self.distance("base_text_decoration_width"))
                .or_else(|| Distance::from_points(1.0).ok())
                .unwrap_or_default(),
        })
    }

    /// A size in points, or one that depends on the text around it.
    pub(crate) fn size(&self, value: &Value) -> Option<Size> {
        let text = match value {
            Value::Number(_) => return Some(Size::Fixed(length(value)?)),
            Value::Text(text) => text.as_str(),
            _ => return None,
        };
        let number = |text: &str| text.trim().parse::<f64>().ok();
        let relative = |factor: f64| Some(Size::Relative(Factor::new(factor).ok()?));
        if let Some(factor) = text.strip_suffix("rem") {
            let root = self.read("base_font_size", length)?;
            return Some(Size::Fixed(root.times(Factor::new(number(factor)?).ok()?)));
        }
        if let Some(factor) = text.strip_suffix("em") {
            return relative(number(factor)?);
        }
        if let Some(percent) = text.strip_suffix('%') {
            return relative(number(percent)? / 100.0);
        }
        Some(Size::Fixed(length(value)?))
    }

    /// How a category sets text within a line: its style, and the box behind it.
    pub(crate) fn inline(&self, category: &str) -> InlineLook {
        let key = |property: &str| format!("{category}_{property}");
        let background = self.color(&key("background_color"));
        let border = self
            .distance(&key("border_width"))
            .filter(|width| width.points() > 0.0)
            .and_then(|width| {
                let color = self
                    .color(&key("border_color"))
                    .or_else(|| self.color("base_border_color"))?;
                Some(InlineBorder { width, color })
            });
        let mut look = InlineLook {
            text: self.change(&[category]),
            replaces_face: self
                .read(&key("font_style"), |value| Some(value.to_text()))
                .is_some_and(|style| style.starts_with("normal")),
            background,
            border,
            ..InlineLook::default()
        };
        // Without anything to draw there is no box for the rest to be about.
        if background.is_some() || border.is_some() {
            look.offset = self.distance_or_zero(&key("border_offset"));
            look.radius = self.distance_or_zero(&key("border_radius"));
        }
        look
    }

    /// The rule a category draws, where it has a width and a colour.
    pub(crate) fn rule(&self, category: &str) -> Option<RuleStyle> {
        self.rule_as_thick_as(&format!("{category}_width"), category)
    }

    /// The rule a category draws, where its width has a key of its own.
    pub(crate) fn rule_as_thick_as(&self, width: &str, category: &str) -> Option<RuleStyle> {
        let width = self.distance(width).filter(|width| width.points() > 0.0)?;
        Some(RuleStyle {
            width,
            color: self.line_color(category)?,
            style: self.line_style(category),
        })
    }

    /// The colour of the line of a category. The wish for none is not the same
    /// as saying nothing, which leaves the colour every border has.
    fn line_color(&self, category: &str) -> Option<Color> {
        self.read(&format!("{category}_color"), paint)
            .unwrap_or_else(|| self.color("base_border_color"))
    }

    pub(crate) fn line_style(&self, category: &str) -> LineStyle {
        self.read(&format!("{category}_style"), line_style)
            .unwrap_or_default()
    }

    /// What a category draws behind and around its blocks.
    ///
    /// With a width for each side the corners are square, whatever the theme
    /// says about them, as in the reference.
    pub(crate) fn frame(&self, category: &str) -> BoxLook {
        let key = |property: &str| format!("{category}_{property}");
        let width = key("border_width");
        let by_side = self
            .read(&width, |value| Some(matches!(value, Value::List(_))))
            .unwrap_or_default();
        let drawn = |widths: &Edges| {
            [widths.top, widths.right, widths.bottom, widths.left]
                .iter()
                .any(|width| width.points() > 0.0)
        };
        let border = self.read(&width, edges).filter(drawn).and_then(|widths| {
            Some(Border {
                widths,
                color: self.line_color(&key("border"))?,
                style: self.line_style(&key("border")),
            })
        });
        BoxLook {
            background: self.color(&key("background_color")),
            border,
            radius: if by_side {
                Distance::ZERO
            } else {
                self.distance_or_zero(&key("border_radius"))
            },
            padding: self.edges(&key("padding")),
        }
    }

    /// How a category sets its blocks: their text and what is around them.
    pub(crate) fn block(&self, category: &str) -> BlockLook {
        BlockLook {
            text: self.change(&[category]),
            frame: self.frame(category),
        }
    }
}

/// The value as one word.
fn word(value: &Value) -> Option<&str> {
    match value {
        Value::Text(text) => Some(text),
        _ => None,
    }
}

/// What `setting` had before, the latest first, as far as a `~`: a key a
/// parent theme left empty keeps nothing older, so a value that means
/// nothing after it leaves the key empty too.
fn before(setting: &Setting) -> impl Iterator<Item = &Value> {
    setting
        .earlier
        .iter()
        .rev()
        .take_while(|value| **value != Value::Null)
}

/// A number of points, whether calculated or still with its unit.
pub(crate) fn measure(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => Some(*number).filter(|number| number.is_finite()),
        Value::Text(text) => points(text),
        _ => None,
    }
}

pub(crate) fn distance(value: &Value) -> Option<Distance> {
    Distance::from_points(measure(value)?).ok()
}

pub(crate) fn length(value: &Value) -> Option<Length> {
    Length::from_points(measure(value)?).ok()
}

pub(crate) fn factor(value: &Value) -> Option<Factor> {
    Factor::new(measure(value)?).ok()
}

/// A colour, or the wish for none.
#[allow(
    clippy::option_option,
    reason = "no colour is an answer, and not the same as a value that is none"
)]
pub(crate) const fn paint(value: &Value) -> Option<Option<Color>> {
    match value {
        Value::Color(color) => Some(Some(*color)),
        Value::Transparent => Some(None),
        _ => None,
    }
}

/// The typefaces every PDF reader has, which the layout engine cannot use.
pub(crate) const BUILT_IN: [&str; 2] = ["Symbol", "ZapfDingbats"];

pub(crate) fn family(value: &Value) -> Option<FontFamily> {
    FontFamily::new(word(value)?).ok()
}

pub(crate) fn style(value: &Value) -> Option<FontStyle> {
    let name = word(value)?;
    STYLES
        .iter()
        .find_map(|(word, style)| (*word == name).then_some(*style))
}

pub(crate) fn alignment(value: &Value) -> Option<Alignment> {
    alignment_named(word(value)?)
}

/// The alignment called `name`.
pub(crate) fn alignment_named(name: &str) -> Option<Alignment> {
    match name {
        "left" => Some(Alignment::Left),
        "center" => Some(Alignment::Center),
        "right" => Some(Alignment::Right),
        "justify" => Some(Alignment::Justify),
        _ => None,
    }
}

/// What is done to letters, where `none` is an answer too.
#[allow(
    clippy::option_option,
    reason = "nothing is an answer, and not the same as a value that is none"
)]
pub(crate) fn letter_case(value: &Value) -> Option<Option<LetterCase>> {
    match word(value)? {
        "none" => Some(None),
        "uppercase" => Some(Some(LetterCase::Uppercase)),
        "lowercase" => Some(Some(LetterCase::Lowercase)),
        "capitalize" => Some(Some(LetterCase::Capitalize)),
        "smallcaps" => Some(Some(LetterCase::SmallCaps)),
        _ => None,
    }
}

fn line_style(value: &Value) -> Option<LineStyle> {
    match word(value)? {
        "solid" => Some(LineStyle::Solid),
        "dashed" => Some(LineStyle::Dashed),
        "dotted" => Some(LineStyle::Dotted),
        "double" => Some(LineStyle::Double),
        _ => None,
    }
}

pub(crate) fn edges(value: &Value) -> Option<Edges> {
    let side = |value: &Value| match value {
        Value::Null => Some(Distance::ZERO),
        other => distance(other),
    };
    let sides = match value {
        Value::List(items) => items.iter().map(side).collect::<Option<Vec<_>>>()?,
        other => vec![side(other)?],
    };
    let [top, right, bottom, left] = four(&sides)?;
    Some(Edges {
        top,
        right,
        bottom,
        left,
    })
}

/// Where something is in the height it has.
pub(crate) fn place_in_height(value: &Value) -> Option<VerticalAlignment> {
    match word(value)? {
        "top" => Some(VerticalAlignment::Top),
        "middle" | "center" => Some(VerticalAlignment::Middle),
        "bottom" => Some(VerticalAlignment::Bottom),
        _ => None,
    }
}

/// How far down something is: a distance, or a share of the area inside the
/// margins or of the page.
pub(crate) fn position(value: &Value) -> Option<Position> {
    let share = |text: &str| Distance::from_points(text.trim().parse().ok()?).ok();
    if let Value::Text(text) = value {
        if let Some(percent) = text.strip_suffix("vh") {
            return Some(Position::PercentOfPage(share(percent)?));
        }
        if let Some(percent) = text.strip_suffix('%') {
            return Some(Position::PercentOfArea(share(percent)?));
        }
    }
    Some(Position::Below(distance(value)?))
}
