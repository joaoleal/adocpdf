//! The limits of a render, set with `--limit`, through the real binary.
//!
//! Each limit is set low enough to stop or replace what the defaults let
//! through, and where it is cheap to, high enough to let through what the
//! defaults stop. What is checked is what a user sees: the exit code, and a
//! message that says which option raises the limit.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::{fs, process};

const DATE: &str = "2026-08-16";

/// Exit codes, as `exit.rs` gives them.
const USAGE: i32 = 64;
const DATA_ERROR: i32 = 65;

static COUNTER: AtomicU32 = AtomicU32::new(0);

/// A project root of its own, deleted when the test ends.
struct Project {
    root: PathBuf,
}

/// What a render left behind.
struct Rendered {
    code: i32,
    report: String,
    pdf: Option<Vec<u8>>,
}

impl Project {
    fn new() -> Self {
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("adocpdf-limits-{}-{unique}", process::id()));
        drop(fs::remove_dir_all(&root));
        fs::create_dir_all(&root).expect("can create the project");
        Self { root }
    }

    fn with(self, path: &str, text: &str) -> Self {
        let at = self.root.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
        self
    }

    /// The four faces of a stand-in that ships, as `brand-STYLE.ttf` in
    /// `fonts/`.
    fn with_fonts(self) -> Self {
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../adocpdf-theme/assets/fonts");
        fs::create_dir_all(self.root.join("fonts")).unwrap();
        for style in ["regular", "bold", "italic", "bold_italic"] {
            fs::copy(
                shipped.join(format!("adocpdf-mono-{style}.ttf")),
                self.root.join("fonts").join(format!("brand-{style}.ttf")),
            )
            .unwrap();
        }
        self
    }

    fn render(&self, limits: &[&str]) -> Rendered {
        let output_path = self.root.join("out.pdf");
        drop(fs::remove_file(&output_path));
        let mut command = Command::new(env!("CARGO_BIN_EXE_adocpdf"));
        command
            .arg(self.root.join("doc.adoc"))
            .arg(&output_path)
            .args(["--date", DATE])
            .current_dir(&self.root);
        for limit in limits {
            command.args(["--limit", limit]);
        }
        let output = command.output().expect("the binary runs");
        Rendered {
            code: output.status.code().expect("an exit code"),
            report: String::from_utf8_lossy(&output.stderr).into_owned(),
            pdf: fs::read(&output_path).ok(),
        }
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        drop(fs::remove_dir_all(&self.root));
    }
}

impl Rendered {
    fn succeeded(&self) -> &Self {
        assert_eq!(self.code, 0, "the render failed: {}", self.report);
        self
    }

    fn failed_with(&self, code: i32) -> &Self {
        assert_eq!(self.code, code, "{}", self.report);
        assert!(self.pdf.is_none(), "a failed render leaves no output");
        self
    }

    /// The lines of the report that name something skipped.
    fn skipped(&self) -> Vec<&str> {
        self.report
            .lines()
            .filter(|line| line.starts_with("adocpdf: skipped"))
            .collect()
    }

    /// Whether a line of the report says `--limit NAME=N` raises the limit.
    fn names_the_option(&self, name: &str) -> bool {
        self.report
            .lines()
            .any(|line| line.contains(&format!("raise it with --limit {name}=N")))
    }

    /// The typefaces in the PDF, without the prefix of a subset.
    fn faces(&self) -> Vec<String> {
        let pdf = self.pdf.as_ref().expect("a PDF was written");
        let text = String::from_utf8_lossy(pdf);
        text.split("/BaseFont")
            .skip(1)
            .filter_map(|rest| {
                let name = rest.trim_start().strip_prefix('/')?;
                let name: String = name
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || "+-_".contains(*c))
                    .collect();
                Some(
                    name.split_once('+')
                        .map_or_else(|| name.clone(), |(_, face)| face.to_owned()),
                )
            })
            .collect()
    }
}

/// A theme of the author's, with a family of its own for the body.
const BRAND: &str = "extends: default
font:
  catalog:
    Brand:
      normal: brand-regular.ttf
      bold: brand-bold.ttf
      italic: brand-italic.ttf
      bold_italic: brand-bold_italic.ttf
base:
  font-family: Brand
";

/// A document set in `theme`, found in the project's root.
fn in_theme(theme: &str) -> Project {
    Project::new()
        .with("brand-theme.yml", theme)
        .with_fonts()
        .with(
            "doc.adoc",
            "= Title\n:pdf-themesdir: {docdir}\n:pdf-theme: brand\n\
             :pdf-fontsdir: {docdir}/fonts\n\nSome *bold* text.\n",
        )
}

/// A document whose one section is set in `theme`.
fn with_section_in(theme: &str) -> Project {
    Project::new()
        .with("brand-theme.yml", theme)
        .with_fonts()
        .with(
            "doc.adoc",
            "= Title\n:pdf-themesdir: {docdir}\n:pdf-fontsdir: {docdir}/fonts\n\n\
             Before.\n\n[theme=brand]\n== Branded\n\nSome *bold* text.\n",
        )
}

#[test]
fn an_unknown_limit_is_a_usage_error_listing_the_known_ones_and_reading_no_file() {
    // The document does not exist: a usage error must be found first.
    let rendered = Project::new().render(&["reference-grwoth=10"]);

    rendered.failed_with(USAGE);
    assert!(
        rendered.report.contains("\"reference-grwoth\""),
        "{}",
        rendered.report
    );
    for known in [
        "reference-growth",
        "theme-values",
        "font-faces",
        "toc-leader",
    ] {
        assert!(rendered.report.contains(known), "{}", rendered.report);
    }
}

#[test]
fn the_attribute_entries_are_not_a_limit_that_can_be_set() {
    let rendered = Project::new().render(&["attribute-entries=3000"]);

    rendered.failed_with(USAGE);
    assert!(
        rendered.report.contains("\"attribute-entries\""),
        "{}",
        rendered.report
    );
}

#[test]
fn a_value_that_is_not_a_whole_number_is_a_usage_error_naming_the_limit_and_value() {
    for value in ["many", "-1", "2,000", "1.5"] {
        let rendered = Project::new().render(&[&format!("font-files={value}")]);

        rendered.failed_with(USAGE);
        assert!(
            rendered.report.contains("font-files"),
            "{}",
            rendered.report
        );
        assert!(
            rendered.report.contains(&format!("{value:?}")),
            "{}",
            rendered.report
        );
    }
}

#[test]
fn a_limit_given_twice_is_a_usage_error_naming_it() {
    let rendered = Project::new().render(&["font-files=10", "font-files=20"]);

    rendered.failed_with(USAGE);
    assert!(
        rendered
            .report
            .contains("font-files is given more than once"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_limit_without_a_value_is_a_usage_error() {
    let rendered = Project::new().render(&["font-files"]);

    rendered.failed_with(USAGE);
    assert!(
        rendered.report.contains("NAME=VALUE"),
        "{}",
        rendered.report
    );
}

/// A document referring ten times to a 4,000-byte attribute.
fn referring_ten_times() -> Project {
    let value = "Lorem ipsum dolor sit amet consectetur. ".repeat(100);
    Project::new().with(
        "doc.adoc",
        &format!("= T\n:a: {value}\n\n{}\n", "{a} ".repeat(10)),
    )
}

#[test]
fn a_document_refused_for_a_limit_is_told_the_option_that_raises_it() {
    let project = referring_ten_times();
    project.render(&[]).succeeded();

    let rendered = project.render(&["reference-growth=1024"]);

    rendered.failed_with(DATA_ERROR);
    assert!(
        rendered.report.contains("more than 1024 bytes longer"),
        "{}",
        rendered.report
    );
    assert!(
        rendered
            .report
            .trim_end()
            .ends_with("raise it with --limit reference-growth=N"),
        "{}",
        rendered.report
    );
}

#[test]
fn the_estimate_lowered_refuses_a_document_naming_its_option() {
    let rendered = referring_ten_times().render(&["reference-estimate=16KiB"]);

    rendered.failed_with(DATA_ERROR);
    assert!(
        rendered.names_the_option("reference-estimate"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_document_theme_past_a_limit_is_replaced_by_the_default_naming_the_limit() {
    for (name, value) in [
        ("theme-files", "1"),
        ("theme-applications", "1"),
        ("theme-file-size", "64"),
        ("font-files", "3"),
        ("font-file-size", "1KiB"),
        ("font-total-size", "300KiB"),
    ] {
        let project = in_theme(BRAND);
        let unlimited = project.render(&[]);
        unlimited.succeeded();
        assert!(
            unlimited.faces().iter().any(|face| face.contains("Mono")),
            "{name}: the theme is used by default: {:?}",
            unlimited.faces()
        );

        let rendered = project.render(&[&format!("{name}={value}")]);

        rendered.succeeded();
        assert!(
            rendered
                .skipped()
                .iter()
                .any(|line| line.contains("the default theme is used")
                    && line.contains(&format!("raise it with --limit {name}=N"))),
            "{name}: {}",
            rendered.report
        );
        assert!(
            !rendered.faces().iter().any(|face| face.contains("Mono")),
            "{name}: {:?}",
            rendered.faces()
        );
    }
}

#[test]
fn a_document_theme_past_the_faces_is_replaced_by_the_default_naming_the_limit() {
    // Three families: one more than the default theme sets text in.
    let project = in_theme(&BRAND.replace(
        "base:",
        "    Brand2: {normal: brand-regular.ttf, bold: brand-bold.ttf}\n\
         heading:\n  font-family: Brand2\nbase:",
    ));
    project.render(&[]).succeeded();

    let rendered = project.render(&["font-faces=12"]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(
        line.contains("faces this document may need to 13, past 12"),
        "{line}"
    );
    assert!(line.contains("the default theme is used"), "{line}");
    assert!(
        rendered.names_the_option("font-faces"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_section_theme_past_a_limit_is_replaced_by_the_documents_naming_the_limit() {
    for (name, value) in [
        ("font-faces", "12"),
        ("font-files", "3"),
        ("font-file-size", "1KiB"),
        ("theme-file-size", "64"),
    ] {
        let project = with_section_in(BRAND);
        assert!(project.render(&[]).succeeded().skipped().is_empty());

        let rendered = project.render(&[&format!("{name}={value}")]);

        rendered.succeeded();
        assert!(
            rendered.skipped().iter().any(|line| {
                line.contains("section theme \"brand\"")
                    && line.contains("the document's theme is used")
                    && line.contains(&format!("raise it with --limit {name}=N"))
            }),
            "{name}: {}",
            rendered.report
        );
        assert!(
            !rendered.faces().iter().any(|face| face.contains("Mono")),
            "{name}: {:?}",
            rendered.faces()
        );
    }
}

#[test]
fn a_limit_the_default_theme_passes_stops_the_render_naming_both() {
    for limit in [
        "theme-applications=0",
        "theme-text=1",
        "theme-file-text=1",
        "theme-values=100",
        "theme-terms=1",
        "theme-stored=1",
        "theme-files=0",
        "theme-depth=1",
        "theme-events=1",
        "font-families=1",
        "font-faces=8",
    ] {
        let project = Project::new().with("doc.adoc", "= T\n\nText.\n");

        let rendered = project.render(&[limit]);

        rendered.failed_with(DATA_ERROR);
        let name = limit.split_once('=').unwrap().0;
        assert!(
            rendered.report.contains("theme default"),
            "{limit}: {}",
            rendered.report
        );
        assert!(
            rendered.names_the_option(name),
            "{limit}: {}",
            rendered.report
        );
    }
}

#[test]
fn the_faces_the_default_theme_needs_are_within_the_limit() {
    // Two families in four styles, and the last resort.
    let project = Project::new().with("doc.adoc", "= T\n\nText.\n");

    project.render(&["font-faces=9"]).succeeded();
}

/// A theme whose catalog names `families` families, every one the same file,
/// and the two the default theme sets text in: a catalog replaces the one of
/// the theme it extends.
fn many_families(families: usize) -> String {
    let mut text = String::from("extends: default\nfont:\n  catalog:\n");
    for (family, file) in [("Noto Serif", "notoserif"), ("M+ 1mn", "mplus1mn")] {
        let _ = writeln!(text, "    {family}:");
        for style in ["regular", "bold", "italic", "bold_italic"] {
            let key = if style == "regular" { "normal" } else { style };
            let _ = writeln!(text, "      {key}: GEM_FONTS_DIR/{file}-{style}-subset.ttf");
        }
    }
    text.push_str("    F0: &f {normal: brand-regular.ttf}\n");
    for family in 1..families {
        let _ = writeln!(text, "    F{family}: *f");
    }
    text
}

#[test]
fn more_families_may_be_allowed_than_the_default() {
    let project = in_theme(&many_families(1_100));
    let refused = project.render(&[]);
    refused.succeeded();
    assert!(
        refused.names_the_option("font-families"),
        "{}",
        refused.report
    );

    let allowed = project.render(&["font-families=2048"]);

    allowed.succeeded();
    assert!(allowed.skipped().is_empty(), "{}", allowed.report);
}

#[test]
fn fewer_fallbacks_may_be_allowed_than_the_default() {
    let project =
        in_theme("extends: default\nfont:\n  fallbacks: [Noto Serif, M+ 1mn, Noto Serif]\n");
    assert!(project.render(&[]).succeeded().skipped().is_empty());

    let rendered = project.render(&["font-fallbacks=1"]);

    rendered.succeeded();
    assert!(
        rendered
            .skipped()
            .iter()
            .any(|line| line.contains("the first 1 are used")),
        "{}",
        rendered.report
    );
    assert!(
        rendered.names_the_option("font-fallbacks"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_shorter_leader_may_be_required_than_the_default() {
    let project = in_theme("extends: default\ntoc:\n  dot-leader-content: '. . '\n");
    assert!(project.render(&[]).succeeded().skipped().is_empty());

    let rendered = project.render(&["toc-leader=2"]);

    rendered.succeeded();
    assert!(
        rendered
            .skipped()
            .iter()
            .any(|line| line.contains("toc_dot_leader_content")),
        "{}",
        rendered.report
    );
    assert!(
        rendered.names_the_option("toc-leader"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_shorter_expression_may_be_required_than_the_default() {
    let project = in_theme("extends: default\nbase:\n  font-size: 10 + 1\n");
    assert!(project.render(&[]).succeeded().skipped().is_empty());

    let rendered = project.render(&["theme-expression=3"]);

    rendered.succeeded();
    assert!(
        rendered
            .skipped()
            .iter()
            .any(|line| line.contains("base_font_size\"")
                && line.contains("raise it with --limit theme-expression=N")),
        "{}",
        rendered.report
    );
}

#[test]
fn with_no_limit_given_the_output_is_the_same_as_with_every_default_given() {
    let project = in_theme(BRAND);
    let defaults = [
        "reference-growth=1MiB",
        "reference-estimate=16MiB",
        "conditional-rounds=16",
        "theme-applications=256",
        "theme-text=8MiB",
        "theme-file-text=4MiB",
        "theme-values=200000",
        "theme-terms=200000",
        "theme-stored=16MiB",
        "theme-file-size=1MiB",
        "theme-files=32",
        "theme-depth=64",
        "theme-events=100000",
        "theme-expression=1000",
        "font-families=1024",
        "font-files=256",
        "font-faces=256",
        "font-fallbacks=16",
        "font-file-size=32MiB",
        "font-total-size=128MiB",
        "toc-leader=100",
    ];

    let unset = project.render(&[]);
    let set = project.render(&defaults);

    unset.succeeded();
    set.succeeded();
    assert_eq!(unset.pdf, set.pdf);
}

#[test]
fn more_applications_may_be_allowed_than_the_default() {
    // Ten section themes, each applying the default and one file 30 times:
    // 310 applications in all.
    let again = vec!["'./a.yml !important'"; 30].join(", ");
    let mut project = Project::new().with("a.yml", "base:\n  font-size: 11\n");
    let mut source = String::from("= T\n:pdf-themesdir: {docdir}\n\n");
    for theme in 0..10 {
        project = project.with(
            &format!("s{theme}-theme.yml"),
            &format!("extends: [default, {again}]\n"),
        );
        let _ = write!(source, "[theme=s{theme}]\n== S{theme}\n\nx\n\n");
    }
    let project = project.with("doc.adoc", &source);
    let refused = project.render(&[]);
    refused.succeeded();
    assert!(
        refused.names_the_option("theme-applications"),
        "{}",
        refused.report
    );

    let allowed = project.render(&["theme-applications=400"]);

    allowed.succeeded();
    assert!(allowed.skipped().is_empty(), "{}", allowed.report);
}

#[test]
fn less_text_may_be_allowed_for_one_theme_file_than_the_default() {
    // The alias stands for 4,000 bytes five times over: 20,000, against the
    // default theme's file of fewer.
    let value = "x".repeat(4_000);
    let theme = format!("extends: default\nlong: &l '{value}'\nkeys: [*l, *l, *l, *l, *l]\n");
    let project = in_theme(&theme);
    project.render(&[]).succeeded();

    let rendered = project.render(&["theme-file-text=16KiB"]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(line.contains("more than 16384 bytes of text"), "{line}");
    assert!(line.contains("the default theme is used"), "{line}");
    assert!(
        rendered.names_the_option("theme-file-text"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_section_under_a_replaced_document_theme_is_set_in_the_default_too() {
    let project = Project::new()
        .with("brand-theme.yml", BRAND)
        .with("other-theme.yml", BRAND)
        .with_fonts()
        .with(
            "doc.adoc",
            "= Title\n:pdf-themesdir: {docdir}\n:pdf-theme: brand\n\
             :pdf-fontsdir: {docdir}/fonts\n\nBefore.\n\n[theme=other]\n== Other\n\nx\n",
        );

    let rendered = project.render(&["font-file-size=1KiB"]);

    rendered.succeeded();
    let skipped = rendered.skipped();
    assert!(
        skipped.iter().any(
            |line| line.contains("\"pdf-theme\"") && line.contains("the default theme is used")
        ),
        "{}",
        rendered.report
    );
    assert!(
        skipped
            .iter()
            .any(|line| line.contains("section theme \"other\"")
                && line.contains("the document's theme is used")),
        "{}",
        rendered.report
    );
    assert!(
        !rendered.faces().iter().any(|face| face.contains("Mono")),
        "{:?}",
        rendered.faces()
    );
}

#[test]
fn a_larger_theme_file_may_be_allowed_than_the_default() {
    // Two mebibytes, nearly all of it a comment.
    let comment = format!("# {}\n", "x".repeat(1_000)).repeat(2_100);
    let project = in_theme(&format!("{comment}extends: default\n"));
    let refused = project.render(&[]);
    refused.succeeded();
    assert!(
        refused.names_the_option("theme-file-size"),
        "{}",
        refused.report
    );

    let allowed = project.render(&["theme-file-size=4MiB"]);

    allowed.succeeded();
    assert!(allowed.skipped().is_empty(), "{}", allowed.report);
}

#[test]
fn a_longer_leader_may_be_allowed_than_the_default() {
    let project = Project::new()
        .with(
            "brand-theme.yml",
            &format!(
                "extends: default\ntoc:\n  dot-leader-content: '{}'\n",
                ". ".repeat(75)
            ),
        )
        .with(
            "doc.adoc",
            "= Title\n:pdf-themesdir: {docdir}\n:pdf-theme: brand\n:toc:\n\n== One\n\nx\n",
        );
    let refused = project.render(&[]);
    refused.succeeded();
    assert!(refused.names_the_option("toc-leader"), "{}", refused.report);

    let allowed = project.render(&["toc-leader=200"]);

    allowed.succeeded();
    assert!(allowed.skipped().is_empty(), "{}", allowed.report);
}

#[test]
fn a_document_without_references_renders_with_no_growth_allowed() {
    // The title is printed on the title page, in the contents and above
    // the chapter's text; the quotes and dashes grow in bytes. None of that
    // is a reference's.
    let project = Project::new().with(
        "doc.adoc",
        "= A Rather Long Title for a Book\n:doctype: book\n:toc:\n\n\
         == It's a chapter -- isn't it?\n\nThe author's words... and the \
         reader's (C) -- all 'quoted'.\n",
    );

    project.render(&["reference-growth=0"]).succeeded();
    let refused = referring_ten_times().render(&["reference-growth=0"]);
    refused.failed_with(DATA_ERROR);
}
