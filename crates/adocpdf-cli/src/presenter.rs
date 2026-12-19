//! Turning a finished render into the words a terminal sees.
//!
//! This module reads `RenderReportDto` — the boundary shape — and never the
//! domain result it was converted from. That is the point of it: a result
//! produced by the use case must not reach the terminal without crossing the
//! boundary built for it, so the conversion happens in `main` and only the DTO
//! arrives here.
//!
//! One consequence is visible below. The domain's `SourceLocation` has a
//! `Display` that writes `line N, column N`, and the DTO carries the two
//! numbers instead of that string. So this module spells the position itself.
//! The duplication is deliberate: a wire shape should carry numbers, and how a
//! terminal spells a position is a presentation choice.

use adocpdf_domain::limits::RAISE;
use adocpdf_shared::render::{RenderReportDto, SkippedConstructDto};

/// A message as this command line says it.
///
/// A limit is named the same way in every delivery mechanism, and how to
/// raise it is not: the adapters end a message with "raise the limit NAME",
/// and here that becomes the option that does it.
pub(crate) fn spoken(message: &str) -> String {
    let mut spoken = String::with_capacity(message.len());
    let mut rest = message;

    while let Some(at) = rest.find(RAISE) {
        let (before, after) = rest.split_at(at);
        let after = after.strip_prefix(RAISE).unwrap_or(after);
        let name_length = after
            .find(|character: char| !(character.is_ascii_lowercase() || character == '-'))
            .unwrap_or(after.len());
        let (name, after) = after.split_at(name_length);

        spoken.push_str(before);
        if name.is_empty() {
            spoken.push_str(RAISE);
        } else {
            spoken.push_str("raise it with --limit ");
            spoken.push_str(name);
            spoken.push_str("=N");
        }
        rest = after;
    }
    spoken.push_str(rest);

    spoken
}

/// Prints what was produced, and anything that was left out.
///
/// Skipped constructs go to standard error rather than standard output: they
/// are a warning about incomplete output, and they must be visible even when
/// the success line is redirected somewhere.
pub(crate) fn report_success(report: &RenderReportDto) {
    println!("{}", produced_line(report));

    for line in omission_lines(report) {
        eprintln!("{line}");
    }
}

/// What was written, and how large it turned out.
fn produced_line(report: &RenderReportDto) -> String {
    format!("wrote {} ({} bytes)", report.output, report.bytes_written)
}

/// Every warning the render earned, in the order it is printed.
///
/// The per-construct lines come first and the count last, so a reader who
/// stops at the first line still learns where the omission was, and one who
/// reads to the end learns how many there were.
fn omission_lines(report: &RenderReportDto) -> Vec<String> {
    if report.skipped.is_empty() {
        return Vec::new();
    }

    let mut lines: Vec<String> = report.skipped.iter().map(omission_line).collect();
    lines.push(format!(
        "adocpdf: {} construct(s) were not rendered",
        report.skipped.len()
    ));

    lines
}

/// One omission, named and placed. Something in a theme file is placed by the
/// file and the line, since a theme's value is all of its line.
fn omission_line(skipped: &SkippedConstructDto) -> String {
    skipped.file.as_ref().map_or_else(
        || {
            format!(
                "adocpdf: skipped {} at line {}, column {}",
                spoken(&skipped.construct),
                skipped.line,
                skipped.column
            )
        },
        |file| {
            format!(
                "adocpdf: skipped {} at {file} line {}",
                spoken(&skipped.construct),
                skipped.line
            )
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skipped(construct: &str, line: u32, column: u32) -> SkippedConstructDto {
        SkippedConstructDto {
            construct: construct.to_owned(),
            line,
            column,
            file: None,
        }
    }

    #[test]
    fn a_complete_render_is_announced_as_a_path_and_a_size() {
        let report = RenderReportDto {
            output: "/project/out.pdf".to_owned(),
            bytes_written: 16_556,
            skipped: Vec::new(),
            forced_page_breaks: 0,
        };

        assert_eq!(
            produced_line(&report),
            "wrote /project/out.pdf (16556 bytes)"
        );
    }

    #[test]
    fn a_complete_render_warns_about_nothing() {
        let report = RenderReportDto {
            output: "/project/out.pdf".to_owned(),
            bytes_written: 16_556,
            skipped: Vec::new(),
            forced_page_breaks: 0,
        };

        assert!(
            omission_lines(&report).is_empty(),
            "nothing was left out, so there is nothing to warn about"
        );
    }

    #[test]
    fn each_omission_is_named_and_placed_before_the_count() {
        let report = RenderReportDto {
            output: "/project/out.pdf".to_owned(),
            bytes_written: 16_556,
            skipped: vec![skipped("table", 5, 1), skipped("table", 11, 1)],
            forced_page_breaks: 0,
        };

        assert_eq!(
            omission_lines(&report),
            [
                "adocpdf: skipped table at line 5, column 1",
                "adocpdf: skipped table at line 11, column 1",
                "adocpdf: 2 construct(s) were not rendered",
            ]
        );
    }

    #[test]
    fn a_position_is_spelled_the_way_the_domain_spells_it() {
        // The domain's `SourceLocation` writes `line N, column N`, and this
        // module reproduces that from two numbers. If either spelling changes,
        // the two drift apart — so the wording is asserted here on its own.
        assert_eq!(
            omission_line(&skipped("admonition", 42, 7)),
            "adocpdf: skipped admonition at line 42, column 7"
        );
    }

    #[test]
    fn something_in_a_theme_file_is_placed_by_the_file_and_the_line() {
        let in_theme = SkippedConstructDto {
            file: Some("themes/my-theme.yml".to_owned()),
            ..skipped("theme key \"base_font_colr\", which is not known", 3, 1)
        };
        assert_eq!(
            omission_line(&in_theme),
            "adocpdf: skipped theme key \"base_font_colr\", which is not known \
             at themes/my-theme.yml line 3"
        );
    }

    #[test]
    fn a_limit_is_raised_with_the_option_that_sets_it() {
        assert_eq!(
            spoken(
                "more than 1048576 bytes of text added by references; \
                 raise the limit reference-growth"
            ),
            "more than 1048576 bytes of text added by references; \
             raise it with --limit reference-growth=N"
        );
    }

    #[test]
    fn every_limit_named_in_a_message_is_spoken_and_the_rest_kept() {
        assert_eq!(
            spoken("a (raise the limit font-files), b (raise the limit theme-depth)."),
            "a (raise it with --limit font-files=N), b (raise it with --limit theme-depth=N)."
        );
        assert_eq!(spoken("nothing to raise"), "nothing to raise");
        assert_eq!(spoken("raise the limit "), "raise the limit ");
    }

    #[test]
    fn a_report_of_a_limit_says_how_to_raise_it() {
        assert_eq!(
            omission_line(&skipped(
                "section theme \"big\" (past it; raise the limit theme-values)",
                3,
                1
            )),
            "adocpdf: skipped section theme \"big\" (past it; \
             raise it with --limit theme-values=N) at line 3, column 1"
        );
    }
}
