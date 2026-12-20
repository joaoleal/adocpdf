//! The use case: turn an AsciiDoc file into a PDF file.

use std::path::PathBuf;

use adocpdf_core::document::Block;

use crate::document_plan::plan_document;
use crate::error::DomainError;
use crate::error::SourceLocation;
use crate::limits::Limits;
use crate::ports::{
    Clock, DocumentParser, DocumentRenderer, SkippedConstruct, SourceStore, ThemeRepository,
};
use crate::sandbox::{PathResolver, ProjectRoot, SandboxedPath};
use crate::supplied_fonts::SuppliedFonts;
use crate::theme_files::ConfinedThemeFiles;

/// What the caller asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderRequest {
    /// The AsciiDoc file to read.
    pub input: PathBuf,
    /// Where to write the PDF.
    pub output: PathBuf,
    /// The directory both must sit inside.
    pub project_root: PathBuf,
    /// The theme to use, whatever the document asks for: a name, or a file
    /// in the document's themes directory where it has one, and otherwise
    /// relative to where the program runs.
    pub theme: Option<String>,
    /// The stand-in faces the host hands in. A build that carries them
    /// ignores these.
    pub supplied_fonts: SuppliedFonts,
    /// What the render may cost. No document and no theme can change them.
    pub limits: Limits,
}

/// What happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderReport {
    /// Where the PDF was written.
    pub output: PathBuf,
    /// How many bytes it contains.
    pub bytes_written: usize,
    /// Constructs left out of the render, in source order.
    ///
    /// Empty when the document used only supported constructs.
    pub skipped: Vec<SkippedConstruct>,
    /// How many page breaks the document's theme changes forced.
    pub forced_page_breaks: usize,
}

impl RenderReport {
    /// Whether anything in the source was left out.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.skipped.is_empty()
    }
}

/// Renders a document, given the ports to do it with.
///
/// The order of operations is the point: every path is confined before it is
/// touched, the source is parsed before any theme work, and the output is
/// written last. Writing last is what makes "a failed render leaves no output
/// file" true by construction rather than by cleanup.
pub struct RenderDocument<'a> {
    resolver: &'a dyn PathResolver,
    sources: &'a dyn SourceStore,
    parser: &'a dyn DocumentParser,
    themes: &'a dyn ThemeRepository,
    renderer: &'a dyn DocumentRenderer,
    clock: &'a dyn Clock,
}

impl std::fmt::Debug for RenderDocument<'_> {
    /// Names the type without attempting to describe its ports.
    ///
    /// Every field is a trait object, so there is nothing meaningful to print:
    /// a port's identity is which adapter was injected, which the composition
    /// root knows and this type does not.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RenderDocument").finish_non_exhaustive()
    }
}

impl<'a> RenderDocument<'a> {
    /// Assembles the use case from its ports.
    #[must_use]
    pub fn new(
        resolver: &'a dyn PathResolver,
        sources: &'a dyn SourceStore,
        parser: &'a dyn DocumentParser,
        themes: &'a dyn ThemeRepository,
        renderer: &'a dyn DocumentRenderer,
        clock: &'a dyn Clock,
    ) -> Self {
        Self {
            resolver,
            sources,
            parser,
            themes,
            renderer,
            clock,
        }
    }

    /// Renders the requested document.
    ///
    /// # Errors
    ///
    /// Returns whichever [`DomainError`] the failing step produced:
    /// [`DomainError::RootNotADirectory`] for an unusable project root,
    /// [`DomainError::PathOutsideRoot`] for a path escaping it,
    /// [`DomainError::InputNotFound`] or [`DomainError::InputUnreadable`] for
    /// the source, [`DomainError::ParseFailed`] for invalid AsciiDoc,
    /// [`DomainError::InvalidTheme`] or [`DomainError::UnknownTheme`] for
    /// theming, [`DomainError::LayoutFailed`] for typesetting, and
    /// [`DomainError::OutputUnwritable`] for the write.
    pub fn execute(&self, request: &RenderRequest) -> Result<RenderReport, DomainError> {
        let root = ProjectRoot::new(&request.project_root, self.resolver)?;
        let input = SandboxedPath::readable(&request.input, &root, self.resolver)?;
        let output = SandboxedPath::writable(&request.output, &root, self.resolver)?;

        let today = self.clock.today();
        let source = self.sources.read(&input)?;
        let outcome = self.parser.parse(
            &source,
            input.as_requested(),
            today,
            &request.limits.document,
        )?;

        let mut asked = outcome.theme;
        asked.command_line.clone_from(&request.theme);
        asked.supplied.clone_from(&request.supplied_fonts);
        asked.document_dir = request
            .input
            .parent()
            .map(PathBuf::from)
            .unwrap_or_default();
        let mut declared = Vec::new();
        section_themes(outcome.document.body(), &mut declared);
        asked.sections = declared.iter().map(|(name, _)| name.clone()).collect();
        let files = ConfinedThemeFiles::new(&root, self.resolver, self.sources);
        let loaded = self
            .themes
            .load(&asked, &files, &request.limits.theme)
            .map_err(|error| declared_by(error, &declared))?;
        let plan = plan_document(&outcome.document, &loaded.themes)?;

        let rendered =
            self.renderer
                .render(&plan, input.as_requested(), today, &request.limits.render)?;
        let mut skipped = outcome.skipped;
        skipped.extend(loaded.skipped);
        skipped.extend(
            rendered
                .missing
                .iter()
                .map(|&letter| missing(letter, &source)),
        );
        // The document's own first, in its order; then each theme file's.
        skipped.sort_by(|one, other| {
            (&one.file, one.location.line, one.location.column).cmp(&(
                &other.file,
                other.location.line,
                other.location.column,
            ))
        });

        let bytes = rendered.pdf;
        self.sources.write(&output, &bytes)?;

        Ok(RenderReport {
            output: output.as_path().to_path_buf(),
            bytes_written: bytes.len(),
            skipped,
            forced_page_breaks: plan.forced_page_breaks(),
        })
    }
}

/// Adds to `declared` each theme a part or a section in `blocks` names, once,
/// with the heading of the first that names it.
fn section_themes(blocks: &[Block], declared: &mut Vec<(String, String)>) {
    for block in blocks {
        let (theme, heading, body) = match block {
            Block::Part(part) => (part.theme(), part.heading(), part.body()),
            Block::Section(section) => (section.theme(), section.heading(), section.body()),
            _ => continue,
        };
        if let Some(theme) = theme
            && !declared.iter().any(|(name, _)| name == theme.as_str())
        {
            declared.push((theme.as_str().to_owned(), heading.to_string()));
        }
        section_themes(body, declared);
    }
}

/// `error`, naming the first section that declares the theme at fault where
/// one does: an author looks for a section's theme from the section.
fn declared_by(error: DomainError, declared: &[(String, String)]) -> DomainError {
    match error {
        DomainError::InvalidTheme { id, reason } => {
            let reason = declared.iter().find(|(name, _)| *name == id).map_or_else(
                || reason.clone(),
                |(_, heading)| format!("{reason}; section {heading:?} declares it"),
            );
            DomainError::InvalidTheme { id, reason }
        }
        other => other,
    }
}

/// The report of a character no typeface has, where the source first has it.
fn missing(letter: char, source: &str) -> SkippedConstruct {
    let location = source
        .lines()
        .enumerate()
        .find_map(|(index, line)| {
            let column = line.chars().position(|other| other == letter)?;
            Some(SourceLocation::new(
                u32::try_from(index + 1).unwrap_or(u32::MAX),
                u32::try_from(column + 1).unwrap_or(u32::MAX),
            ))
        })
        .unwrap_or(SourceLocation::START);
    SkippedConstruct::in_document(
        format!(
            "character {letter:?} (U+{:04X}), which no typeface has",
            u32::from(letter)
        ),
        location,
    )
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};

    use adocpdf_core::document::{Block, Document, HeadingLevel, InlineText, Paragraph, Section};
    use adocpdf_core::theme::{ThemeId, ThemeSet, plain_theme};

    use super::*;
    use crate::document_plan::LayoutPlan;
    use crate::limits::{DocumentLimits, RenderLimits, ThemeLimits};
    use crate::ports::{
        Asked, Date, LoadedThemes, ParseOutcome, Rendered, ThemeFiles, ThemeRequest,
    };
    use crate::sandbox::ResolutionError;

    /// Resolves anything under `/project`, and nothing else.
    struct FakeResolver;

    impl PathResolver for FakeResolver {
        fn resolve(&self, path: &Path) -> Result<PathBuf, ResolutionError> {
            Ok(PathBuf::from("/").join(path.strip_prefix("/").unwrap_or(path)))
        }

        fn is_directory(&self, path: &Path) -> bool {
            path == Path::new("/project")
        }

        fn is_special(&self, path: &Path) -> bool {
            path.ends_with("pipe.adoc")
        }
    }

    /// Records every write so a test can assert one did not happen.
    struct FakeStore {
        source: Result<String, DomainError>,
        writes: RefCell<Vec<(PathBuf, usize)>>,
        write_result: Result<(), DomainError>,
        themes: RefCell<Vec<(PathBuf, Vec<u8>)>>,
    }

    impl FakeStore {
        fn holding(source: &str) -> Self {
            Self {
                source: Ok(source.to_owned()),
                writes: RefCell::new(Vec::new()),
                themes: RefCell::new(Vec::new()),
                write_result: Ok(()),
            }
        }

        fn failing_to_read(error: DomainError) -> Self {
            Self {
                source: Err(error),
                writes: RefCell::new(Vec::new()),
                themes: RefCell::new(Vec::new()),
                write_result: Ok(()),
            }
        }

        fn failing_to_write(error: DomainError) -> Self {
            Self {
                source: Ok("= Title\n".to_owned()),
                writes: RefCell::new(Vec::new()),
                themes: RefCell::new(Vec::new()),
                write_result: Err(error),
            }
        }

        fn wrote_nothing(&self) -> bool {
            self.writes.borrow().is_empty()
        }
    }

    impl SourceStore for FakeStore {
        fn read(&self, _path: &SandboxedPath) -> Result<String, DomainError> {
            self.source.clone()
        }

        fn read_bytes(&self, path: &SandboxedPath, _limit: u64) -> Result<Vec<u8>, DomainError> {
            self.themes
                .borrow()
                .iter()
                .find(|(at, _)| at == path.as_path())
                .map(|(_, bytes)| bytes.clone())
                .ok_or_else(|| DomainError::InputNotFound {
                    path: path.as_requested().to_owned(),
                })
        }

        fn write(&self, path: &SandboxedPath, bytes: &[u8]) -> Result<(), DomainError> {
            self.writes
                .borrow_mut()
                .push((path.as_path().to_path_buf(), bytes.len()));
            self.write_result.clone()
        }
    }

    struct FakeParser {
        outcome: Result<ParseOutcome, DomainError>,
        seen_date: RefCell<Option<Date>>,
        seen_limits: RefCell<Option<DocumentLimits>>,
    }

    impl FakeParser {
        fn producing(document: Document, skipped: Vec<SkippedConstruct>) -> Self {
            Self {
                outcome: Ok(ParseOutcome {
                    document,
                    theme: ThemeRequest::default(),
                    skipped,
                }),
                seen_date: RefCell::new(None),
                seen_limits: RefCell::new(None),
            }
        }

        fn failing(error: DomainError) -> Self {
            Self {
                outcome: Err(error),
                seen_date: RefCell::new(None),
                seen_limits: RefCell::new(None),
            }
        }
    }

    impl DocumentParser for FakeParser {
        fn parse(
            &self,
            _source: &str,
            _origin: &str,
            today: Date,
            limits: &DocumentLimits,
        ) -> Result<ParseOutcome, DomainError> {
            *self.seen_date.borrow_mut() = Some(today);
            *self.seen_limits.borrow_mut() = Some(*limits);
            self.outcome.clone()
        }
    }

    /// Reports whatever page size it is asked for, and the first line of the
    /// file its theme names.
    struct FakeThemes(
        Result<ThemeSet, DomainError>,
        RefCell<Option<ThemeRequest>>,
        RefCell<Option<ThemeLimits>>,
    );

    impl ThemeRepository for FakeThemes {
        fn load(
            &self,
            request: &ThemeRequest,
            files: &dyn ThemeFiles,
            limits: &ThemeLimits,
        ) -> Result<LoadedThemes, DomainError> {
            *self.1.borrow_mut() = Some(request.clone());
            *self.2.borrow_mut() = Some(*limits);
            let mut skipped: Vec<SkippedConstruct> = request
                .page_size
                .iter()
                .map(|asked| SkippedConstruct::in_document(asked.value.clone(), asked.location))
                .collect();
            if let Some(name) = &request.command_line {
                let bytes = files.read(Path::new(name), 100)?;
                skipped.push(SkippedConstruct {
                    construct: String::from_utf8(bytes).unwrap(),
                    location: SourceLocation::new(3, 1),
                    file: Some(name.clone()),
                });
            }
            Ok(LoadedThemes {
                themes: self.0.clone()?,
                skipped,
            })
        }
    }

    struct FakeRenderer {
        result: Result<Rendered, DomainError>,
        seen_date: RefCell<Option<Date>>,
        seen_limits: RefCell<Option<RenderLimits>>,
    }

    impl FakeRenderer {
        fn producing(bytes: &[u8]) -> Self {
            Self {
                result: Ok(Rendered {
                    pdf: bytes.to_vec(),
                    missing: Vec::new(),
                }),
                seen_date: RefCell::new(None),
                seen_limits: RefCell::new(None),
            }
        }

        fn failing(error: DomainError) -> Self {
            Self {
                result: Err(error),
                seen_date: RefCell::new(None),
                seen_limits: RefCell::new(None),
            }
        }
    }

    impl DocumentRenderer for FakeRenderer {
        fn render(
            &self,
            _plan: &LayoutPlan,
            _origin: &str,
            today: Date,
            limits: &RenderLimits,
        ) -> Result<Rendered, DomainError> {
            *self.seen_date.borrow_mut() = Some(today);
            *self.seen_limits.borrow_mut() = Some(*limits);
            self.result.clone()
        }
    }

    struct FixedClock(Date);

    impl Clock for FixedClock {
        fn today(&self) -> Date {
            self.0
        }
    }

    fn a_date() -> Date {
        Date::new(2026, 8, 16).unwrap()
    }

    fn a_document() -> Document {
        Document::new()
            .with_title(InlineText::new("Report"))
            .with_block(Block::Paragraph(Paragraph::new(InlineText::new("Body."))))
    }

    fn a_request() -> RenderRequest {
        RenderRequest {
            input: PathBuf::from("/project/book.adoc"),
            output: PathBuf::from("/project/book.pdf"),
            project_root: PathBuf::from("/project"),
            theme: None,
            supplied_fonts: SuppliedFonts::new(),
            limits: Limits::default(),
        }
    }

    struct Fixture {
        store: FakeStore,
        parser: FakeParser,
        themes: FakeThemes,
        renderer: FakeRenderer,
        clock: FixedClock,
    }

    impl Fixture {
        fn new() -> Self {
            Self {
                store: FakeStore::holding("= Report\n"),
                parser: FakeParser::producing(a_document(), Vec::new()),
                themes: FakeThemes(
                    Ok(ThemeSet::default()),
                    RefCell::default(),
                    RefCell::default(),
                ),
                renderer: FakeRenderer::producing(b"%PDF-1.7 fake"),
                clock: FixedClock(a_date()),
            }
        }

        fn run(&self) -> Result<RenderReport, DomainError> {
            RenderDocument::new(
                &FakeResolver,
                &self.store,
                &self.parser,
                &self.themes,
                &self.renderer,
                &self.clock,
            )
            .execute(&a_request())
        }

        fn run_with(&self, request: &RenderRequest) -> Result<RenderReport, DomainError> {
            RenderDocument::new(
                &FakeResolver,
                &self.store,
                &self.parser,
                &self.themes,
                &self.renderer,
                &self.clock,
            )
            .execute(request)
        }
    }

    #[test]
    fn the_theme_is_told_what_the_command_line_names_and_where_the_document_is() {
        let fixture = Fixture::new();
        fixture
            .store
            .themes
            .borrow_mut()
            .push((PathBuf::from("/project/my-theme.yml"), b"a key".to_vec()));
        let request = RenderRequest {
            theme: Some("/project/my-theme.yml".to_owned()),
            ..a_request()
        };

        let report = fixture.run_with(&request).unwrap();

        let asked = fixture.themes.1.borrow().clone().unwrap();
        assert_eq!(asked.command_line.as_deref(), Some("/project/my-theme.yml"));
        assert_eq!(asked.document_dir, PathBuf::from("/project"));
        assert_eq!(report.skipped.len(), 1);
        assert_eq!(report.skipped[0].construct, "a key");
        assert_eq!(
            report.skipped[0].file.as_deref(),
            Some("/project/my-theme.yml")
        );
    }

    #[test]
    fn each_port_is_handed_the_limits_the_request_carried() {
        let fixture = Fixture::new();
        let mut limits = Limits::default();
        limits.document.reference_growth = 7;
        limits.theme.values = 11;
        limits.render.faces = 13;
        let request = RenderRequest {
            limits,
            ..a_request()
        };

        fixture.run_with(&request).unwrap();

        assert_eq!(*fixture.parser.seen_limits.borrow(), Some(limits.document));
        assert_eq!(*fixture.themes.2.borrow(), Some(limits.theme));
        assert_eq!(*fixture.renderer.seen_limits.borrow(), Some(limits.render));
    }

    #[test]
    fn the_theme_is_handed_the_fonts_the_host_handed_in() {
        let fixture = Fixture::new();
        let supplied = SuppliedFonts::new()
            .with("adocpdf-sans-regular.ttf", vec![0, 1, 0, 0])
            .unwrap();
        let request = RenderRequest {
            supplied_fonts: supplied.clone(),
            ..a_request()
        };

        fixture.run_with(&request).unwrap();

        let asked = fixture.themes.1.borrow().clone().unwrap();
        assert_eq!(asked.supplied, supplied);
    }

    #[test]
    fn a_theme_file_outside_the_root_stops_the_render() {
        let fixture = Fixture::new();
        let request = RenderRequest {
            theme: Some("/elsewhere/my-theme.yml".to_owned()),
            ..a_request()
        };

        let error = fixture.run_with(&request).unwrap_err();

        assert!(
            matches!(error, DomainError::PathOutsideRoot { .. }),
            "{error}"
        );
        assert!(fixture.store.wrote_nothing());
    }

    #[test]
    fn a_character_no_typeface_has_is_reported_where_the_source_first_has_it() {
        let mut fixture = Fixture::new();
        fixture.store = FakeStore::holding("= Report\n\nOne 日 and 本.\nTwo 日.\n");
        fixture.renderer = FakeRenderer {
            result: Ok(Rendered {
                pdf: b"%PDF".to_vec(),
                missing: vec!['日', '本', '☃'],
            }),
            seen_date: RefCell::new(None),
            seen_limits: RefCell::new(None),
        };

        let report = fixture.run().unwrap();

        let found: Vec<_> = report
            .skipped
            .iter()
            .map(|skip| (skip.construct.as_str(), skip.location))
            .collect();
        assert_eq!(
            found,
            [
                (
                    "character '☃' (U+2603), which no typeface has",
                    SourceLocation::START
                ),
                (
                    "character '日' (U+65E5), which no typeface has",
                    SourceLocation::new(3, 5)
                ),
                (
                    "character '本' (U+672C), which no typeface has",
                    SourceLocation::new(3, 11)
                ),
            ]
        );
    }

    #[test]
    fn a_document_renders_end_to_end() {
        let fixture = Fixture::new();

        let report = fixture.run().unwrap();

        assert_eq!(report.output, PathBuf::from("/project/book.pdf"));
        assert_eq!(report.bytes_written, b"%PDF-1.7 fake".len());
        assert!(report.is_complete());
    }

    #[test]
    fn the_rendered_bytes_are_the_ones_written() {
        let fixture = Fixture::new();

        fixture.run().unwrap();

        let writes = fixture.store.writes.borrow();
        assert_eq!(
            writes.as_slice(),
            &[(PathBuf::from("/project/book.pdf"), b"%PDF-1.7 fake".len())]
        );
    }

    #[test]
    fn the_injected_date_reaches_both_the_parser_and_the_renderer() {
        let fixture = Fixture::new();

        fixture.run().unwrap();

        assert_eq!(*fixture.parser.seen_date.borrow(), Some(a_date()));
        assert_eq!(*fixture.renderer.seen_date.borrow(), Some(a_date()));
    }

    #[test]
    fn skipped_constructs_are_reported_rather_than_swallowed() {
        let skipped = vec![SkippedConstruct {
            construct: "table".to_owned(),
            location: SourceLocation::new(9, 1),
            file: None,
        }];
        let fixture = Fixture {
            parser: FakeParser::producing(a_document(), skipped.clone()),
            ..Fixture::new()
        };

        let report = fixture.run().unwrap();

        assert_eq!(report.skipped, skipped);
        assert!(!report.is_complete());
    }

    #[test]
    fn what_a_header_asks_of_the_theme_in_vain_is_reported_where_it_stands() {
        let skip = |construct: &str, line| SkippedConstruct {
            construct: construct.to_owned(),
            location: SourceLocation::new(line, 1),
            file: None,
        };
        let mut parser =
            FakeParser::producing(a_document(), vec![skip("a cover", 2), skip("a table", 9)]);
        if let Ok(outcome) = &mut parser.outcome {
            outcome.theme.page_size = Some(Asked {
                value: "Folio9".to_owned(),
                location: SourceLocation::new(3, 1),
            });
        }
        let fixture = Fixture {
            parser,
            ..Fixture::new()
        };

        let report = fixture.run().unwrap();

        assert_eq!(
            report.skipped,
            [skip("a cover", 2), skip("Folio9", 3), skip("a table", 9)]
        );
    }

    #[test]
    fn forced_page_breaks_are_counted() {
        let wide = {
            use adocpdf_core::geometry::{Margins, PageGeometry};
            use adocpdf_core::length::Length;
            use adocpdf_core::theme::Theme;
            Theme::new(
                PageGeometry::new(
                    Length::from_millimeters(420.0).unwrap(),
                    Length::from_millimeters(297.0).unwrap(),
                    Margins::uniform(Length::from_millimeters(20.0).unwrap()),
                )
                .unwrap(),
                plain_theme().typography().clone(),
            )
        };
        let document = Document::new().with_block(Block::Section(
            Section::new(InlineText::new("Wide"), HeadingLevel::new(1).unwrap())
                .with_theme(ThemeId::new("wide").unwrap())
                .with_block(Block::Paragraph(Paragraph::new(InlineText::new("Body.")))),
        ));
        let fixture = Fixture {
            parser: FakeParser::producing(document, Vec::new()),
            themes: FakeThemes(
                Ok(ThemeSet::default().with(ThemeId::new("wide").unwrap(), wide)),
                RefCell::default(),
                RefCell::default(),
            ),
            ..Fixture::new()
        };

        let report = fixture.run().unwrap();

        assert_eq!(report.forced_page_breaks, 1);
    }

    #[test]
    fn a_missing_source_leaves_no_output_file() {
        let fixture = Fixture {
            store: FakeStore::failing_to_read(DomainError::InputNotFound {
                path: "/project/book.adoc".to_owned(),
            }),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert!(matches!(error, DomainError::InputNotFound { .. }));
        assert!(fixture.store.wrote_nothing());
    }

    #[test]
    fn a_parse_failure_leaves_no_output_file() {
        let fixture = Fixture {
            parser: FakeParser::failing(DomainError::ParseFailed {
                path: "/project/book.adoc".to_owned(),
                location: SourceLocation::new(3, 1),
                reason: "unterminated block".to_owned(),
            }),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert!(matches!(error, DomainError::ParseFailed { .. }));
        assert!(fixture.store.wrote_nothing());
    }

    #[test]
    fn an_invalid_theme_leaves_no_output_file() {
        let fixture = Fixture {
            themes: FakeThemes(
                Err(DomainError::InvalidTheme {
                    id: "narrow".to_owned(),
                    reason: "margins leave no printable width".to_owned(),
                }),
                RefCell::default(),
                RefCell::default(),
            ),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert!(matches!(error, DomainError::InvalidTheme { .. }));
        assert!(fixture.store.wrote_nothing());
    }

    #[test]
    fn an_unknown_theme_leaves_no_output_file() {
        let document = Document::new().with_block(Block::Section(
            Section::new(InlineText::new("Appendix"), HeadingLevel::new(1).unwrap())
                .with_theme(ThemeId::new("absent").unwrap()),
        ));
        let fixture = Fixture {
            parser: FakeParser::producing(document, Vec::new()),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert!(matches!(error, DomainError::UnknownTheme { .. }));
        assert!(fixture.store.wrote_nothing());
    }

    #[test]
    fn a_theme_file_a_section_declares_is_refused_naming_the_section() {
        let section = |title: &str| {
            Section::new(InlineText::new(title), HeadingLevel::new(1).unwrap())
                .with_theme(ThemeId::new("broken").unwrap())
        };
        let document = Document::new()
            .with_block(Block::Section(section("First")))
            .with_block(Block::Section(section("Second")));
        let fixture = Fixture {
            parser: FakeParser::producing(document, Vec::new()),
            themes: FakeThemes(
                Err(DomainError::InvalidTheme {
                    id: "broken".to_owned(),
                    reason: "broken-theme.yml line 2: not YAML".to_owned(),
                }),
                RefCell::default(),
                RefCell::default(),
            ),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert_eq!(
            error,
            DomainError::InvalidTheme {
                id: "broken".to_owned(),
                reason: "broken-theme.yml line 2: not YAML; section \"First\" declares it"
                    .to_owned(),
            }
        );
        assert_eq!(
            fixture.themes.1.borrow().as_ref().unwrap().sections,
            ["broken"]
        );
    }

    #[test]
    fn a_document_theme_that_is_refused_names_no_section() {
        let fixture = Fixture {
            themes: FakeThemes(
                Err(DomainError::InvalidTheme {
                    id: "mine".to_owned(),
                    reason: "unusable".to_owned(),
                }),
                RefCell::default(),
                RefCell::default(),
            ),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert_eq!(
            error,
            DomainError::InvalidTheme {
                id: "mine".to_owned(),
                reason: "unusable".to_owned(),
            }
        );
    }

    #[test]
    fn a_layout_failure_leaves_no_output_file() {
        let fixture = Fixture {
            renderer: FakeRenderer::failing(DomainError::LayoutFailed {
                path: "/project/book.adoc".to_owned(),
                reason: "cannot fit".to_owned(),
            }),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert!(matches!(error, DomainError::LayoutFailed { .. }));
        assert!(fixture.store.wrote_nothing());
    }

    #[test]
    fn an_unwritable_output_is_reported_as_such() {
        let fixture = Fixture {
            store: FakeStore::failing_to_write(DomainError::OutputUnwritable {
                path: "/project/book.pdf".to_owned(),
                reason: "permission denied".to_owned(),
            }),
            ..Fixture::new()
        };

        let error = fixture.run().unwrap_err();

        assert!(matches!(error, DomainError::OutputUnwritable { .. }));
    }

    #[test]
    fn an_input_outside_the_project_root_is_refused_before_anything_is_read() {
        let store = FakeStore::holding("= Report\n");
        let parser = FakeParser::producing(a_document(), Vec::new());
        let themes = FakeThemes(
            Ok(ThemeSet::default()),
            RefCell::default(),
            RefCell::default(),
        );
        let renderer = FakeRenderer::producing(b"%PDF");
        let clock = FixedClock(a_date());

        let error = RenderDocument::new(&FakeResolver, &store, &parser, &themes, &renderer, &clock)
            .execute(&RenderRequest {
                input: PathBuf::from("/elsewhere/book.adoc"),
                output: PathBuf::from("/project/book.pdf"),
                project_root: PathBuf::from("/project"),
                theme: None,
                supplied_fonts: SuppliedFonts::new(),
                limits: Limits::default(),
            })
            .unwrap_err();

        assert!(matches!(error, DomainError::PathOutsideRoot { .. }));
        assert!(store.wrote_nothing());
        assert!(
            parser.seen_date.borrow().is_none(),
            "confinement must be checked before the source is parsed"
        );
    }

    #[test]
    fn an_input_that_is_not_a_regular_file_is_refused_before_anything_is_read() {
        let store = FakeStore::holding("= Report\n");
        let parser = FakeParser::producing(a_document(), Vec::new());
        let themes = FakeThemes(
            Ok(ThemeSet::default()),
            RefCell::default(),
            RefCell::default(),
        );
        let renderer = FakeRenderer::producing(b"%PDF");
        let clock = FixedClock(a_date());

        let error = RenderDocument::new(&FakeResolver, &store, &parser, &themes, &renderer, &clock)
            .execute(&RenderRequest {
                input: PathBuf::from("/project/pipe.adoc"),
                output: PathBuf::from("/project/book.pdf"),
                project_root: PathBuf::from("/project"),
                theme: None,
                supplied_fonts: SuppliedFonts::new(),
                limits: Limits::default(),
            })
            .unwrap_err();

        assert!(
            matches!(error, DomainError::InputUnreadable { .. }),
            "{error:?}"
        );
        assert!(store.wrote_nothing());
        assert!(parser.seen_date.borrow().is_none());
    }

    #[test]
    fn an_output_that_is_not_a_regular_file_is_refused_before_anything_is_written() {
        let store = FakeStore::holding("= Report\n");
        let parser = FakeParser::producing(a_document(), Vec::new());
        let themes = FakeThemes(
            Ok(ThemeSet::default()),
            RefCell::default(),
            RefCell::default(),
        );
        let renderer = FakeRenderer::producing(b"%PDF");
        let clock = FixedClock(a_date());

        let error = RenderDocument::new(&FakeResolver, &store, &parser, &themes, &renderer, &clock)
            .execute(&RenderRequest {
                input: PathBuf::from("/project/book.adoc"),
                output: PathBuf::from("/project/pipe.adoc"),
                project_root: PathBuf::from("/project"),
                theme: None,
                supplied_fonts: SuppliedFonts::new(),
                limits: Limits::default(),
            })
            .unwrap_err();

        assert!(
            matches!(&error, DomainError::OutputUnwritable { reason, .. } if reason.contains("not a regular file")),
            "{error:?}"
        );
        assert!(store.wrote_nothing());
    }

    #[test]
    fn an_output_outside_the_project_root_is_refused() {
        let fixture = Fixture::new();

        let error = RenderDocument::new(
            &FakeResolver,
            &fixture.store,
            &fixture.parser,
            &fixture.themes,
            &fixture.renderer,
            &fixture.clock,
        )
        .execute(&RenderRequest {
            input: PathBuf::from("/project/book.adoc"),
            output: PathBuf::from("/elsewhere/book.pdf"),
            project_root: PathBuf::from("/project"),
            theme: None,
            supplied_fonts: SuppliedFonts::new(),
            limits: Limits::default(),
        })
        .unwrap_err();

        assert!(matches!(error, DomainError::PathOutsideRoot { .. }));
        assert!(fixture.store.wrote_nothing());
    }

    #[test]
    fn an_unusable_project_root_is_refused_first() {
        let fixture = Fixture::new();

        let error = RenderDocument::new(
            &FakeResolver,
            &fixture.store,
            &fixture.parser,
            &fixture.themes,
            &fixture.renderer,
            &fixture.clock,
        )
        .execute(&RenderRequest {
            input: PathBuf::from("/nowhere/book.adoc"),
            output: PathBuf::from("/nowhere/book.pdf"),
            project_root: PathBuf::from("/nowhere"),
            theme: None,
            supplied_fonts: SuppliedFonts::new(),
            limits: Limits::default(),
        })
        .unwrap_err();

        assert!(matches!(error, DomainError::RootNotADirectory { .. }));
        assert!(fixture.store.wrote_nothing());
    }
}
