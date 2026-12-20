//! Command-line arguments.
//!
//! Parsing only: this module turns a command line into a request and nothing
//! else. What the request means is decided further in.

use std::path::PathBuf;

use adocpdf_shared::render::RenderRequestDto;
use clap::Parser;

/// Render an AsciiDoc document to PDF.
#[derive(Debug, Clone, PartialEq, Eq, Parser)]
#[command(name = "adocpdf", version, about, long_about = None)]
pub(crate) struct Cli {
    /// The AsciiDoc file to render.
    pub(crate) input: PathBuf,

    /// Where to write the PDF.
    pub(crate) output: PathBuf,

    /// The directory every path must stay inside.
    ///
    /// Defaults to the input file's directory.
    #[arg(long, value_name = "DIR")]
    pub(crate) project_root: Option<PathBuf>,

    /// The date the document should treat as today, as `YYYY-MM-DD`.
    ///
    /// Supply this for a reproducible build: with it, the same source always
    /// produces the same bytes. Without it, the host clock is used.
    #[arg(long, value_name = "YYYY-MM-DD")]
    pub(crate) date: Option<String>,

    /// The theme to use, whatever the document asks for.
    ///
    /// A name is a theme that ships, or `NAME-theme.yml` in the document's
    /// `pdf-themesdir`; a name ending in `.yml` is that file, in
    /// `pdf-themesdir` where the document sets it and relative to where the
    /// program runs where it does not. It must be inside the project root.
    #[arg(long, value_name = "NAME|FILE")]
    pub(crate) theme: Option<String>,

    /// Sets a limit on what the render may cost; repeat it for several.
    #[arg(long = "limit", value_name = "NAME=VALUE", long_help = LIMIT_HELP)]
    pub(crate) limits: Vec<String>,
}

/// The long help of `--limit`: every name, its default, and its unit.
///
/// Written out rather than generated, because clap takes help as a constant;
/// a test checks it names every limit the adapters know.
const LIMIT_HELP: &str = "\
Sets a limit on what the render may cost; repeat it for several.

A count is digits. A size is digits, optionally followed by KiB or MiB.
A name given twice, or one not below, is refused.

  reference-growth      1MiB    text references may add to a document
  reference-estimate    16MiB   text references could stand for
  conditional-rounds    16      times a document's conditionals are settled
  theme-applications    256     theme files applied in a render
  theme-text            8MiB    text of the theme files applied
  theme-file-text       4MiB    text one theme file stands for
  theme-values          200000  values a render's themes work out
  theme-terms           200000  terms of their expressions
  theme-stored          16MiB   text their values hold
  theme-file-size       1MiB    size of one theme file
  theme-files           32      files one theme extends
  theme-depth           64      nesting of a theme file
  theme-events          100000  pieces of one theme file
  theme-expression      1000    characters of one expression
  font-families         1024    font families the themes name
  font-files            256     font files read
  font-faces            256     faces a theme can set text in
  font-fallbacks        16      fallback families of a theme
  font-file-size        32MiB   size of one font file
  font-total-size       128MiB  size of every font file together
  toc-leader            100     characters of a contents entry's leader";

impl Cli {
    /// Turns the parsed arguments into a render request.
    ///
    /// # Errors
    ///
    /// Returns the message for a `--limit` that is not `NAME=VALUE`.
    pub(crate) fn to_request(&self) -> Result<RenderRequestDto, String> {
        let limits = self
            .limits
            .iter()
            .map(|given| {
                given
                    .split_once('=')
                    .map(|(name, value)| (name.to_owned(), value.to_owned()))
                    .ok_or_else(|| format!("--limit must look like NAME=VALUE, got {given:?}"))
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(RenderRequestDto {
            input: self.input.display().to_string(),
            output: self.output.display().to_string(),
            project_root: self
                .project_root
                .as_ref()
                .map(|root| root.display().to_string()),
            theme: self.theme.clone(),
            limits,
        })
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser as _;

    use super::*;

    fn parse(arguments: &[&str]) -> Cli {
        Cli::try_parse_from(arguments).expect("the arguments are valid")
    }

    #[test]
    fn the_two_paths_are_taken_in_order() {
        let cli = parse(&["adocpdf", "book.adoc", "book.pdf"]);

        assert_eq!(cli.input, PathBuf::from("book.adoc"));
        assert_eq!(cli.output, PathBuf::from("book.pdf"));
    }

    #[test]
    fn the_project_root_is_optional() {
        assert!(
            parse(&["adocpdf", "book.adoc", "book.pdf"])
                .project_root
                .is_none()
        );
    }

    #[test]
    fn the_project_root_can_be_given() {
        let cli = parse(&[
            "adocpdf",
            "book.adoc",
            "book.pdf",
            "--project-root",
            "/project",
        ]);

        assert_eq!(cli.project_root, Some(PathBuf::from("/project")));
    }

    #[test]
    fn the_date_can_be_given() {
        let cli = parse(&["adocpdf", "book.adoc", "book.pdf", "--date", "2026-08-16"]);

        assert_eq!(cli.date.as_deref(), Some("2026-08-16"));
    }

    #[test]
    fn a_missing_output_is_a_usage_error() {
        let error =
            Cli::try_parse_from(["adocpdf", "book.adoc"]).expect_err("both paths are required");

        assert_eq!(
            error.kind(),
            clap::error::ErrorKind::MissingRequiredArgument
        );
    }

    #[test]
    fn no_arguments_at_all_is_a_usage_error() {
        assert!(Cli::try_parse_from(["adocpdf"]).is_err());
    }

    #[test]
    fn an_unknown_flag_is_a_usage_error() {
        let error = Cli::try_parse_from(["adocpdf", "a.adoc", "b.pdf", "--nonsense"])
            .expect_err("unknown flags must not be ignored");

        assert_eq!(error.kind(), clap::error::ErrorKind::UnknownArgument);
    }

    #[test]
    fn the_request_carries_the_paths_across() {
        let request = parse(&[
            "adocpdf",
            "book.adoc",
            "book.pdf",
            "--project-root",
            "/project",
        ])
        .to_request()
        .unwrap();

        assert_eq!(request.input, "book.adoc");
        assert_eq!(request.output, "book.pdf");
        assert_eq!(request.project_root.as_deref(), Some("/project"));
    }

    #[test]
    fn the_theme_is_carried_across_as_written() {
        let request = parse(&["adocpdf", "book.adoc", "book.pdf", "--theme", "brand.yml"])
            .to_request()
            .unwrap();

        assert_eq!(request.theme.as_deref(), Some("brand.yml"));
        assert!(
            parse(&["adocpdf", "book.adoc", "book.pdf"])
                .to_request()
                .unwrap()
                .theme
                .is_none()
        );
    }

    #[test]
    fn an_absent_root_stays_absent_in_the_request() {
        let request = parse(&["adocpdf", "book.adoc", "book.pdf"])
            .to_request()
            .unwrap();

        assert!(
            request.project_root.is_none(),
            "deriving the default is not the CLI's decision to make"
        );
    }

    #[test]
    fn limits_are_carried_across_in_the_order_given() {
        let request = parse(&[
            "adocpdf",
            "book.adoc",
            "book.pdf",
            "--limit",
            "font-files=10",
            "--limit",
            "reference-growth=2MiB",
        ])
        .to_request()
        .unwrap();

        assert_eq!(
            request.limits,
            [
                ("font-files".to_owned(), "10".to_owned()),
                ("reference-growth".to_owned(), "2MiB".to_owned()),
            ]
        );
    }

    #[test]
    fn a_limit_without_a_value_is_refused() {
        let error = parse(&["adocpdf", "book.adoc", "book.pdf", "--limit", "font-files"])
            .to_request()
            .expect_err("a limit needs a value");

        assert!(error.contains("NAME=VALUE"), "{error}");
    }

    #[test]
    fn the_help_names_every_limit() {
        for name in adocpdf_adapters::limits::names() {
            assert!(
                LIMIT_HELP.contains(&format!("  {name} ")),
                "{name} is missing from --help"
            );
        }
    }

    #[test]
    fn the_help_gives_each_limit_its_default() {
        use adocpdf_adapters::limits::read;

        for line in LIMIT_HELP.lines().filter(|line| line.starts_with("  ")) {
            let mut words = line.split_whitespace();
            let (Some(name), Some(default)) = (words.next(), words.next()) else {
                panic!("{line}");
            };
            assert_eq!(
                read(&[(name.to_owned(), default.to_owned())]),
                read(&[]),
                "{name}'s default in --help is not its default"
            );
        }
    }
}
