//! Reading a laid-out page, rather than the markup that produced it.
//!
//! Every claim this module supports is about geometry: where a line broke, what
//! column an item's text starts in, how tall a heading is set. None of those can
//! be answered by asserting on emitted markup — which is exactly how three
//! layout defects survived a suite that asserted on markup alone. A test that
//! reads `#strong("word")` out of a string knows the emitter said "bold"; it
//! does not know a single glyph reached the page.
//!
//! The document goes through the real path — parse, plan, emit, compile — so
//! what is measured here is what a reader gets.
// `dead_code` and `unreachable_pub`: this module is included by several test
// binaries, each of which uses a different part of it. Within any one binary
// the rest looks unused and privately reachable; across the suite it is
// neither.
#![allow(dead_code, unreachable_pub, clippy::expect_used, clippy::unwrap_used)]

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_core::document::Document;
use adocpdf_core::look::Look;
use adocpdf_core::theme::ThemeSet;
use adocpdf_domain::document_plan::{LayoutPlan, plan_document};
use adocpdf_domain::ports::{
    Date, DocumentParser, DocumentRenderer, NoThemeFiles, ThemeRepository, ThemeRequest,
};
use adocpdf_theme::ShippedThemes;
use adocpdf_typst::emitter::emit;
use adocpdf_typst::fonts::Fonts;
use adocpdf_typst::renderer::{TypstRenderer, lay_out};
use typst::foundations::Smart;
use typst::layout::{Abs, Frame, FrameItem, Point};
use typst::text::TextItem;
use typst::visualize::{Geometry, Paint};

/// A run of text as the engine placed it.
///
/// One run is whatever the engine chose to shape together, which is not a word,
/// a line or a paragraph — it is only ever a fragment. [`Page::lines`] is what
/// turns runs into something a test can reason about.
#[derive(Debug, Clone)]
pub struct Run {
    /// The characters in the run.
    pub text: String,
    /// Distance from the page's left edge, in points.
    pub x: f64,
    /// Distance from the page's top edge, in points. This is the run's
    /// baseline, which is why two runs on one line share it exactly.
    pub y: f64,
    /// The family the glyphs were taken from, as the face reports it.
    pub family: String,
    /// The weight of the face the glyphs were taken from.
    ///
    /// A bold run and an upright one report the same family — the family is
    /// `DejaVu Sans` either way — so the family alone cannot tell them apart.
    pub weight: u16,
    /// The name the font file has for its face.
    pub face: String,
    /// The colour, as six hexadecimal digits.
    pub color: String,
    /// The size the run was set at, in points.
    pub size: f64,
    /// How far the run advances, in points.
    ///
    /// Measured by the engine from the glyphs it placed, so a test asking where
    /// a line ends is asking the page rather than estimating from a character
    /// count.
    pub width: f64,
    /// How far the run advances without the spaces at its end, in points:
    /// where a line's last word ends.
    pub inked: f64,
    /// Each glyph the shaper placed: the text it stands for and how far it
    /// advances, in points, after shaping and kerning.
    pub advances: Vec<(String, f64)>,
}

impl Run {
    /// Where the run ends, in points from the page's left edge.
    #[must_use]
    pub fn right(&self) -> f64 {
        self.x + self.width
    }
}

/// A straight rule the engine drew.
///
/// An underline, a strikethrough and a thematic break are all this: a stroked
/// horizontal line at a position. They are the only evidence that a decoration
/// reached the page — a decorated run is an ordinary text run, and asking the
/// text alone whether it was underlined cannot answer.
#[derive(Debug, Clone)]
pub struct Rule {
    /// Distance from the page's left edge to where the rule starts, in points.
    pub x: f64,
    /// Distance from the page's top edge, in points.
    pub y: f64,
    /// How far the rule runs, in points.
    pub width: f64,
}

impl Rule {
    /// Whether the rule runs under, over or through the horizontal span of
    /// `run`.
    #[must_use]
    pub fn spans(&self, run: &Run) -> bool {
        // Generous at both ends: a decoration is drawn to the edges of the
        // glyphs it decorates, which is not exactly where the run's advance
        // width says it starts and stops.
        const SLACK: f64 = 1.0;

        self.x <= run.x + SLACK && self.x + self.width >= run.x - SLACK
    }
}

/// Something drawn: a line, a box or a background.
///
/// A box that is both filled and stroked is two of these.
#[derive(Debug, Clone, PartialEq)]
pub struct Shape {
    /// Its left edge, top edge, width and height, in points.
    pub place: [f64; 4],
    /// The colour, as six hexadecimal digits.
    pub color: String,
    /// How thick the line is, in points, where it is one and not a surface.
    pub stroke: Option<f64>,
    /// Whether the line is in dashes or dots.
    pub dashed: bool,
}

/// The bottom margin of every theme that ships, in points: 0.67 inches.
const BOTTOM_MARGIN: f64 = 48.24;

/// One laid-out page.
#[derive(Debug, Clone)]
pub struct Page {
    /// Every run on the page, in the order the engine emitted them.
    ///
    /// Not those in its footer, which is in [`Page::footer`]: a test about a
    /// document's text has nothing to say about the page number under it.
    pub runs: Vec<Run>,
    /// The runs at the foot of the page, in its bottom margin.
    pub footer: Vec<Run>,
    /// Every straight rule on the page, but for that of its footer.
    pub rules: Vec<Rule>,
    /// Everything drawn on the page, its footer included.
    pub shapes: Vec<Shape>,
    /// How many shapes other than a rule are drawn on the page: the border or
    /// the background of a block, or of the piece of one that is here.
    pub boxes: usize,
    /// How far down the page the lowest of them reaches, in points.
    pub boxes_end: f64,
    /// The colour of the page, where it has one.
    pub background: Option<String>,
    /// The page's width in points.
    pub width: f64,
    /// The page's height in points.
    pub height: f64,
}

/// The markup a source produces, for the few claims that are about the markup.
///
/// Most questions here are about the page. This one is not: whether a marker is
/// written as text for the engine to read back can only be asked of what was
/// written.
pub fn markup(source: &str) -> String {
    let today = a_date();
    let outcome = AsciidocParser
        .parse(
            source,
            "layout.adoc",
            today,
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the fixture parses");
    let plan = plan_document(&outcome.document, &built_in_themes()).expect("the fixture plans");

    emit(&plan, &fonts_of(&plan)).markup
}

/// The fonts a plan's themes bring.
pub fn fonts_of(plan: &LayoutPlan) -> Fonts {
    Fonts::load(plan.fonts())
}

/// Renders `source` under the themes that ship, with the page it asks for, and
/// returns its pages.
///
/// # Panics
///
/// Panics if the document does not parse, plan or compile.
pub fn render(source: &str) -> Vec<Page> {
    let outcome = AsciidocParser
        .parse(
            source,
            "layout.adoc",
            a_date(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the fixture parses");
    let loaded = ShippedThemes::new()
        .load(
            &outcome.theme,
            &NoThemeFiles,
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .expect("the built-in themes load");

    laid_out(&outcome.document, &loaded.themes)
}

fn a_date() -> Date {
    Date::new(2026, 8, 22).expect("a real date")
}

/// The themes the binary actually ships, `wide` and `large-print` included.
///
/// [`ThemeSet::default`] carries only the default theme, so a fixture naming a
/// section theme has to be rendered against these instead.
pub fn built_in_themes() -> ThemeSet {
    // Section themes are loaded only where a section names them.
    let request = ThemeRequest {
        sections: vec!["wide".to_owned(), "large-print".to_owned()],
        ..ThemeRequest::default()
    };
    ShippedThemes::new()
        .load(
            &request,
            &NoThemeFiles,
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .expect("the built-in themes load")
        .themes
}

/// The default theme with changes made to its look.
pub fn changed(change: impl FnOnce(&mut Look)) -> ThemeSet {
    let themes = built_in_themes();
    let default = themes.default_theme().clone();
    let mut look = default.look().clone();
    change(&mut look);
    ThemeSet::new(default.with_look(look)).with_fonts(themes.fonts().clone())
}

/// Renders `source` under `themes` and returns its pages.
///
/// # Panics
///
/// Panics if the document does not parse, plan or compile. A test that wants to
/// assert about a page has no use for a `Result` it would only unwrap.
pub fn render_with(source: &str, themes: &ThemeSet) -> Vec<Page> {
    let outcome = AsciidocParser
        .parse(
            source,
            "layout.adoc",
            a_date(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the fixture parses");
    laid_out(&outcome.document, themes)
}

fn laid_out(document: &Document, themes: &ThemeSet) -> Vec<Page> {
    let today = a_date();
    let plan = plan_document(document, themes).expect("the fixture plans");

    let document = lay_out(&plan, "layout.adoc", today).expect("the emitted markup compiles");

    document
        .pages()
        .iter()
        .map(|page| {
            let mut runs = Vec::new();
            let mut rules = Vec::new();
            let mut boxes = Vec::new();
            let mut shapes = Vec::new();
            collect_shapes(&page.frame, Point::zero(), &mut shapes);
            collect(
                &page.frame,
                Point::zero(),
                &mut runs,
                &mut rules,
                &mut boxes,
            );
            let foot = page.frame.height().to_pt() - BOTTOM_MARGIN;
            let (runs, footer) = runs.into_iter().partition(|run| run.y < foot);
            rules.retain(|rule| rule.y < foot);
            Page {
                runs,
                footer,
                rules,
                shapes,
                boxes: boxes.len(),
                boxes_end: boxes.into_iter().fold(0.0, f64::max),
                background: match &page.fill {
                    Smart::Custom(Some(paint)) => Some(hexadecimal(paint)),
                    _ => None,
                },
                width: page.frame.width().to_pt(),
                height: page.frame.height().to_pt(),
            }
        })
        .collect()
}

/// The finished PDF, as the renderer exports it.
///
/// # Panics
///
/// Panics if the document does not render.
pub fn pdf(source: &str) -> Vec<u8> {
    let today = a_date();
    let outcome = AsciidocParser
        .parse(
            source,
            "layout.adoc",
            today,
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the fixture parses");
    let plan = plan_document(&outcome.document, &built_in_themes()).expect("the fixture plans");

    TypstRenderer::new()
        .render(
            &plan,
            "layout.adoc",
            today,
            &adocpdf_domain::limits::RenderLimits::default(),
        )
        .expect("the fixture renders")
        .pdf
}

/// The finished PDF's own outline: each entry's depth, from 1, and its text.
///
/// Read back out of the exported bytes, because the outline is not on any page:
/// it is what a viewer shows beside them.
///
/// # Panics
///
/// Panics if the document does not render, or if the PDF cannot be read back.
pub fn bookmarks(source: &str) -> Vec<(usize, String)> {
    pdf_extract::Document::load_mem(&pdf(source))
        .expect("the PDF can be read back")
        .get_toc()
        .expect("the PDF has an outline")
        .toc
        .into_iter()
        .map(|entry| (entry.level, entry.title))
        .collect()
}

/// The label a PDF viewer shows for each page, in order.
///
/// # Panics
///
/// Panics if the document does not render, or if the PDF cannot be read back
/// or has labels of a kind this does not know.
pub fn page_labels(source: &str) -> Vec<String> {
    let document = pdf_extract::Document::load_mem(&pdf(source)).expect("the PDF can be read back");
    let labels = document
        .catalog()
        .and_then(|catalog| catalog.get(b"PageLabels"))
        .and_then(|labels| document.dereference(labels))
        .and_then(|(_, labels)| labels.as_dict())
        .and_then(|labels| labels.get(b"Nums"))
        .and_then(|ranges| ranges.as_array())
        .expect("the PDF has page labels");

    // Each range is the page it starts at and how it is numbered from there.
    let ranges: Vec<(usize, bool, usize)> = labels
        .chunks(2)
        .map(|range| {
            let (_, style) = document.dereference(&range[1]).expect("a range");
            let style = style.as_dict().expect("a dictionary");
            let first = style.get(b"St").and_then(pdf_extract::Object::as_i64);
            let roman = match style.get(b"S").and_then(|kind| kind.as_name()) {
                Ok(b"r") => true,
                Ok(b"D") => false,
                other => panic!("labels of an unexpected kind: {other:?}"),
            };
            let at = range[0].as_i64().expect("a page");
            (
                usize::try_from(at).expect("a page"),
                roman,
                usize::try_from(first.unwrap_or(1)).expect("a number"),
            )
        })
        .collect();

    (0..document.get_pages().len())
        .map(|page| {
            let (at, roman, first) = *ranges
                .iter()
                .rfind(|(at, ..)| *at <= page)
                .expect("a range covers every page");
            let number = page - at + first;
            if roman {
                ["i", "ii", "iii", "iv", "v", "vi", "vii", "viii"][number - 1].to_owned()
            } else {
                number.to_string()
            }
        })
        .collect()
}

/// Walks a frame, carrying the offset of every group it descends into.
///
/// The offset has to be accumulated rather than read from the item: a frame
/// item's position is relative to the frame holding it, so a run inside three
/// nested groups reports a position three groups deep. Adding them as the walk
/// descends is what makes the numbers comparable between runs.
fn collect(
    frame: &Frame,
    origin: Point,
    runs: &mut Vec<Run>,
    rules: &mut Vec<Rule>,
    boxes: &mut Vec<f64>,
) {
    for (offset, item) in frame.items() {
        let at = origin + *offset;
        match item {
            FrameItem::Text(text) => runs.push(Run {
                text: text.text.to_string(),
                x: at.x.to_pt(),
                y: at.y.to_pt(),
                family: text.font.info().family.clone(),
                weight: text.font.info().variant.weight.to_number(),
                face: face_of(text),
                color: hexadecimal(&text.fill),
                size: text.size.to_pt(),
                width: text.width().to_pt(),
                inked: (text.width() - trailing_spaces(text)).to_pt(),
                advances: text
                    .glyphs
                    .iter()
                    .map(|glyph| {
                        (
                            text.text.get(glyph.range()).unwrap_or_default().to_owned(),
                            glyph.x_advance.at(text.size).to_pt(),
                        )
                    })
                    .collect(),
            }),
            FrameItem::Shape(shape, _) => {
                if let Geometry::Line(end) = shape.geometry
                    && shape.stroke.is_some()
                {
                    rules.push(Rule {
                        x: at.x.to_pt(),
                        y: at.y.to_pt(),
                        width: end.x.to_pt(),
                    });
                } else {
                    let height = match &shape.geometry {
                        Geometry::Line(end) => end.y,
                        Geometry::Rect(size) => size.y,
                        Geometry::Curve(curve) => curve.bbox(None).max.y,
                    };
                    boxes.push((at.y + height).to_pt());
                }
            }
            FrameItem::Group(group) => collect(&group.frame, at, runs, rules, boxes),
            _ => {}
        }
    }
}

fn collect_shapes(frame: &Frame, origin: Point, shapes: &mut Vec<Shape>) {
    for (offset, item) in frame.items() {
        let at = origin + *offset;
        match item {
            FrameItem::Group(group) => collect_shapes(&group.frame, at, shapes),
            FrameItem::Shape(shape, _) => {
                let (from, size) = match &shape.geometry {
                    Geometry::Line(end) => (Point::zero(), *end),
                    Geometry::Rect(size) => (Point::zero(), size.to_point()),
                    Geometry::Curve(curve) => {
                        let bounds = curve.bbox(None);
                        (bounds.min, bounds.size().to_point())
                    }
                };
                let at = at + from;
                let place = [at.x, at.y, size.x, size.y].map(Abs::to_pt);
                shapes.extend(shape.fill.iter().map(|fill| Shape {
                    place,
                    color: hexadecimal(fill),
                    stroke: None,
                    dashed: false,
                }));
                shapes.extend(shape.stroke.iter().map(|stroke| {
                    Shape {
                        place,
                        color: hexadecimal(&stroke.paint),
                        stroke: Some(stroke.thickness.to_pt()),
                        dashed: stroke
                            .dash
                            .as_ref()
                            .is_some_and(|dash| !dash.array.is_empty()),
                    }
                }));
            }
            _ => {}
        }
    }
}

/// How far the spaces at the end of `text` advance.
fn trailing_spaces(text: &TextItem) -> Abs {
    text.glyphs
        .iter()
        .rev()
        .take_while(|glyph| text.text[glyph.range()].trim().is_empty())
        .map(|glyph| glyph.x_advance.at(text.size))
        .sum()
}

/// What the PDF calls the font a run is in: the sixth name a font file has.
fn face_of(text: &TextItem) -> String {
    const POSTSCRIPT_NAME: u16 = 6;
    text.font
        .ttf()
        .names()
        .into_iter()
        .filter(|name| name.name_id == POSTSCRIPT_NAME)
        .find_map(|name| name.to_string())
        .unwrap_or_default()
}

fn hexadecimal(paint: &Paint) -> String {
    match paint {
        Paint::Solid(color) => color.to_hex().trim_start_matches('#').to_ascii_uppercase(),
        other => panic!("not a colour: {other:?}"),
    }
}

/// One line of a laid-out page: the runs that share a baseline.
#[derive(Debug, Clone)]
pub struct Line {
    /// The line's text, runs joined in reading order.
    pub text: String,
    /// The shared baseline, in points from the top of the page.
    pub y: f64,
    /// The left edge of the leftmost run on the line, in points.
    pub left: f64,
    /// The right edge of the rightmost run on the line, in points.
    pub right: f64,
    /// The size of the largest run on the line, in points.
    pub size: f64,
}

/// How far apart two baselines may be and still count as one line.
///
/// Not zero: a run set at a different size on the same line — an inline
/// monospace word, a superscript's host text — is placed by the same baseline
/// but arrives through a different code path, and floating-point equality is
/// the wrong question to ask of a laid-out coordinate. A quarter of a point is
/// far below the tightest leading a theme can ask for and far above the noise.
const SAME_LINE: f64 = 0.25;

impl Page {
    /// The page's lines, in reading order.
    ///
    /// Runs are grouped by baseline rather than by the order the engine emitted
    /// them: a line's runs are contiguous in practice, but nothing promises it,
    /// and a test that assumed it would be asserting about emission order while
    /// claiming to assert about the page.
    pub fn lines(&self) -> Vec<Line> {
        let mut lines: Vec<Vec<&Run>> = Vec::new();

        for run in &self.runs {
            match lines.iter_mut().find(|line| {
                line.first()
                    .is_some_and(|first| (first.y - run.y).abs() < SAME_LINE)
            }) {
                Some(line) => line.push(run),
                None => lines.push(vec![run]),
            }
        }

        for line in &mut lines {
            line.sort_by(|left, right| left.x.total_cmp(&right.x));
        }
        lines.sort_by(|first, second| baseline(first).total_cmp(&baseline(second)));

        lines
            .into_iter()
            .map(|line| Line {
                text: line.iter().map(|run| run.text.as_str()).collect(),
                y: baseline(&line),
                left: line.iter().map(|run| run.x).fold(f64::INFINITY, f64::min),
                right: line.iter().map(|run| run.right()).fold(0.0, f64::max),
                size: line.iter().map(|run| run.size).fold(0.0, f64::max),
            })
            .collect()
    }

    /// Every run's text, joined in the order the engine emitted them.
    ///
    /// Answers "did this reach the page at all", which is a different and
    /// weaker question than [`Page::lines`] answers.
    pub fn text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }

    /// The family each run was set in, in emission order.
    pub fn families(&self) -> Vec<String> {
        self.runs.iter().map(|run| run.family.clone()).collect()
    }

    /// The text of every line, in reading order.
    pub fn line_texts(&self) -> Vec<String> {
        self.lines().into_iter().map(|line| line.text).collect()
    }

    /// Every rule drawn across the horizontal span of `run`.
    pub fn rules_over(&self, run: &Run) -> Vec<&Rule> {
        self.rules.iter().filter(|rule| rule.spans(run)).collect()
    }
}

/// The baseline a group of runs was placed on.
///
/// Zero for an empty group, which cannot occur: a group exists because a run
/// created it. Returning a value rather than panicking keeps the sort total.
fn baseline(runs: &[&Run]) -> f64 {
    runs.first().map_or(0.0, |run| run.y)
}

/// Whether two runs were set on the same line.
pub fn share_baseline(one: &Run, other: &Run) -> bool {
    (one.y - other.y).abs() < SAME_LINE
}

/// The first run whose text contains `needle`.
///
/// # Panics
///
/// Panics when no run contains it, listing what was on the page — a test that
/// cannot find its subject has failed, and the page is what it needs to see.
pub fn run_containing<'a>(page: &'a Page, needle: &str) -> &'a Run {
    page.runs
        .iter()
        .find(|run| run.text.contains(needle))
        .unwrap_or_else(|| {
            panic!(
                "no run contains {needle:?}; the page holds {:?}",
                page.runs.iter().map(|run| &run.text).collect::<Vec<_>>()
            )
        })
}
