//! An author's own theme and font files, through the real binary.
//!
//! Each test builds a project of its own: a document, the theme files it names
//! and the fonts they name. What is checked is what an author sees: the exit
//! code, the report on standard error and the typefaces in the PDF.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};
use std::{fs, process};

/// The date every test renders under, so output never depends on the day.
const DATE: &str = "2026-08-16";

/// Exit codes, as `exit.rs` gives them.
const DATA_ERROR: i32 = 65;
const SOFTWARE: i32 = 70;
const NO_PERMISSION: i32 = 77;
const CANNOT_CREATE: i32 = 73;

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
        let root =
            std::env::temp_dir().join(format!("adocpdf-theme-files-{}-{unique}", process::id()));
        drop(fs::remove_dir_all(&root));
        fs::create_dir_all(&root).expect("can create the project");
        Self { root }
    }

    /// Writes `text` to `path` within the project.
    fn with(self, path: &str, text: &str) -> Self {
        let at = self.root.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        fs::write(at, text).unwrap();
        self
    }

    /// Copies the four faces of a stand-in that ships with the program into
    /// `dir`, called `brand-STYLE.ttf`: a font no theme that ships names.
    fn with_fonts(self, dir: &str) -> Self {
        let shipped = Path::new(env!("CARGO_MANIFEST_DIR")).join("../adocpdf-theme/assets/fonts");
        fs::create_dir_all(self.root.join(dir)).unwrap();
        for style in ["regular", "bold", "italic", "bold_italic"] {
            fs::copy(
                shipped.join(format!("adocpdf-mono-{style}.ttf")),
                self.root.join(dir).join(format!("brand-{style}.ttf")),
            )
            .unwrap();
        }
        self
    }

    fn render(&self, extra: &[&str]) -> Rendered {
        self.render_document("doc.adoc", extra)
    }

    /// Renders `document`, a path within the project, from the project root.
    fn render_document(&self, document: &str, extra: &[&str]) -> Rendered {
        let output_path = self.root.join("out.pdf");
        drop(fs::remove_file(&output_path));
        let output: Output = Command::new(env!("CARGO_BIN_EXE_adocpdf"))
            .arg(self.root.join(document))
            .arg(&output_path)
            .args(["--date", DATE])
            .args(extra)
            .current_dir(&self.root)
            .output()
            .expect("the binary runs");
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
    /// The typefaces in the PDF, without the prefix of a subset.
    fn faces(&self) -> Vec<String> {
        let pdf = self.pdf.as_ref().expect("a PDF was written");
        let text = String::from_utf8_lossy(pdf);
        let mut faces: Vec<String> = text
            .split("/BaseFont")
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
            .collect();
        faces.sort();
        faces.dedup();
        faces
    }

    /// Each page's width and height, in points, from its media box.
    fn page_sizes(&self) -> Vec<(f64, f64)> {
        let pdf = self.pdf.as_ref().expect("a PDF was written");
        String::from_utf8_lossy(pdf)
            .split("/MediaBox")
            .skip(1)
            .filter_map(|rest| {
                let inside = rest.trim_start().strip_prefix('[')?.split(']').next()?;
                let numbers: Vec<f64> = inside
                    .split_whitespace()
                    .filter_map(|number| number.parse().ok())
                    .collect();
                match numbers[..] {
                    [left, bottom, right, top] => Some((right - left, top - bottom)),
                    _ => None,
                }
            })
            .collect()
    }

    /// The lines of the report that name something skipped.
    fn skipped(&self) -> Vec<&str> {
        self.report
            .lines()
            .filter(|line| line.starts_with("adocpdf: skipped"))
            .collect()
    }

    fn succeeded(&self) -> &Self {
        assert_eq!(self.code, 0, "the render failed: {}", self.report);
        self
    }

    fn failed_with(&self, code: i32) -> &Self {
        assert_eq!(self.code, code, "{}", self.report);
        assert!(self.pdf.is_none(), "a failed render leaves no output");
        self
    }
}

/// A document whose header has `attributes`, with bold and italic text.
fn document(attributes: &str) -> String {
    format!("= Title\n{attributes}\n\nSome *bold* and _italic_ text.\n")
}

const IN_THEMES: &str = ":pdf-themesdir: {docdir}/themes\n";

const BRAND: &str = "extends: default
font:
  catalog:
    Brand:
      normal: brand-regular.ttf
      bold: brand-bold.ttf
      italic: brand-italic.ttf
      bold_italic: brand-bold_italic.ttf
page:
  margin: [1in, 1in]
base:
  font-family: Brand
  font-size: 12
";

#[test]
fn an_author_s_theme_and_fonts_are_found_by_name_and_set_the_text() {
    let project = Project::new()
        .with("themes/my-theme.yml", BRAND)
        .with_fonts("fonts")
        .with(
            "doc.adoc",
            &document(&format!(
                "{IN_THEMES}:pdf-theme: my\n:pdf-fontsdir: {{docdir}}/fonts"
            )),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
    let faces = rendered.faces();
    for face in [
        "AdocpdfMono-Regular",
        "AdocpdfMono-Bold",
        "AdocpdfMono-Italic",
    ] {
        assert!(faces.iter().any(|known| known == face), "{faces:?}");
    }
}

#[test]
fn the_command_line_s_theme_wins_over_the_document_s_and_silences_it() {
    // A themes directory would be where the command line's name is looked for
    // too, as in the reference, so the document names its theme by its file.
    let project = Project::new()
        .with("themes/my-theme.yml", BRAND)
        .with_fonts("fonts")
        .with(
            "doc.adoc",
            &document(":pdf-theme: themes/my-theme.yml\n:pdf-fontsdir: {docdir}/fonts"),
        );

    let rendered = project.render(&["--theme", "default-sans"]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
    let faces = rendered.faces();
    assert!(
        faces.iter().any(|face| face.starts_with("NotoSans")),
        "{faces:?}"
    );
    assert!(
        !faces.iter().any(|face| face.starts_with("AdocpdfMono")),
        "{faces:?}"
    );
}

/// The faces of the Brand theme's fonts, which only it names.
fn has_the_brand_faces(rendered: &Rendered) {
    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
    let faces = rendered.faces();
    assert!(
        faces.iter().any(|face| face == "AdocpdfMono-Regular"),
        "{faces:?}"
    );
}

#[test]
fn the_document_s_directory_in_its_theme_s_path_is_where_the_theme_is() {
    // Asciidoctor puts the document's directory in place of `{docdir}` in a
    // header entry, so the path is absolute there and found.
    let project = Project::new()
        .with("themes/my-theme.yml", BRAND)
        .with_fonts("fonts")
        .with(
            "doc.adoc",
            &document(
                ":pdf-theme: {docdir}/themes/my-theme.yml
:pdf-fontsdir: {docdir}/fonts",
            ),
        );

    has_the_brand_faces(&project.render(&[]));
}

#[test]
fn a_theme_s_name_with_the_document_s_directory_is_not_found_as_in_the_reference() {
    let project = Project::new()
        .with("themes/custom-theme.yml", BRAND)
        .with_fonts("themes")
        .with("doc.adoc", &document(":pdf-theme: {docdir}/themes/custom"));

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(
        rendered
            .report
            .contains(r#"attribute "pdf-theme" with value "{docdir}/themes/custom""#),
        "{}",
        rendered.report
    );
    assert!(
        !rendered
            .faces()
            .iter()
            .any(|face| face.starts_with("AdocpdfMono")),
        "{:?}",
        rendered.faces()
    );
}

#[test]
fn a_theme_s_path_with_the_document_s_directory_is_not_in_the_themes_directory() {
    // The path is absolute in the reference, so the themes directory, which
    // a name is looked for in, does not apply to it.
    let project = Project::new()
        .with("themes/my-theme.yml", BRAND)
        .with_fonts("fonts")
        .with(
            "doc.adoc",
            &document(
                ":pdf-themesdir: {docdir}/elsewhere\n\
                 :pdf-theme: {docdir}/themes/my-theme.yml\n:pdf-fontsdir: {docdir}/fonts",
            ),
        );

    has_the_brand_faces(&project.render(&[]));
}

#[test]
fn each_fonts_directory_may_begin_with_the_document_s_directory() {
    let project = Project::new()
        .with("themes/my-theme.yml", BRAND)
        .with_fonts("more-fonts")
        .with(
            "doc.adoc",
            &document(&format!(
                "{IN_THEMES}:pdf-theme: my
:pdf-fontsdir: {{docdir}}/fonts;{{docdir}}/more-fonts"
            )),
        );
    fs::create_dir_all(project.root.join("fonts")).unwrap();

    has_the_brand_faces(&project.render(&[]));
}

#[test]
fn a_theme_file_named_on_the_command_line_is_read() {
    let project = Project::new()
        .with(
            "look.yml",
            "base:\n  font-family: Courier\n  font-color: 000000\n",
        )
        .with("doc.adoc", &document(""));

    let rendered = project.render(&["--theme", "look.yml"]);

    rendered.succeeded();
    assert!(
        rendered
            .faces()
            .iter()
            .any(|face| face.starts_with("AdocpdfMono"))
    );
}

#[test]
fn a_theme_file_is_looked_for_beside_the_document_not_where_the_program_runs() {
    let project = Project::new()
        .with("look.yml", "base:\n  font-family: Courier\n")
        .with("sub/look.yml", "base:\n  font-family: Helvetica\n")
        .with("sub/book.adoc", &document(":pdf-theme: look.yml"));

    let root = project.root.to_str().unwrap().to_owned();
    let rendered = project.render_document("sub/book.adoc", &["--project-root", &root]);

    rendered.succeeded();
    let faces = rendered.faces();
    assert!(
        faces.iter().any(|face| face.starts_with("AdocpdfSans")),
        "{faces:?}"
    );
    assert!(
        !faces.iter().any(|face| face.starts_with("AdocpdfMono")),
        "{faces:?}"
    );
}

#[test]
fn a_theme_that_cannot_be_found_is_reported_and_the_default_is_used() {
    let project = Project::new().with("doc.adoc", &document(":pdf-theme: nowhere"));

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert_eq!(rendered.skipped().len(), 1, "{}", rendered.report);
    let line = rendered.skipped()[0];
    assert!(
        line.contains(r#"attribute "pdf-theme" with value "nowhere""#),
        "{line}"
    );
    assert!(line.contains("the default theme is used"), "{line}");
    assert!(line.ends_with("at line 2, column 1"), "{line}");
    assert!(
        rendered
            .faces()
            .iter()
            .any(|face| face.starts_with("NotoSerif"))
    );
}

#[test]
fn a_theme_that_is_not_yaml_is_reported_with_its_file_and_line() {
    let project = Project::new()
        .with("themes/bad-theme.yml", "base:\n  font-size: [12\n")
        .with(
            "doc.adoc",
            &document(&format!("{IN_THEMES}:pdf-theme: bad")),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(line.contains("themes/bad-theme.yml line 3"), "{line}");
    assert!(line.contains("the default theme is used"), "{line}");
}

#[test]
fn themes_that_extend_each_other_are_each_loaded_once() {
    let project = Project::new()
        .with(
            "themes/a-theme.yml",
            "extends: ./b-theme.yml\nbase:\n  font-size: 12\n",
        )
        .with("themes/b-theme.yml", "extends: [default, ./a-theme.yml]\n")
        .with("doc.adoc", &document(&format!("{IN_THEMES}:pdf-theme: a")));

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
}

#[test]
fn a_parent_that_does_not_exist_is_named_with_the_file_that_extends_it() {
    let project = Project::new()
        .with("themes/child-theme.yml", "extends: absent\n")
        .with(
            "doc.adoc",
            &document(&format!("{IN_THEMES}:pdf-theme: child")),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(
        line.contains("themes/absent-theme.yml does not exist, which "),
        "{line}"
    );
    assert!(line.contains("themes/child-theme.yml extends"), "{line}");
}

#[test]
fn a_theme_that_extends_out_of_the_root_stops_the_render_naming_who_asked() {
    let project = Project::new()
        .with("themes/out-theme.yml", "extends: ../../secret.yml\n")
        .with(
            "doc.adoc",
            &document(&format!("{IN_THEMES}:pdf-theme: out")),
        );

    let rendered = project.render(&[]);

    rendered.failed_with(NO_PERMISSION);
    let report = &rendered.report;
    assert!(report.contains("secret.yml, which extends in "), "{report}");
    assert!(
        report.contains("themes/out-theme.yml names, is outside the project root"),
        "{report}"
    );
}

#[test]
fn a_theme_named_on_the_command_line_outside_the_root_is_refused() {
    let project = Project::new().with("doc.adoc", &document(""));

    let rendered = project.render(&["--theme", "../elsewhere.yml"]);

    rendered.failed_with(NO_PERMISSION);
    assert!(
        rendered.report.contains(r#"option "--theme""#),
        "{}",
        rendered.report
    );
}

#[cfg(unix)]
#[test]
fn a_font_through_a_link_out_of_the_root_is_refused() {
    let project = Project::new()
        .with(
            "themes/linked-theme.yml",
            "extends: default\nfont:\n  catalog:\n    L: link.ttf\nbase:\n  font-family: L\n",
        )
        .with(
            "doc.adoc",
            &document(&format!(
                "{IN_THEMES}:pdf-theme: linked\n:pdf-fontsdir: {{docdir}}/fonts"
            )),
        );
    let outside = Project::new().with_fonts("fonts");
    fs::create_dir_all(project.root.join("fonts")).unwrap();
    std::os::unix::fs::symlink(
        outside.root.join("fonts/brand-regular.ttf"),
        project.root.join("fonts/link.ttf"),
    )
    .unwrap();

    let rendered = project.render(&[]);

    rendered.failed_with(NO_PERMISSION);
    assert!(
        rendered.report.contains("the font catalog of theme linked"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_remote_font_is_named_and_never_fetched() {
    let project = Project::new()
        .with(
            "themes/remote-theme.yml",
            "extends: default\nfont:\n  catalog:\n    R: https://example.com/r.ttf\nbase:\n  font-family: R\n",
        )
        .with("doc.adoc", &document(&format!("{IN_THEMES}:pdf-theme: remote")));

    let rendered = project.render(&[]);

    rendered.failed_with(DATA_ERROR);
    assert!(
        rendered
            .report
            .contains("https://example.com/r.ttf not found"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_style_the_family_lacks_stops_the_render_naming_both() {
    let project = Project::new()
        .with(
            "themes/one-theme.yml",
            "extends: default\nfont:\n  catalog:\n    One:\n      normal: brand-regular.ttf\nbase:\n  font-family: One\n",
        )
        .with_fonts("fonts")
        .with("doc.adoc", &document(&format!("{IN_THEMES}:pdf-theme: one\n:pdf-fontsdir: {{docdir}}/fonts")));

    let rendered = project.render(&[]);

    rendered.failed_with(SOFTWARE);
    assert!(
        rendered
            .report
            .contains(r#"the font family "One" has no bold face"#),
        "{}",
        rendered.report
    );
}

#[test]
fn a_family_nobody_provides_stops_the_render_naming_the_key() {
    let project = Project::new()
        .with(
            "themes/nope-theme.yml",
            "extends: default\nbase:\n  font-family: Nope\n",
        )
        .with(
            "doc.adoc",
            &document(&format!("{IN_THEMES}:pdf-theme: nope")),
        );

    let rendered = project.render(&[]);

    rendered.failed_with(SOFTWARE);
    assert!(
        rendered
            .report
            .contains(r#"the font family "Nope", which no font provides (base_font_family at "#),
        "{}",
        rendered.report
    );
    assert!(
        rendered.report.contains("themes/nope-theme.yml line 3)"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_file_that_is_not_a_font_is_named() {
    let project = Project::new()
        .with(
            "themes/text-theme.yml",
            "extends: default\nfont:\n  catalog:\n    T: text.ttf\nbase:\n  font-family: T\n",
        )
        .with("fonts/text.ttf", "not a font")
        .with(
            "doc.adoc",
            &document(&format!(
                "{IN_THEMES}:pdf-theme: text\n:pdf-fontsdir: {{docdir}}/fonts"
            )),
        );

    let rendered = project.render(&[]);

    rendered.failed_with(SOFTWARE);
    assert!(
        rendered.report.contains("fonts/text.ttf"),
        "{}",
        rendered.report
    );
}

#[test]
fn symbol_is_reported_and_the_text_keeps_the_family_it_had() {
    let project = Project::new()
        .with(
            "themes/sym-theme.yml",
            "extends: default\nbase:\n  font-family: Symbol\n",
        )
        .with(
            "doc.adoc",
            &document(&format!("{IN_THEMES}:pdf-theme: sym")),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert_eq!(rendered.skipped().len(), 1, "{}", rendered.report);
    let line = rendered.skipped()[0];
    assert!(
        line.contains(r#"key "base_font_family" with value "Symbol", which means nothing to it"#),
        "{line}"
    );
    assert!(line.ends_with("themes/sym-theme.yml line 3"), "{line}");
    assert!(rendered.faces().iter().any(|face| face == "NotoSerif"));
}

#[test]
fn helvetica_needs_no_catalog_and_is_set_in_its_stand_in() {
    let project = Project::new()
        .with(
            "themes/plain-theme.yml",
            "base:\n  font-family: Helvetica\n",
        )
        .with(
            "doc.adoc",
            &document(&format!("{IN_THEMES}:pdf-theme: plain")),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
    let faces = rendered.faces();
    assert!(
        faces.iter().any(|face| face == "AdocpdfSans-Regular"),
        "{faces:?}"
    );
    assert!(
        faces.iter().any(|face| face == "AdocpdfSans-Bold"),
        "{faces:?}"
    );
}

#[test]
fn greek_and_cyrillic_in_helvetica_are_set_in_its_stand_in() {
    let project = Project::new()
        .with(
            "themes/plain-theme.yml",
            "base:\n  font-family: Helvetica\n",
        )
        .with(
            "doc.adoc",
            &format!("= Doc\n{IN_THEMES}:pdf-theme: plain\n\nαβγ ΑΒΓ Жж\n"),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
    let faces = rendered.faces();
    assert!(
        faces.iter().all(|face| face.starts_with("AdocpdfSans")),
        "{faces:?}"
    );
}

#[test]
fn what_an_author_s_theme_asks_for_in_vain_is_reported_with_its_place() {
    let project = Project::new()
        .with(
            "themes/vain-theme.yml",
            "extends: default\nbase:\n  font-colr: 333333\ntable:\n  border-color: 000000\nheading:\n  font-color: $nope\n",
        )
        .with("doc.adoc", &document(&format!("{IN_THEMES}:pdf-theme: vain")));

    let rendered = project.render(&[]);

    rendered.succeeded();
    let report = rendered.skipped().join("\n");
    for expected in [
        r#"theme key "base_font_colr", which is not known at "#,
        "themes/vain-theme.yml line 3",
        r#"theme key "table_border_color", which has no effect yet at "#,
        "themes/vain-theme.yml line 5",
        r#"theme variable "$nope", which no key before it has at "#,
        "themes/vain-theme.yml line 7",
    ] {
        assert!(report.contains(expected), "{expected}\nin\n{report}");
    }
}

#[test]
fn a_variable_of_the_author_s_own_is_used_and_not_reported() {
    let project = Project::new()
        .with(
            "themes/brand-theme.yml",
            "extends: default\nbrand:\n  blue: 0000AA\nheading:\n  font-color: $brand-blue\n",
        )
        .with(
            "doc.adoc",
            &document(&format!("{IN_THEMES}:pdf-theme: brand")),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
}

#[test]
fn aliases_that_multiply_are_refused_quickly_naming_the_file() {
    let mut bomb = String::from("a: &a [x, x, x, x, x, x, x, x, x, x]\n");
    for (name, inner) in ["b", "c", "d", "e", "f", "g", "h"]
        .iter()
        .zip(["a", "b", "c", "d", "e", "f", "g"])
    {
        let list = vec![format!("*{inner}"); 10].join(", ");
        let _ = writeln!(bomb, "{name}: &{name} [{list}]");
    }
    let project = Project::new().with("themes/bomb-theme.yml", &bomb).with(
        "doc.adoc",
        &document(&format!("{IN_THEMES}:pdf-theme: bomb")),
    );

    let started = std::time::Instant::now();
    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(started.elapsed().as_secs() < 30);
    assert!(
        rendered.skipped()[0].contains("themes/bomb-theme.yml"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_section_is_set_under_a_theme_file_with_its_own_fonts() {
    let project = Project::new()
        .with("themes/my-theme.yml", BRAND)
        .with_fonts("fonts")
        .with(
            "doc.adoc",
            &format!(
                "= Title\n{IN_THEMES}:pdf-fontsdir: {{docdir}}/fonts\n\nBefore.\n\n[theme=my]\n== Mine\n\nSome *bold* text.\n"
            ),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(
        rendered
            .faces()
            .iter()
            .any(|face| face == "AdocpdfMono-Bold")
    );
    assert!(rendered.faces().iter().any(|face| face == "NotoSerif"));
}

#[test]
fn a_section_s_theme_file_that_cannot_be_read_names_the_file_and_the_section() {
    let project = Project::new()
        .with("themes/broken-theme.yml", "base: [x\n")
        .with(
            "doc.adoc",
            &format!("= Title\n{IN_THEMES}\n[theme=broken]\n== Mine\n\nText.\n"),
        );

    let rendered = project.render(&[]);

    rendered.failed_with(DATA_ERROR);
    assert!(
        rendered.report.contains("themes/broken-theme.yml line 2"),
        "{}",
        rendered.report
    );
    assert!(
        rendered.report.contains(r#"section "Mine" declares it"#),
        "{}",
        rendered.report
    );
}

#[test]
fn an_author_s_own_wide_is_used_for_a_section_declaring_wide() {
    let project = Project::new()
        .with("themes/wide-theme.yml", BRAND)
        .with_fonts("fonts")
        .with(
            "doc.adoc",
            &format!(
                "= Title\n{IN_THEMES}:pdf-fontsdir: {{docdir}}/fonts\n\n[theme=wide]\n== Wide\n\nText.\n"
            ),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(
        rendered
            .faces()
            .iter()
            .any(|face| face == "AdocpdfMono-Regular")
    );
}

#[test]
fn the_wide_that_ships_is_used_where_the_themes_directory_has_none() {
    let project = Project::new()
        .with("themes/brand-theme.yml", BRAND)
        .with_fonts("fonts")
        .with(
            "doc.adoc",
            &format!(
                "= Title\n{IN_THEMES}:pdf-theme: brand\n:pdf-fontsdir: {{docdir}}/fonts\n\n\
                 Upright.\n\n[theme=wide]\n== Wide\n\nText.\n"
            ),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
    let sizes = rendered.page_sizes();
    assert!(
        sizes.iter().any(|(width, height)| width > height),
        "no landscape page: {sizes:?}"
    );
}

#[test]
fn a_broken_section_theme_no_section_names_is_not_read() {
    let project = Project::new()
        .with("themes/large-print-theme.yml", "base: [unclosed\n")
        .with("doc.adoc", &format!("= Title\n{IN_THEMES}\nText.\n"));

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
}

/// A project whose theme divides words in `language`, and whose text has
/// words long enough to be divided.
fn hyphenated(language: &str) -> Project {
    Project::new()
        .with(
            "themes/words-theme.yml",
            &format!("extends: default\nbase:\n  hyphens: {language}\n  text-align: justify\n"),
        )
        .with(
            "doc.adoc",
            &format!(
                "= Title\n{IN_THEMES}:pdf-theme: words\n\n{}\n",
                "Incomprehensibilities characterise counterrevolutionaries. ".repeat(12)
            ),
        )
}

/// The lines of the report about `base_hyphens`.
fn about_hyphens(rendered: &Rendered) -> Vec<&str> {
    rendered
        .skipped()
        .into_iter()
        .filter(|line| line.contains("base_hyphens"))
        .collect()
}

#[test]
fn english_named_as_the_reference_names_it_renders() {
    let rendered = hyphenated("en_us").render(&[]);

    rendered.succeeded();
    assert!(about_hyphens(&rendered).is_empty(), "{}", rendered.report);
}

#[test]
fn a_language_the_reference_does_not_know_is_reported_and_the_pdf_written() {
    let rendered = hyphenated("en-GB").render(&[]);

    rendered.succeeded();
    let report = about_hyphens(&rendered);
    assert_eq!(report.len(), 1, "{}", rendered.report);
    for expected in [
        r#"theme key "base_hyphens" with value "en-GB", which means nothing to it"#,
        "themes/words-theme.yml line 3",
    ] {
        assert!(
            report[0].contains(expected),
            "{expected}\nin\n{}",
            report[0]
        );
    }
}

#[test]
fn the_document_s_language_the_reference_does_not_know_is_reported_and_the_pdf_written() {
    let project = Project::new()
        .with(
            "themes/words-theme.yml",
            "extends: default\nbase:\n  hyphens: true\n",
        )
        .with(
            "doc.adoc",
            &format!("= Title\n:lang: xx\n{IN_THEMES}:pdf-theme: words\n\nText.\n"),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    let report = about_hyphens(&rendered);
    assert_eq!(report.len(), 1, "{}", rendered.report);
    for expected in [r#""xx""#, "themes/words-theme.yml line 3"] {
        assert!(
            report[0].contains(expected),
            "{expected}\nin\n{}",
            report[0]
        );
    }
}

#[test]
fn a_language_whose_words_are_not_divided_here_is_reported_once() {
    let rendered = hyphenated("id").render(&[]);

    rendered.succeeded();
    let report = about_hyphens(&rendered);
    assert_eq!(report.len(), 1, "{}", rendered.report);
    for expected in ["words are not divided", "themes/words-theme.yml line 3"] {
        assert!(
            report[0].contains(expected),
            "{expected}\nin\n{}",
            report[0]
        );
    }
}

#[test]
fn a_theme_file_on_the_command_line_is_in_the_document_s_themes_directory() {
    // As in the reference, where `--theme` is `-a pdf-theme=` and a `.yml`
    // is joined onto the themes directory.
    let project = Project::new()
        .with("look.yml", "base:\n  font-family: Times-Roman\n")
        .with("themes/look.yml", "base:\n  font-family: Courier\n")
        .with("doc.adoc", &document(IN_THEMES.trim_end()));

    let rendered = project.render(&["--theme", "look.yml"]);

    rendered.succeeded();
    let faces = rendered.faces();
    assert!(
        faces.iter().any(|face| face.starts_with("AdocpdfMono")),
        "{faces:?}"
    );
    assert!(
        !faces.iter().any(|face| face.starts_with("AdocpdfSerif")),
        "{faces:?}"
    );
}

#[test]
fn a_theme_named_after_the_header_changes_nothing_and_is_reported() {
    let project = Project::new().with(
        "doc.adoc",
        "= Title\n\n== One\n\nText.\n\n:pdf-theme: default-sans\n\n== Two\n\nMore.\n",
    );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert_eq!(
        rendered.skipped(),
        [r#"adocpdf: skipped attribute "pdf-theme" after the header at line 7, column 1"#]
    );
    assert!(
        !rendered
            .faces()
            .iter()
            .any(|face| face.starts_with("NotoSans"))
    );
}

#[test]
fn japanese_is_printed_with_the_fallback_fonts_and_reported_without_them() {
    let project = Project::new().with("doc.adoc", "= T\n\n日本 日本\n");

    let plain = project.render(&[]);
    let with_fallbacks = project.render(&["--theme", "default-with-font-fallbacks"]);

    plain.succeeded();
    assert_eq!(plain.skipped().len(), 2, "{}", plain.report);
    assert!(plain.skipped()[0].contains("U+65E5"));
    with_fallbacks.succeeded();
    assert!(
        with_fallbacks.skipped().is_empty(),
        "{}",
        with_fallbacks.report
    );
}

#[test]
fn the_command_line_s_name_is_looked_for_in_the_themes_directory_as_there() {
    let project = Project::new()
        .with("themes/my-theme.yml", "extends: default\n")
        .with("doc.adoc", &document(&format!("{IN_THEMES}:pdf-theme: my")));

    let rendered = project.render(&["--theme", "default-sans"]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(
        line.contains(r#"option "--theme" with value "default-sans""#),
        "{line}"
    );
    assert!(
        line.contains("themes/default-sans-theme.yml does not exist"),
        "{line}"
    );
}

#[test]
fn a_file_that_is_not_a_font_stops_nothing_where_no_text_is_set_in_it() {
    let project = Project::new()
        .with(
            "themes/unused-theme.yml",
            "extends: default\nfont:\n  catalog:\n    merge: true\n    Unused: junk.ttf\n",
        )
        .with("fonts/junk.ttf", "not a font")
        .with(
            "doc.adoc",
            &document(&format!(
                "{IN_THEMES}:pdf-theme: unused\n:pdf-fontsdir: {{docdir}}/fonts;GEM_FONTS_DIR"
            )),
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(rendered.skipped().is_empty(), "{}", rendered.report);
}

/// A theme of 32 files: the default, and `a.yml` 30 times, which has an
/// unknown key.
fn insisting(project: Project, name: &str) -> Project {
    let again = vec!["'./a.yml !important'"; 30].join(", ");
    project
        .with(
            &format!("themes/{name}-theme.yml"),
            &format!("extends: [default, {again}]\n"),
        )
        .with("themes/a.yml", "unknown-key: 1\n")
}

#[test]
fn a_problem_two_section_themes_share_is_reported_once() {
    let project = insisting(insisting(Project::new(), "one"), "two").with(
        "doc.adoc",
        &format!(
            "= Title\n{IN_THEMES}\n[theme=one]\n== One\n\nText.\n\n[theme=two]\n== Two\n\nText.\n"
        ),
    );

    let rendered = project.render(&[]);

    rendered.succeeded();
    let unknown = rendered
        .skipped()
        .into_iter()
        .filter(|line| line.contains("unknown_key"))
        .count();
    assert_eq!(unknown, 1, "{}", rendered.report);
}

#[test]
fn section_themes_that_apply_too_many_files_are_replaced_naming_the_limit() {
    let names = ["s1", "s2", "s3", "s4", "s5", "s6", "s7", "s8", "s9"];
    let mut project = Project::new();
    let mut source = format!("= Title\n{IN_THEMES}\n");
    for name in names {
        project = insisting(project, name);
        let _ = write!(source, "[theme={name}]\n== {name}\n\nText.\n\n");
    }
    let project = project.with("doc.adoc", &source);

    let rendered = project.render(&[]);

    rendered.succeeded();
    let replaced: Vec<&str> = rendered
        .skipped()
        .into_iter()
        .filter(|line| line.contains("the document's theme is used"))
        .collect();
    assert!(!replaced.is_empty(), "{}", rendered.report);
    assert!(
        replaced.iter().all(|line| line.contains("more than 256")
            && line.contains("raise it with --limit theme-applications=N")),
        "{}",
        rendered.report
    );
    // The first themes fit, and what they spent stays spent: the ones after
    // them are the ones replaced.
    assert!(
        !rendered.report.contains("section theme \"s1\""),
        "{}",
        rendered.report
    );
}

#[test]
fn a_document_theme_that_insists_on_a_large_file_renders_in_seconds() {
    // Nearly 1 MiB: the text of nine applications passes 8 MiB before their
    // 36,000 values pass any limit of the work.
    let value = "x".repeat(240);
    let keys: String = (0..4_000).fold(String::new(), |mut keys, key| {
        let _ = writeln!(keys, "k{key}: {value}");
        keys
    });
    let again = vec!["'./a.yml !important'"; 31].join(", ");
    let project = Project::new()
        .with("a.yml", &keys)
        .with("t0.yml", &format!("extends: [{again}]\n"))
        .with("doc.adoc", "= S\n:pdf-theme: t0.yml\n\nx\n");

    let started = std::time::Instant::now();
    let rendered = project.render(&[]);

    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
    rendered.succeeded();
    assert!(
        rendered.report.contains("more than 8388608 bytes"),
        "{}",
        rendered.report
    );
}

#[test]
fn a_leader_of_450_kb_is_reported_with_the_limit_and_the_render_ends() {
    let mut source = String::from("= Title\n:toc:\n:pdf-theme: long.yml\n\n");
    for heading in 0..50 {
        let _ = write!(source, "== Heading {heading}\n\nText.\n\n");
    }
    let project = Project::new()
        .with(
            "long.yml",
            &format!(
                "extends: default\ntoc:\n  dot-leader-content: '{}'\n",
                ". ".repeat(225_000)
            ),
        )
        .with("doc.adoc", &source);

    let started = std::time::Instant::now();
    let rendered = project.render(&[]);

    rendered.succeeded();
    assert!(started.elapsed().as_secs() < 30, "{:?}", started.elapsed());
    assert!(
        rendered.report.contains(
            "theme key \"toc_dot_leader_content\", which is 450000 characters long, \
             more than the 100 it may be"
        ),
        "{}",
        rendered.report
    );
}

#[cfg(unix)]
impl Project {
    /// Makes a named pipe at `path` within the project, with the system's
    /// `mkfifo`, which needs no `unsafe` call from the test.
    fn with_pipe(self, path: &str) -> Self {
        let at = self.root.join(path);
        fs::create_dir_all(at.parent().unwrap()).unwrap();
        let status = Command::new("mkfifo").arg(&at).status().unwrap();
        assert!(status.success(), "mkfifo made {}", at.display());
        self
    }

    /// Renders `document`, and if it has not ended within 30 seconds, opens
    /// every pipe in `pipes` at both ends and closes it, so that a render
    /// waiting on one ends, and fails the test: a pipe must never be opened.
    fn render_beside_pipes(&self, document: &str, extra: &[&str], pipes: &[&str]) -> Rendered {
        self.within_30_seconds(pipes, || self.render_document(document, extra))
    }

    /// Renders `document` to `output`, a pipe, as `render_beside_pipes` does,
    /// leaving the pipe where it is.
    fn render_beside_pipes_to(&self, document: &str, output: &str, pipes: &[&str]) -> Rendered {
        self.within_30_seconds(pipes, || {
            let output = Command::new(env!("CARGO_BIN_EXE_adocpdf"))
                .arg(self.root.join(document))
                .arg(self.root.join(output))
                .args(["--date", DATE])
                .current_dir(&self.root)
                .output()
                .expect("the binary runs");
            Rendered {
                code: output.status.code().expect("an exit code"),
                report: String::from_utf8_lossy(&output.stderr).into_owned(),
                pdf: None,
            }
        })
    }

    fn within_30_seconds(
        &self,
        pipes: &[&str],
        render: impl FnOnce() -> Rendered + Send,
    ) -> Rendered {
        std::thread::scope(|scope| {
            let (done, finished) = std::sync::mpsc::channel();
            scope.spawn(move || done.send(render()));
            finished
                .recv_timeout(std::time::Duration::from_secs(30))
                .unwrap_or_else(|_| {
                    for pipe in pipes {
                        // Both ends at once, which never waits on Linux.
                        drop(
                            fs::OpenOptions::new()
                                .read(true)
                                .write(true)
                                .open(self.root.join(pipe)),
                        );
                    }
                    panic!("the render waited on a pipe");
                })
        })
    }
}

#[cfg(unix)]
#[test]
fn a_document_that_is_a_pipe_is_refused_without_being_opened() {
    let project = Project::new().with_pipe("doc.adoc");

    let rendered = project.render_beside_pipes("doc.adoc", &[], &["doc.adoc"]);

    rendered.failed_with(DATA_ERROR);
    assert!(
        rendered.report.contains("it is not a regular file"),
        "{}",
        rendered.report
    );
}

#[cfg(unix)]
#[test]
fn a_theme_that_is_a_pipe_is_reported_and_the_default_is_used() {
    let project = Project::new().with_pipe("themes/pipe-theme.yml").with(
        "doc.adoc",
        &document(&format!("{IN_THEMES}:pdf-theme: pipe")),
    );

    let rendered = project.render_beside_pipes("doc.adoc", &[], &["themes/pipe-theme.yml"]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(line.contains("it is not a regular file"), "{line}");
    assert!(line.contains("the default theme is used"), "{line}");
}

#[cfg(unix)]
#[test]
fn a_font_that_is_a_pipe_stops_the_render_naming_it() {
    let project = Project::new()
        .with(
            "themes/piped-theme.yml",
            "extends: default\nfont:\n  catalog:\n    T: piped.ttf\nbase:\n  font-family: T\n",
        )
        .with_pipe("fonts/piped.ttf")
        .with(
            "doc.adoc",
            &document(&format!(
                "{IN_THEMES}:pdf-theme: piped\n:pdf-fontsdir: {{docdir}}/fonts"
            )),
        );

    let rendered = project.render_beside_pipes("doc.adoc", &[], &["fonts/piped.ttf"]);

    rendered.failed_with(DATA_ERROR);
    let report = &rendered.report;
    assert!(
        report.contains("theme piped is invalid: font file "),
        "{report}"
    );
    assert!(
        report.contains(
            "/fonts/piped.ttf, which the font catalog of theme piped for T bold names, \
             cannot be read: it is not a regular file"
        ),
        "{report}"
    );
    assert!(!report.contains("input"), "{report}");
}

/// A map of 300 keys, each `value`, named by 160 keys: a few kilobytes that
/// stand for 48,000 values.
fn aliased(first: &str, value: &str) -> String {
    let keys: Vec<String> = (0..300).map(|key| format!("k{key}: {value}")).collect();
    let mut text = format!("{first}m: &m {{{}}}\n", keys.join(", "));
    for repeat in 0..160 {
        let _ = writeln!(text, "x{repeat}: *m");
    }
    text
}

/// Seven section themes, each insisting 31 times on `ark.yml`.
fn seven_insisting(ark: &str) -> Project {
    let again = vec!["'./ark.yml !important'"; 31].join(", ");
    let mut source = String::from("= S\n:pdf-themesdir: .\n\n");
    let mut project = Project::new().with("ark.yml", ark);
    for theme in 0..7 {
        let _ = write!(source, "[theme=r{theme}]\n== S{theme}\n\nx\n\n");
        project = project.with(
            &format!("r{theme}-theme.yml"),
            &format!("extends: [{again}]\n"),
        );
    }
    project.with("doc.adoc", &source)
}

#[test]
fn a_theme_whose_aliases_stand_for_gigabytes_is_reported_in_moments() {
    let big = aliased(&format!("e: &e '{}'\n", "x".repeat(100_000)), "*e");
    let project = Project::new()
        .with("big.yml", &big)
        .with("doc.adoc", "= S\n:pdf-theme: big.yml\n\nx\n");

    let started = std::time::Instant::now();
    let rendered = project.render(&[]);

    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(line.contains("big.yml line 2"), "{line}");
    assert!(line.contains("more than 4194304 bytes of text"), "{line}");
    assert!(line.contains("the default theme is used"), "{line}");
}

#[test]
fn section_themes_insisting_on_many_expressions_are_replaced_in_moments() {
    let terms = vec!["$v"; 240].join(" + ");
    let project = seven_insisting(&aliased(&format!("v: 1\ne: &e '{terms}'\n"), "*e"));

    let started = std::time::Instant::now();
    let rendered = project.render(&[]);

    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    rendered.succeeded();
    assert!(
        rendered
            .skipped()
            .iter()
            .any(|line| line.contains("ark.yml line ")
                && line.contains("the document's theme is used")),
        "{}",
        rendered.report
    );
}

#[test]
fn section_themes_insisting_on_many_values_are_replaced_naming_the_limit() {
    let project = seven_insisting(&aliased("", "1"));

    let started = std::time::Instant::now();
    let rendered = project.render(&[]);

    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    rendered.succeeded();
    assert!(
        rendered.skipped().iter().any(|line| line.contains(
            "ark.yml line 1: applying it takes the themes of this document past 200000 values \
             applied; raise it with --limit theme-values=N; the document's theme is used"
        )),
        "{}",
        rendered.report
    );
}

#[cfg(unix)]
#[test]
fn an_output_that_is_a_pipe_is_refused_without_being_opened() {
    let project = Project::new()
        .with("doc.adoc", "= T\n\nx\n")
        .with_pipe("out.pdf");

    let rendered = project.render_beside_pipes_to("doc.adoc", "out.pdf", &["out.pdf"]);

    assert_eq!(rendered.code, CANNOT_CREATE, "{}", rendered.report);
    assert!(
        rendered.report.contains("it is not a regular file"),
        "{}",
        rendered.report
    );
}

/// A theme whose catalog names `families` families, every one the same file.
fn many_families(families: usize) -> String {
    let mut text = String::from(
        "font:\n  catalog:\n    F0: &f {normal: GEM_FONTS_DIR/mplus1p-regular-fallback.ttf}\n",
    );
    for family in 1..families {
        let _ = writeln!(text, "    F{family}: *f");
    }
    text
}

#[test]
fn a_document_theme_past_the_families_a_render_may_name_is_reported() {
    let project = Project::new()
        .with("t.yml", &many_families(24_000))
        .with("doc.adoc", "= S\n:pdf-theme: t.yml\n\nx\n");

    let rendered = project.render(&[]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(
        line.contains(r#"attribute "pdf-theme" with value "t.yml""#),
        "{line}"
    );
    assert!(line.contains("past 1024"), "{line}");
    assert!(line.contains("the default theme is used"), "{line}");
    assert!(
        rendered
            .faces()
            .iter()
            .any(|face| face.starts_with("NotoSerif"))
    );
}

#[test]
fn a_section_theme_past_the_families_a_render_may_name_is_replaced_by_the_documents() {
    let project = Project::new()
        .with("r-theme.yml", &many_families(1_100))
        .with(
            "doc.adoc",
            "= S\n:pdf-themesdir: .\n\n[theme=r]\n== S\n\nx\n",
        );

    let rendered = project.render(&[]);

    rendered.succeeded();
    let line = rendered.skipped()[0];
    assert!(line.contains(r#"section theme "r""#), "{line}");
    assert!(line.contains("past 1024"), "{line}");
    assert!(line.contains("--limit font-families=N"), "{line}");
    assert!(line.contains("the document's theme is used"), "{line}");
    assert!(
        rendered
            .faces()
            .iter()
            .all(|face| !face.starts_with("MPLUS1p")),
        "{:?}",
        rendered.faces()
    );
}
