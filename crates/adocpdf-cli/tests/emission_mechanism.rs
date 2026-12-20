//! Does the engine accept the shape the emitter intends to produce?
//!
//! `design.md` D4 assumes a paragraph can be emitted entirely in code mode by
//! concatenating content values — `#par(text("a") + strong(text("b")))` —
//! rather than by switching to markup mode. Everything downstream depends on
//! it: emitting in markup mode instead would put the escaping argument back on
//! the table, because markup is whitespace- and position-sensitive.
//!
//! The assumption was recorded as unverified. This file settles it against the
//! real engine, and it inspects the laid-out frame rather than the extracted
//! text, because extraction reports characters and the question here is
//! whether a *face* changed.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::BTreeSet;

use adocpdf_core::theme::ThemeSet;
use adocpdf_domain::ports::Date;
use adocpdf_domain::ports::{NoThemeFiles, ThemeRepository, ThemeRequest};
use adocpdf_theme::ShippedThemes;
use adocpdf_typst::fonts::Fonts;
use adocpdf_typst::world::InMemoryWorld;
use typst::layout::FrameItem;
use typst::text::{FontWeight, TextItem};
use typst_layout::PagedDocument;

/// The themes that ship, with their fonts.
fn themes() -> ThemeSet {
    ShippedThemes::new()
        .load(
            &ThemeRequest::default(),
            &NoThemeFiles,
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .expect("the themes that ship load")
        .themes
}

/// The markup of a plan made with them.
fn emitted(plan: &LayoutPlan) -> String {
    let fonts = Fonts::load(plan.fonts());
    emit(plan, &fonts).markup
}

/// Lays markup out and returns the text runs the engine produced.
fn text_runs(markup: &str) -> Vec<(String, FontWeight)> {
    // Markup written by hand names no faces, so the engine is told of every
    // face the themes that ship bring.
    let themes = themes();
    let catalog = themes.fonts();
    let every_face: BTreeSet<_> = catalog
        .faces()
        .map(|(family, style, _)| (family.clone(), style))
        .collect();
    let fonts = Fonts::load(catalog)
        .for_faces(
            &every_face,
            catalog.fallbacks(),
            adocpdf_domain::limits::RenderLimits::default().faces,
        )
        .expect("the themes that ship need fewer faces than the limit");
    let world = InMemoryWorld::new(markup.to_owned(), fonts, Date::new(2026, 8, 20).unwrap());

    let document = typst::compile::<PagedDocument>(&world)
        .output
        .expect("the markup compiles");

    let mut runs = Vec::new();
    for page in document.pages() {
        collect(&page.frame, &mut runs);
    }
    runs
}

fn collect(frame: &typst::layout::Frame, runs: &mut Vec<(String, FontWeight)>) {
    for (_, item) in frame.items() {
        match item {
            FrameItem::Text(TextItem { text, font, .. }) => {
                runs.push((text.to_string(), font.info().variant.weight));
            }
            FrameItem::Group(group) => collect(&group.frame, runs),
            _ => {}
        }
    }
}

/// The markup the emitter would produce for `Hello *world*.`, in code mode.
fn concatenated_paragraph() -> String {
    "#set text(font: \"Noto Serif\", size: 11pt)\n\
     #par(text(\"a\") + strong(text(\"b\")))\n"
        .to_owned()
}

#[test]
fn content_values_concatenate_in_code_mode() {
    let runs = text_runs(&concatenated_paragraph());

    let seen: String = runs.iter().map(|(text, _)| text.as_str()).collect();

    assert_eq!(
        seen, "ab",
        "the engine must accept a paragraph built by concatenating content values; \
         got the runs {runs:?}"
    );
}

#[test]
fn a_concatenated_strong_run_is_actually_bold() {
    let runs = text_runs(&concatenated_paragraph());

    let plain = runs
        .iter()
        .find(|(text, _)| text == "a")
        .expect("the plain run is present");
    let strong = runs
        .iter()
        .find(|(text, _)| text == "b")
        .expect("the strong run is present");

    assert_eq!(
        plain.1,
        FontWeight::REGULAR,
        "the plain run must stay plain"
    );
    assert_eq!(
        strong.1,
        FontWeight::BOLD,
        "the strong run must resolve to a bold face; Typst does not synthesise one, so a \
         regular weight here means the bold face is missing from the book rather than that \
         the markup was wrong"
    );
}

// The line breaker, and the settings that go with it.

use adocpdf_core::document::{Block, Document, InlineText, Paragraph};
use adocpdf_domain::document_plan::{LayoutPlan, plan_document};
use adocpdf_typst::emitter::{MIDDLE_DOTS_KEEP_THEIR_WIDTH, emit};

/// A paragraph that the two line breakers lay out differently.
///
/// Not any paragraph will do. On ordinary prose at this measure — that of the
/// default theme, roughly ninety characters to the line —
/// greedy and optimal breaking usually agree, and a test built on text where
/// they agree would pass whether or not the setting had any effect. This text
/// mixes very long words with very short ones, which is where a greedy pass
/// paints itself into a corner and an optimal one does not.
fn paragraph_that_distinguishes_the_breakers() -> String {
    let document = Document::new().with_block(Block::Paragraph(Paragraph::new(InlineText::new(
        "antidisestablishmentarianism typesetting dog renderer \
         counterrevolutionaries extraordinarily layout measure a measure layout \
         extraordinarily counterrevolutionaries renderer dog typesetting \
         antidisestablishmentarianism antidisestablishmentarianism typesetting dog renderer \
         counterrevolutionaries extraordinarily layout measure a measure layout \
         extraordinarily counterrevolutionaries",
    ))));
    let plan = plan_document(&document, &themes()).expect("a paragraph plans");
    emitted(&plan)
}

#[test]
fn the_emitter_asks_for_greedy_line_breaking() {
    assert!(
        paragraph_that_distinguishes_the_breakers().contains(r#"linebreaks: "simple""#),
        "the engine would choose its optimal breaker for justified text unless asked otherwise"
    );
}

#[test]
fn greedy_breaking_actually_changes_where_the_lines_break() {
    // Asserting the setting is present only proves we wrote it down. This
    // proves the engine acted on it: the same paragraph laid out with the
    // optimal breaker must produce different lines.
    let simple = paragraph_that_distinguishes_the_breakers();
    let optimized = simple.replace(r#""simple""#, r#""optimized""#);

    let simple_runs: Vec<String> = text_runs(&simple)
        .into_iter()
        .map(|(text, _)| text)
        .collect();
    let optimized_runs: Vec<String> = text_runs(&optimized)
        .into_iter()
        .map(|(text, _)| text)
        .collect();

    assert_ne!(
        simple_runs, optimized_runs,
        "the two breakers produced identical lines, so the setting had no effect"
    );
    assert_eq!(
        simple_runs.concat().replace(' ', ""),
        optimized_runs.concat().replace(' ', ""),
        "the same words must be present either way; only the breaks differ"
    );
}

#[test]
fn the_emitter_justifies_text_under_the_default_theme() {
    assert!(
        paragraph_that_distinguishes_the_breakers().contains("justify: true"),
        "the default theme is that of the reference, whose text is justified"
    );
}

#[test]
fn widow_and_orphan_avoidance_is_emitted() {
    assert!(
        paragraph_that_distinguishes_the_breakers().contains("costs: (orphan: 100%, widow: 100%)"),
        "the engine's widow and orphan prevention is driven by these costs"
    );
}

#[test]
fn no_language_is_named_unless_the_theme_names_one() {
    let markup = paragraph_that_distinguishes_the_breakers();
    // The one language named without the theme is that of a run of middle
    // dots, which the engine would otherwise narrow. It names none for words.
    let named: Vec<&str> = markup
        .lines()
        .filter(|line| line.contains("lang:"))
        .filter(|line| format!("{line}\n") != MIDDLE_DOTS_KEEP_THEIR_WIDTH)
        .collect();
    assert!(
        named.is_empty(),
        "a language nobody asked for would turn on hyphenation nobody asked for: {named:?}"
    );
    assert!(markup.contains("hyphenate: false"), "{markup}");
}

/// The markup of `count` example blocks.
fn examples(count: usize) -> String {
    use adocpdf_asciidoc::parser::AsciidocParser;
    use adocpdf_domain::ports::DocumentParser;

    let source: String = (0..count).map(|_| "====\nText.\n====\n\n").collect();
    let outcome = AsciidocParser::new()
        .parse(
            &source,
            "examples.adoc",
            Date::new(2026, 8, 20).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses");
    emitted(&plan_document(&outcome.document, &themes()).expect("the document plans"))
}

#[test]
fn a_box_brings_no_script_of_its_own() {
    // A piece of script in a box costs the engine work on every pass, and
    // thousands of boxes made a document several times slower to lay out.
    let scripts = |markup: &str| markup.matches("context").count();

    assert_eq!(scripts(&examples(30)), scripts(&examples(1)));
}

/// The whole path: source through the parser, plan, emitter and engine.
fn render_source(source: &str) -> Vec<(String, FontWeight)> {
    use adocpdf_asciidoc::parser::AsciidocParser;
    use adocpdf_domain::ports::DocumentParser;

    let outcome = AsciidocParser::new()
        .parse(
            source,
            "book.adoc",
            Date::new(2026, 8, 20).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses");
    let plan = plan_document(&outcome.document, &themes()).expect("the document plans");

    text_runs(&emitted(&plan))
}

#[test]
fn a_bold_word_in_source_is_set_in_a_bold_face() {
    let runs = render_source("An ordinary word and a *bold* one.\n");

    let bold: Vec<&String> = runs
        .iter()
        .filter(|(_, weight)| *weight == FontWeight::BOLD)
        .map(|(text, _)| text)
        .collect();

    assert_eq!(
        bold.len(),
        1,
        "exactly one run should be bold, got {runs:?}"
    );
    assert!(bold[0].contains("bold"), "the bold run is {:?}", bold[0]);
}

#[test]
fn the_delimiters_do_not_reach_the_page() {
    let runs = render_source("An ordinary word and a *bold* one.\n");
    let page: String = runs.iter().map(|(text, _)| text.as_str()).collect();

    assert!(
        !page.contains('*'),
        "the formatting delimiters must not be visible, got {page:?}"
    );
    assert!(page.contains("bold"));
}

/// The markup of the paragraph that tells the breakers apart, under the
/// default theme dividing words in `language`.
fn paragraph_hyphenated_in(language: Option<&str>) -> String {
    use adocpdf_core::theme::Theme;
    use adocpdf_core::typography::LanguageTag;

    let shipped = themes();
    let default = shipped.default_theme();
    let mut typography = default.typography().clone();
    typography.hyphenation = language.map(|tag| LanguageTag::new(tag).unwrap());
    let theme = Theme::new(*default.geometry(), typography)
        .with_background(default.background())
        .with_look(default.look().clone())
        .with_settings(default.settings().clone());
    let themes = ThemeSet::new(theme).with_fonts(shipped.fonts().clone());
    let document = Document::new().with_block(Block::Paragraph(Paragraph::new(InlineText::new(
        "Incomprehensibilities characterise counterrevolutionaries. ".repeat(12),
    ))));
    let plan = plan_document(&document, &themes).expect("a paragraph plans");
    emitted(&plan)
}

#[test]
fn a_language_with_a_region_is_given_to_the_engine_as_both_and_divides_words() {
    let divided = paragraph_hyphenated_in(Some("en-us"));
    assert!(
        divided.contains(r#"hyphenate: true, lang: "en", region: "US""#),
        "{divided}"
    );

    let lines = |markup: &str| -> Vec<String> {
        text_runs(markup)
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    };
    assert_ne!(
        lines(&divided),
        lines(&paragraph_hyphenated_in(None)),
        "dividing words changed no line, so the language had no effect"
    );
}

/// The markup of an abstract whose first word is wider than the page, made
/// of `w`s and then `cluster` thirty times.
fn abstract_with_a_wide_word_ending_in(cluster: &str) -> String {
    use adocpdf_asciidoc::parser::AsciidocParser;
    use adocpdf_domain::ports::DocumentParser;

    let source = format!(
        "[abstract]\n--\n{}{} and more.\n--\n",
        "w".repeat(90),
        cluster.repeat(30)
    );
    let outcome = AsciidocParser::new()
        .parse(
            &source,
            "abstract.adoc",
            Date::new(2026, 8, 20).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .expect("the source parses");
    emitted(&plan_document(&outcome.document, &themes()).expect("the document plans"))
}

#[test]
fn a_wide_word_is_divided_into_whole_characters_and_never_inside_one() {
    use adocpdf_typst::markup::string_literal;

    let mut cut = Vec::new();
    for (what, cluster) in [
        ("e with a combining acute", "e\u{301}"),
        (
            "a family emoji",
            "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
        ),
        ("a flag", "\u{1F1F5}\u{1F1F9}"),
        ("the Devanagari ki", "\u{915}\u{93F}"),
    ] {
        let markup = abstract_with_a_wide_word_ending_in(cluster);
        let first: String = cluster.chars().take(1).collect();
        // Each piece the line may end after is a literal of its own.
        if !markup.contains(&string_literal(cluster)) || markup.contains(&string_literal(&first)) {
            cut.push(what);
        }
    }
    assert!(cut.is_empty(), "characters cut in two: {cut:?}");
}

// Measuring a character as the engine draws it.

/// The fonts of the shipped theme called `name`.
fn shipped_fonts(name: &str) -> Fonts {
    use adocpdf_domain::error::SourceLocation;
    use adocpdf_domain::ports::Asked;

    let request = ThemeRequest {
        theme: Some(Asked {
            value: name.to_owned(),
            location: SourceLocation::new(2, 1),
        }),
        ..ThemeRequest::default()
    };
    let loaded = ShippedThemes::new()
        .load(
            &request,
            &NoThemeFiles,
            &adocpdf_domain::limits::ThemeLimits::default(),
        )
        .expect("the theme ships");
    Fonts::load(loaded.themes.fonts())
}

/// How wide `cluster` is in `family`, regular unless `style` says, with no
/// fallbacks.
fn measured(
    fonts: &Fonts,
    cluster: &str,
    family: &str,
    style: adocpdf_core::style::FontStyle,
) -> f64 {
    let family = adocpdf_core::typography::FontFamily::new(family).unwrap();
    fonts.cluster_width(cluster, &family, &[], style)
}

#[test]
fn a_character_the_engine_hides_is_counted_as_no_width() {
    use adocpdf_core::style::FontStyle::Normal;

    let fonts = shipped_fonts("default");
    let a = measured(&fonts, "a", "Noto Serif", Normal);
    for hidden in [
        "\u{E0100}",
        "\u{34F}",
        "\u{FEFF}",
        "\u{200E}",
        "\u{2061}",
        "\u{180F}",
    ] {
        let with = measured(&fonts, &format!("a{hidden}"), "Noto Serif", Normal);
        assert!(
            (with - a).abs() < 1e-9,
            "{}: {with} where a alone is {a}",
            hidden.escape_unicode()
        );
    }
}

#[test]
fn a_style_the_family_has_no_face_for_is_measured_in_its_nearest_face() {
    use adocpdf_core::fonts::{FontCatalog, FontData, FontFace};
    use adocpdf_core::style::FontStyle::{Bold, Normal};
    use adocpdf_core::typography::FontFamily;

    // M+ 1p has the kana, and the last resort has not; the family has a
    // regular face and no bold one.
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../adocpdf-theme/assets/fonts/mplus1p-regular-fallback.ttf");
    let catalog = FontCatalog::new().with_face(
        FontFamily::new("Kana").unwrap(),
        Normal,
        FontFace {
            file: "kana.ttf".to_owned(),
            data: FontData::new(std::fs::read(file).unwrap()),
        },
    );
    let fonts = Fonts::load(&catalog);
    let regular = measured(&fonts, "\u{3042}", "Kana", Normal);
    let bold = measured(&fonts, "\u{3042}", "Kana", Bold);
    assert!(regular > 0.9, "{regular}");
    assert!(
        (bold - regular).abs() < 1e-9,
        "{bold} where the regular face gives {regular}"
    );
}

#[test]
fn a_letter_and_a_mark_the_font_has_only_composed_are_measured_composed() {
    use adocpdf_core::style::FontStyle::Normal;

    let fonts = shipped_fonts("default");
    let composed = measured(&fonts, "\u{E9}", "M+ 1mn", Normal);
    let written = measured(&fonts, "e\u{301}", "M+ 1mn", Normal);
    assert!(
        (written - composed).abs() < 1e-9,
        "{written} where the composed letter is {composed}"
    );
}
