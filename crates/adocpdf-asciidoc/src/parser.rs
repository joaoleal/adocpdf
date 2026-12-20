//! Turning AsciiDoc source into the document model.
//!
//! The upstream parser is wrapped rather than used directly by the application,
//! so swapping it would touch this file and nothing else.
//!
//! Two behaviours are worth knowing about:
//!
//! - The parser runs in the most restrictive safe mode, so a document cannot
//!   reach outside itself through includes or file-reading macros. That is the
//!   `project-sandbox` requirement enforced at the point where document content
//!   could otherwise widen file access.
//! - Inline content comes from the parser's inline tree, mapped node by node
//!   in [`crate::inline`]. Taking the **source span** instead — as this
//!   adapter once did — leaves inline formatting uninterpreted and puts `*` and
//!   `_` on the page as literal characters. Taking the rendered output would
//!   put HTML tags there instead. The exceptions, an author's name and address
//!   and a title set with `:doctitle:`, have no tree upstream; they are read as
//!   rendered text, with [`crate::inline::PlainTextRenderer`] installed so
//!   that text is plain.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::convert::identity;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use adocpdf_adapters::calendar::unix_timestamp;
use adocpdf_core::document::{
    Admonition, AdmonitionKind, Block, BreakKind, Container, ContainerKind, ContentsDepth, Doctype,
    Document, HeadingLevel, InlineNode, InlineText, List, ListItem, ListKind, Paragraph, Part,
    Quotation, QuotationKind, Section, TableOfContents, Verbatim, VerbatimKind,
};
use adocpdf_core::header::{Author, Revision};
use adocpdf_core::numbering::PartNumber;
use adocpdf_core::presentation::{
    Alignment, LEAD_ROLE, ListForm, ListMarker, ListPresentation, ListStart, ParagraphPresentation,
};
use adocpdf_core::settings::Setting;
use adocpdf_core::theme::ThemeId;
use adocpdf_core::title::Title;
use adocpdf_domain::error::{DomainError, SourceLocation};
use adocpdf_domain::limits::{DocumentLimits, raise, size};
use adocpdf_domain::ports::{Date, DocumentParser, ParseOutcome, SkippedConstruct};
use asciidoc_parser::attributes::{Attrlist, ElementAttribute};
use asciidoc_parser::blocks::FindBlocks;
use asciidoc_parser::blocks::{
    AdmonitionVariant, Block as SourceBlock, BreakType, CompoundDelimitedBlock,
    CompoundDelimitedContext, IsBlock, ListBlock as SourceList, ListItemMarker,
    ListType as SourceListType, QuoteBlockType as SourceQuoteType, SectionBlock,
    SectionNumber as SourceNumber, SectionType, SimpleBlockStyle, TocBlock,
};
use asciidoc_parser::document::{Attribute, InterpretedValue, TocMode};
use asciidoc_parser::inlines::InlineNode as InlineNodeTree;
use asciidoc_parser::parser::ModificationContext;
use asciidoc_parser::warnings::WarningKind;
use asciidoc_parser::{Document as SourceDocument, HasSpan, Parser, ReferenceTime, SafeMode, Span};

use crate::attributes::{Attributes, leading_number, name_of};
use crate::cost::{self, TooCostly};
use crate::inline::{
    DecodedInline, PlainTextRenderer, Replacements, SoftBreaks, VerbatimLine, map_attribution,
    map_inlines_under, map_plain_text, map_verbatim,
};
use crate::numbering::{self, Assigned, Numbered, Numbering, Rules, is_level_style, real_level};
use crate::reading::{
    Commented, Reading, Settled, is_above_block, is_attribute_line, is_directive,
};
use crate::settings;
use crate::substitutions::{Defaults, replacements};

/// The attribute an ordered list uses to declare the number it counts from.
///
/// For example:
///
/// ```asciidoc
/// [start=4]
/// . the fourth thing
/// ```
pub const START_ATTRIBUTE: &str = "start";

/// The block attribute a section uses to declare its theme.
///
/// For example:
///
/// ```asciidoc
/// [theme=wide]
/// == Appendix
/// ```
pub const THEME_ATTRIBUTE: &str = "theme";

/// The style of a block that sums up what it stands at the head of.
const ABSTRACT_STYLE: &str = "abstract";

/// What some editors put at the start of a file to say that it is Unicode.
const BYTE_ORDER_MARK: char = '\u{feff}';

/// Parses AsciiDoc with the upstream parser.
#[derive(Debug, Clone, Copy, Default)]
pub struct AsciidocParser;

impl AsciidocParser {
    /// Creates a parser.
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

impl DocumentParser for AsciidocParser {
    /// `limits` bound what references add to the text, before parsing as
    /// estimated and after it as counted, and how many times conditionals are
    /// settled: each time after the first, at least one more of them is right
    /// for good. An attribute reference stands for up to 4,096 bytes, and
    /// laying text out costs some 270 bytes of memory for each, so a short
    /// document referring many times to a long attribute could stand for
    /// gigabytes. A document's own text costs what it costs.
    fn parse(
        &self,
        source: &str,
        origin: &str,
        today: Date,
        limits: &DocumentLimits,
    ) -> Result<ParseOutcome, DomainError> {
        let source = source.strip_prefix(BYTE_ORDER_MARK).unwrap_or(source);
        let referred = refuse_costly(source, origin, today, limits.reference_estimate)?;
        let doctype = doctype_of(source, origin, today)?;
        let resolved = Resolved::of(
            source,
            origin,
            today,
            doctype.as_deref(),
            limits.conditional_rounds,
        )?;
        let reading = Reading::of(&resolved.text);
        let mut parser = new_parser(origin, today, doctype.as_deref());
        if let Some(mark) = reading.mark() {
            parser = parser.with_intrinsic_attribute(mark, "", ModificationContext::ApiOnly);
        }
        let parsed = contain(origin, || parser.parse(reading.text()))?;

        let mut mapper = Mapper::new(&parsed, &reading);
        let document = mapper.document(&parsed);
        mapper.refuse_grown(source, origin, referred, limits.reference_growth)?;

        mapper.report_warnings(&parsed);

        for skipped in &mut mapper.skipped {
            skipped.location = reading.location(skipped.location);
        }

        // What the reading finds it can find twice, or the mapper finds too.
        let mut skipped = mapper.skipped;
        let mut said: BTreeSet<_> = (skipped.iter())
            .map(|found| (found.location, found.construct.clone()))
            .collect();
        for found in reading.skipped() {
            if said.insert((found.location, found.construct.clone())) {
                skipped.push(found.clone());
            }
        }
        for found in &mut skipped {
            found.location = resolved.location(found.location);
        }
        let theme = settings::of_the_theme(&mapper.header, |name| {
            resolved.location(reading.location(entry_location(&parsed, name)))
        });
        Ok(ParseOutcome {
            document,
            theme,
            skipped,
        })
    }
}

/// The source with its conditionals and includes resolved.
struct Resolved<'src> {
    text: Cow<'src, str>,
    /// For each line of the text, the line of the source it comes from. Empty
    /// if there was nothing to resolve.
    origins: Vec<u32>,
}

impl<'src> Resolved<'src> {
    fn of(
        source: &'src str,
        origin: &str,
        today: Date,
        doctype: Option<&str>,
        most_rounds: usize,
    ) -> Result<Self, DomainError> {
        let resolves = |line: &str| is_directive(line.strip_prefix('\\').unwrap_or(line));
        if !source.lines().any(resolves) {
            return Ok(Self {
                text: Cow::Borrowed(source),
                origins: Vec::new(),
            });
        }
        let mut commented = Commented::of(source, None);
        let mut lines = Self::settle(&commented, origin, today, doctype)?;
        for _ in 1..most_rounds {
            // What is left out decides where blocks end, and that decides what
            // else is left out further down.
            let settled: Settled = lines.iter().cloned().collect();
            let next = Commented::of(source, Some(&settled));
            if next == commented {
                break;
            }
            commented = next;
            lines = Self::settle(&commented, origin, today, doctype)?;
        }

        let mut text = String::with_capacity(source.len());
        let mut origins = Vec::new();
        for (origin, line) in lines {
            if is_directive(&line) {
                // What is left was escaped, and has to be again.
                text.push('\\');
            }
            text.push_str(&line);
            text.push('\n');
            origins.push(u32::try_from(origin).unwrap_or(u32::MAX));
        }
        Ok(Self {
            text: Cow::Owned(text),
            origins,
        })
    }

    /// The lines that the parser has once it has settled the conditionals, each
    /// with the number of the line of the source that it is.
    fn settle(
        commented: &Commented,
        origin: &str,
        today: Date,
        doctype: Option<&str>,
    ) -> Result<Vec<(usize, String)>, DomainError> {
        let mut parser = new_parser(origin, today, doctype);
        let parsed = contain(origin, || parser.parse(&commented.text))?;
        let lines = (1..).zip(parsed.span().data().lines());
        Ok(lines
            .filter_map(|(number, line)| {
                let read = parsed.source_map().origin_at(number, 1).line;
                let origin = commented.origin_of(read)?;
                let line = commented.hidden(origin).unwrap_or(line);
                Some((origin, line.to_owned()))
            })
            .collect())
    }

    /// Where in the source something is that is at `location` in the text.
    fn location(&self, location: SourceLocation) -> SourceLocation {
        let index = usize::try_from(location.line).unwrap_or(0).checked_sub(1);
        let line = index.and_then(|index| self.origins.get(index));
        SourceLocation::new(*line.unwrap_or(&location.line), location.column)
    }
}

/// The doctype the header of `source` declares, where the source mentions a
/// flag joined to one and so needs it before it is parsed; `None` where it
/// mentions none.
///
/// # Errors
///
/// As [`contain`]: the parser panicking on the source.
fn doctype_of(source: &str, origin: &str, today: Date) -> Result<Option<String>, DomainError> {
    if !source.contains("-doctype-") {
        return Ok(None);
    }
    let mut parser = new_parser(origin, today, None);
    let parsed = contain(origin, || parser.parse(source))?;
    let header = Attributes::of_header(parsed.header());
    Ok(Some(
        header.value("doctype").unwrap_or("article").to_owned(),
    ))
}

/// The attributes Asciidoctor PDF defines for its backend that a document may
/// change or unset, with their values. `backend` and `outfilesuffix` it may
/// not, and are set apart.
const FOR_PDF: [(&str, &str); 4] = [
    ("backend-pdf", ""),
    ("basebackend-html", ""),
    ("filetype-pdf", ""),
    ("htmlsyntax", "html"),
];

/// Every doctype, for the flags the parser would join to `basebackend-pdf`.
const DOCTYPES: [&str; 4] = ["article", "book", "manpage", "inline"];

/// Converts for PDF, as Asciidoctor PDF does. The parser derives the flags
/// from `backend` and lets no document touch them, and derives
/// `basebackend-pdf` where the reference has `basebackend-html`; an attribute
/// set here is read before anything derived, so each flag is set as the
/// reference sets it, and may be changed as there.
fn for_pdf(parser: Parser, doctype: Option<&str>) -> Parser {
    use ModificationContext::{Anywhere, ApiOnly};
    let mut parser = parser
        .with_intrinsic_attribute("backend", "pdf", ApiOnly)
        .with_intrinsic_attribute("outfilesuffix", ".pdf", ApiOnly)
        .with_intrinsic_attribute_bool("basebackend-pdf", false, Anywhere);
    for (name, value) in FOR_PDF {
        parser = parser.with_intrinsic_attribute(name, value, Anywhere);
    }
    // The parser joins `backend` to the doctype the API gave it, not the one
    // the header declares, so each joined flag is set or unset here.
    for each in DOCTYPES {
        let name = format!("basebackend-pdf-doctype-{each}");
        parser = parser.with_intrinsic_attribute_bool(name, false, Anywhere);
        if let Some(doctype) = doctype {
            for joined in ["backend-pdf", "basebackend-html"] {
                let name = format!("{joined}-doctype-{each}");
                parser = parser.with_intrinsic_attribute_bool(name, each == doctype, Anywhere);
            }
        }
    }
    parser
}

/// The parser as this renderer sets it up, for the document at `origin`,
/// whose doctype is `doctype` where it matters before the parse.
pub(crate) fn new_parser(origin: &str, today: Date, doctype: Option<&str>) -> Parser {
    let name = Path::new(origin).file_stem().unwrap_or_default();
    let parser = Parser::default()
        // The most restrictive mode: no includes, no file-reading macros.
        // A document must not be able to widen its own access.
        .with_safe_mode(SafeMode::Secure)
        // The reference time is injected so that a document resolving a
        // date attribute renders the same whenever it is built.
        .with_reference_time(ReferenceTime::from_unix_timestamp(unix_timestamp(today)))
        // Inline content is read from the tree, not from rendered output,
        // with two exceptions: an author's name and address, and a title
        // set with `:doctitle:`, exist only rendered. This renderer makes
        // that output plain text rather than HTML, and keeps the inherited
        // defaults away from the disk.
        .with_inline_renderer(PlainTextRenderer)
        // Text is all the parser gets, so it cannot know the file's name.
        .with_intrinsic_attribute(
            "docname",
            name.to_string_lossy(),
            ModificationContext::ApiOnly,
        )
        // Asks the parser to say when a document references an attribute
        // that was never set. Without this it silently leaves the
        // reference as written, and the author is never told which name
        // went unresolved. The document may still override it.
        .with_intrinsic_attribute(
            "attribute-missing",
            "warn",
            ModificationContext::ApiOrDocumentBody,
        );
    for_pdf(parser, doctype)
}

/// Runs `operation`, turning a panic inside it into a refusal of `origin`.
///
/// No input is refused before parsing for what it holds, only for what it
/// would cost (see `cost`): the parser returns on every input, and no
/// character a document can type means structure here. This covers the
/// one way left for a component to fail: by panicking. `asciidoc-parser` 0.29
/// did, on an inline image macro with no target and on one shape of block
/// attribute list; 0.31.3 fixed both. 0.31.3 had one of its own, in a debug
/// build only: a `debug_assert!` that a document title with non-ASCII text
/// before an unset attribute reference tripped. 0.32.0 fixed that, and no case
/// is known now (`fuzz/known-crashes.toml` is empty). The containment is what
/// keeps the next unknown one from taking the host process with it.
///
/// It is a catch rather than a rule about the source because no rule about the
/// source could be trusted to predict a panic: attribute references are
/// substituted before macros, so the text that triggered the 0.29 defect never
/// had to appear in the source at all. Catching the unwind is the only rule
/// that cannot be outflanked.
///
/// Generic over the operation so that it can be tested with one that panics in
/// every build profile, which no document does.
///
/// The process-wide panic hook is deliberately left alone — a library must not
/// silence panic reporting for its host — so the hook's message still reaches
/// stderr ahead of the error returned here.
///
/// # Errors
///
/// Returns [`DomainError::ParseFailed`] when `operation` panics.
/// Refuses a document that would cost too much to parse, before it is, and
/// gives the bytes its references could add.
fn refuse_costly(
    source: &str,
    origin: &str,
    today: Date,
    most_referred: usize,
) -> Result<usize, DomainError> {
    let parser = new_parser(origin, today, None);
    let baseline = |name: &str| baseline_value(&parser, name);
    let reason = match cost::judge(source, &baseline, most_referred) {
        Ok(referred) => return Ok(referred),
        Err(TooCostly::Referred) => format!(
            "its attribute references could stand for more than {} of text; {}",
            size(u64::try_from(most_referred).unwrap_or(u64::MAX)),
            raise("reference-estimate")
        ),
    };
    Err(refused(origin, reason))
}

/// The length of the value `parser` has for `name` before a document begins,
/// if it has one set.
pub(crate) fn baseline_value(parser: &Parser, name: &str) -> Option<usize> {
    if !parser.is_attribute_set(name) {
        return None;
    }
    Some(match &*parser.attribute_value(name) {
        InterpretedValue::Value(value) => value.len(),
        _ => 0,
    })
}

/// A document refused for what it would cost.
fn refused(origin: &str, reason: String) -> DomainError {
    DomainError::ParseFailed {
        path: origin.to_owned(),
        location: SourceLocation::START,
        reason,
    }
}

fn contain<T>(origin: &str, operation: impl FnOnce() -> T) -> Result<T, DomainError> {
    // `AssertUnwindSafe` because whatever the operation borrowed is dropped on
    // the error path and never read after a panic; nothing observes whatever
    // state it was left in.
    catch_unwind(AssertUnwindSafe(operation)).map_err(|_| DomainError::ParseFailed {
        path: origin.to_owned(),
        location: SourceLocation::START,
        reason: "asciidoc-parser panicked while parsing this document. That is a defect \
                 in the parser, not an error in the document. The document is refused \
                 rather than rendered, because a panic cannot be recovered from far \
                 enough to trust what was parsed"
            .to_owned(),
    })
}

/// Maps parsed blocks into the document model, collecting what it cannot.
struct Mapper<'r> {
    reading: &'r Reading<'r>,
    /// What the parser read, line by line.
    lines: Vec<&'r str>,
    skipped: Vec<SkippedConstruct>,
    doctype: Doctype,
    /// The attributes as the header leaves them, which settle everything that
    /// is true of the document as a whole.
    header: Attributes,
    /// The attributes where the walk has got to.
    current: Attributes,
    numbering: Numbering,
    contents: Contents,
    /// The attributes as the table of contents found them, once it is placed,
    /// and how deep the headings go that were settled by it.
    settled_headings: Option<(Attributes, ContentsDepth)>,
    /// The heading the document has for its preamble, until it is set.
    preface_title: Option<String>,
    /// The level a section is expected at, where the walk has got to.
    expected: ExpectedLevel,
    /// Whether the document shows a footer, if it has said so by the last
    /// block walked.
    footer: Option<bool>,
    /// The bytes of text put in the model so far.
    text: usize,
}

/// The level Asciidoctor expects the next section to be written at.
#[derive(Debug, Clone, Copy)]
enum ExpectedLevel {
    /// It does not say.
    Any,
    /// A part or a chapter, at the top of a book.
    PartOrChapter,
    /// This one.
    Exactly(usize),
}

impl ExpectedLevel {
    /// What is expected at the top of the document.
    ///
    /// A document with no title that opens with a section has no level to
    /// start from, and takes its own.
    fn at_the_top(parsed: &SourceDocument, doctype: Doctype) -> Self {
        let opens_with_a_section = || {
            parsed
                .child_blocks()
                .find(|block| !matches!(block, SourceBlock::DocumentAttribute(_)))
                .is_some_and(|block| {
                    matches!(block, SourceBlock::Section(section)
                        if section.section_type() != SectionType::Discrete)
                })
        };
        if parsed.header().title_source().is_none() && opens_with_a_section() {
            Self::Any
        } else if doctype == Doctype::Book {
            Self::PartOrChapter
        } else {
            Self::Exactly(1)
        }
    }

    /// What is expected directly inside a section that really is at `level`.
    fn under(level: usize, style: Option<&str>) -> Self {
        match style {
            // Asciidoctor has another complaint about these: that they hold
            // sections at all.
            Some(style)
                if level == 1
                    && !is_level_style(style)
                    && !matches!(style, "appendix" | "preface" | "abstract") =>
            {
                Self::Any
            }
            _ => Self::Exactly(level + 1),
        }
    }
}

/// The document's table of contents, until it is placed.
///
/// Asciidoctor PDF sets one at most, so it is taken from here by the first
/// place that asks for it.
#[derive(Debug)]
struct Contents {
    mode: TocMode,
    pending: Option<TableOfContents>,
    /// Whether it has been placed, or a macro reported for having none to
    /// place, so that the request for it needs no answer of its own.
    settled: bool,
}

impl Contents {
    /// Takes the table of contents if `mode` says it belongs here.
    fn take(&mut self, mode: TocMode) -> Option<TableOfContents> {
        if self.mode != mode {
            return None;
        }
        let contents = self.pending.take()?;
        self.settled = true;
        Some(contents)
    }
}

impl<'r> Mapper<'r> {
    /// Reads what the document says about itself as a whole.
    fn new(parsed: &SourceDocument, reading: &'r Reading<'r>) -> Self {
        let header = Attributes::of_header(parsed.header());
        let doctype = match header.value("doctype") {
            Some("book") => Doctype::Book,
            _ => Doctype::Article,
        };
        let mode = header.toc_mode();
        let mut mapper = Self {
            reading,
            lines: reading.text().lines().collect(),
            skipped: Vec::new(),
            doctype,
            numbering: Numbering::new(Rules {
                book: doctype == Doctype::Book,
                manual_page: header.value("doctype") == Some("manpage"),
            }),
            contents: Contents {
                mode,
                pending: None,
                settled: !mode.is_enabled(),
            },
            settled_headings: None,
            preface_title: header.value("preface-title").map(str::to_owned),
            expected: ExpectedLevel::at_the_top(parsed, doctype),
            footer: settings::shows_footer(&header),
            current: header.clone(),
            header,
            text: 0,
        };
        mapper.contents.pending = mapper.requested_contents(parsed);
        mapper
    }

    /// Refuses a document whose references have made its text more than
    /// `most_growth` bytes longer than its source.
    ///
    /// The text can outgrow its source without a reference: a title is
    /// counted where it is printed, and a typographic quote is longer than
    /// the apostrophe it replaces. That is the document's own text. So the
    /// growth charged is at most `referred`, what the references the author
    /// wrote could add, and a document without one is never refused.
    fn refuse_grown(
        &self,
        source: &str,
        origin: &str,
        referred: usize,
        most_growth: usize,
    ) -> Result<(), DomainError> {
        let grown = self.text.saturating_sub(source.len()).min(referred);
        if grown > most_growth {
            return Err(refused(
                origin,
                format!(
                    "its attribute references make its text more than {} longer than its \
                     source; {}",
                    size(u64::try_from(most_growth).unwrap_or(u64::MAX)),
                    raise("reference-growth")
                ),
            ));
        }
        Ok(())
    }

    /// Reports what the parser warned of: references to attributes that are
    /// not set, and blocks nested too deep.
    fn report_warnings(&mut self, parsed: &SourceDocument) {
        // An unresolved attribute reference is not a block the mapper walks
        // past — the parser reports it as a warning, with the name and the
        // place it was referenced. Both are better than anything reconstructed
        // from the rendered text afterwards.
        //
        // `{docdir}` in the attributes that name where themes and fonts are
        // is the one exception: Asciidoctor PDF puts the document's directory
        // there itself, and so does the theme.
        let places: Vec<u32> = settings::WITH_DOCDIR
            .iter()
            .filter(|name| self.header.get(name).is_some())
            .map(|name| entry_location(parsed, name).line)
            .collect();
        let mut referred: BTreeMap<_, usize> = BTreeMap::new();
        for warning in parsed.warnings() {
            if let WarningKind::SkippingReferenceToMissingAttribute { name, .. } = &warning.kind {
                let start = location_of(warning.location);
                if name == "docdir" && places.contains(&start.line) {
                    continue;
                }
                let before = referred.entry((start, name.as_str())).or_default();
                let location = self.referred_at(start, name, *before);
                *before += 1;
                self.skipped.push(SkippedConstruct::in_document(
                    format!("reference to attribute {name:?}, which is not set"),
                    location,
                ));
            } else if let WarningKind::MaxBlockNestingExceeded { limit, .. } = &warning.kind {
                self.skipped.push(SkippedConstruct::in_document(
                    format!("what is inside more than {limit} blocks"),
                    location_of(warning.location),
                ));
            }
        }
    }

    /// Maps the whole document.
    fn document(&mut self, parsed: &SourceDocument) -> Document {
        self.report_doctype(parsed);
        if let Some(id) = parsed.header().id() {
            self.skip_at(format!("id {id:?}"), SourceLocation::START);
        }
        for role in parsed.header().roles() {
            self.skip_at(format!("role {role:?}"), SourceLocation::START);
        }
        for entry in parsed.header().attributes() {
            self.watch_numbering(entry);
            self.report_attribute(entry);
        }

        let document = self.settings(parsed, Document::new().with_doctype(self.doctype));
        let document = self.header(parsed, document);
        let contents = self.place_contents(TocMode::Auto, TableOfContents::placed_before_body);
        let body = self.body(parsed);

        if self.preface_title.is_some() {
            let name = "preface-title";
            self.skip_at(format!("attribute {name:?}"), entry_location(parsed, name));
        }
        if !self.contents.settled {
            self.skip_at(CONTENTS.to_owned(), entry_location(parsed, "toc"));
        }
        let document = match self.footer {
            Some(shown) => document.with_setting(Setting::FooterShown(shown)),
            None => document,
        };
        contents
            .into_iter()
            .chain(body)
            .fold(document, Document::with_block)
    }

    /// Takes over what the document decides instead of its theme.
    fn settings(&mut self, parsed: &SourceDocument, document: Document) -> Document {
        let book = self.doctype == Doctype::Book;
        let (settings, refused) = settings::read(&self.header, book);
        for refusal in refused {
            self.skip_at(refusal.construct, entry_location(parsed, refusal.name));
        }
        settings.into_iter().fold(document, Document::with_setting)
    }

    /// Maps the title and everything the header says beneath it.
    ///
    /// Without a title there is no header to set, and a `title` attribute only
    /// changes the one there is. Nor does anything else make one: an `:author:` entry alone is
    /// metadata, which is how Asciidoctor PDF treats it too.
    fn header(&mut self, parsed: &SourceDocument, mut document: Document) -> Document {
        let header = parsed.header();
        if settings::hides_title(header) || header.title().is_none() {
            return document;
        }

        let title = if let Some(title) = self.header.get("title").map(str::to_owned) {
            // Said of the document as a whole, it wins over the title line.
            self.plain(&title)
        } else if let Some(title) = header.title_inlines() {
            // The document title is inline content like any other. It used to
            // be taken verbatim from `doctitle()`, which returns *rendered*
            // output — so a title reading `= *Bold* Title` put a literal
            // `<strong>` on the page.
            self.inline(title, SourceLocation::START)
        } else if let Some(title) = parsed.doctitle() {
            // A title set by the `doctitle` attribute has no tree upstream,
            // even when a title line is also present, so it is read as the
            // text `PlainTextRenderer` made of it, as an author's name is.
            self.plain(title)
        } else {
            return document;
        };

        // Set to nothing, it divides nothing.
        let separator = self.header.get("title-separator").unwrap_or(":");
        document = document.with_title(Title::new(title).divided_at(separator));

        for author in header.authors() {
            let mut mapped = Author::new(self.plain(author.name()));
            if let Some(email) = author.email() {
                mapped = mapped.with_email(self.plain(email));
            }
            document = document.with_author(mapped);
        }

        // Read from the attributes rather than from the revision line alone,
        // since an author may write `:revnumber:` instead.
        let mut revision = Revision::new();
        let read = |mapper: &mut Self, name: &str| {
            let value = mapper.header.value(name)?.to_owned();
            Some(mapper.plain(&value))
        };
        if let Some(label) = self.header.value_or("version-label", "Version") {
            let label = label.to_owned();
            revision = revision.with_label(self.plain(&label));
        }
        if let Some(number) = read(self, "revnumber") {
            revision = revision.with_number(number);
        }
        if let Some(date) = read(self, "revdate") {
            revision = revision.with_date(date);
        }
        if let Some(remark) = read(self, "revremark") {
            revision = revision.with_remark(remark);
        }
        document.with_revision(revision)
    }

    /// Reports a doctype that is laid out as an article for want of anything
    /// better, and what a manual page's header says that goes unprinted.
    ///
    /// Asciidoctor PDF makes a section of the latter, so leaving it out loses
    /// something the author wrote.
    fn report_doctype(&mut self, parsed: &SourceDocument) {
        let Some(doctype) = self.header.value("doctype").map(str::to_owned) else {
            return;
        };
        if matches!(doctype.as_str(), "article" | "book") {
            return;
        }
        self.skip_at(
            format!("doctype {doctype:?}"),
            entry_location(parsed, "doctype"),
        );

        if doctype == "manpage" {
            for name in ["manname", "manpurpose", "manvolnum"] {
                if self.header.value(name).is_some() {
                    self.skip_at(format!("attribute {name:?}"), entry_location(parsed, name));
                }
            }
        }
    }

    /// The table of contents the document asks for, wherever it is to go.
    ///
    /// A document with no sections has nothing to list. Asciidoctor PDF then
    /// leaves the table out, title and all, and so does this.
    fn requested_contents(&mut self, parsed: &SourceDocument) -> Option<TableOfContents> {
        if !self.contents.mode.is_enabled() {
            return None;
        }
        let sections = parsed.child_blocks().filter_map(|block| match block {
            SourceBlock::Section(section) if section.section_type() != SectionType::Discrete => {
                Some(section)
            }
            _ => None,
        });
        let book = self.doctype == Doctype::Book;
        let shallowest = sections
            .map(|section| real_level(section.level(), section.declared_style(), book))
            .min()?;

        let asked = self
            .header
            .get("toclevels")
            .map_or(DEFAULT_CONTENTS_DEPTH, leading_number);
        let least = i64::from(!book || shallowest > 0);
        let contents = TableOfContents::new(clamp_depth(asked.max(least)));

        // What the document says last, because Asciidoctor PDF reads the title
        // once it has set the rest.
        let mut said = self.header.clone();
        for block in parsed.descendant_blocks() {
            if let SourceBlock::DocumentAttribute(entry) = block
                && name_of(entry) == "toc-title"
            {
                said.read(entry);
            }
        }
        let title = said
            .value_or("toc-title", "Table of Contents")
            .map(str::to_owned);
        Some(match title {
            Some(title) => contents.with_title(self.plain(&title)),
            None => contents,
        })
    }

    /// Places the table of contents where its macro is, or reports a macro
    /// that has none to place.
    ///
    /// What the macro says about the table it stands for is reported, because
    /// Asciidoctor PDF takes the document's settings and not the macro's.
    fn contents_macro(&mut self, toc: &TocBlock<'_>) -> Vec<Block> {
        let Some(contents) = self.place_contents(TocMode::Macro, identity) else {
            self.contents.settled = true;
            self.skip(CONTENTS.to_owned(), toc.span());
            return Vec::new();
        };

        if let Some(title) = toc.title() {
            self.skip(format!("title {title:?}"), toc.span());
        }
        for attribute in toc.macro_attrlist().attributes() {
            let written = attribute.name().map_or_else(
                || attribute.value().to_owned(),
                |name| format!("{name}={}", attribute.value()),
            );
            if !written.is_empty() {
                self.skip(format!("attribute {written:?}"), toc.span());
            }
        }
        vec![contents]
    }

    /// Places the table of contents, finished off by `finish`, if `mode` says
    /// it belongs here.
    ///
    /// Asciidoctor PDF settles what the headings it lists read when it sets
    /// it, so what their signifiers say and which show a number is from then on
    /// what it is now.
    fn place_contents(
        &mut self,
        mode: TocMode,
        finish: impl FnOnce(TableOfContents) -> TableOfContents,
    ) -> Option<Block> {
        let contents = finish(self.contents.take(mode)?);
        self.settled_headings = Some((self.current.clone(), contents.depth()));
        Some(Block::Contents(contents))
    }

    /// Follows an attribute entry in the body, and reports one that comes too
    /// late to do anything.
    fn body_entry(&mut self, entry: &Attribute<'_>) {
        self.current.read(entry);
        self.watch_numbering(entry);

        let name = name_of(entry);
        if settings::is_settled_by_the_header(&name) {
            self.skip(format!("attribute {name:?} after the header"), entry.span());
        }
        self.report_attribute(entry);
    }

    /// Reports an attribute that asks for something nothing here does.
    fn report_attribute(&mut self, entry: &Attribute<'_>) {
        if let Some(construct) = settings::unhonoured(entry) {
            self.skip(construct, entry.span());
        }
    }

    /// Tells the numbering when an attribute entry changes what it counts.
    ///
    /// The entry is read, because the walk meets each change where it is
    /// written; a bare `:sectnums:` and `:sectnums: all` are told apart by
    /// its value.
    fn watch_numbering(&mut self, entry: &Attribute<'_>) {
        match (name_of(entry).as_str(), entry.value()) {
            // `numbered` is the attribute's old name.
            ("sectnums" | "numbered", value) => self.numbering.switch(match value {
                InterpretedValue::Unset => Numbered::Nothing,
                InterpretedValue::Value(value) if value == "all" => Numbered::Everything,
                InterpretedValue::Value(_) | InterpretedValue::Set => Numbered::Ordinary,
            }),
            ("appendix-number", InterpretedValue::Value(letter)) => {
                self.numbering.letter_after(letter);
            }
            _ => {}
        }
    }

    /// Maps text that exists only as a string upstream.
    fn plain(&mut self, text: &str) -> InlineText {
        self.decoded(map_plain_text(text), SourceLocation::START)
    }

    /// Maps a delimited block that holds others, or only what it holds if it is
    /// there for no other reason than to keep that together.
    fn container(
        &mut self,
        compound: &CompoundDelimitedBlock<'_>,
        block: &SourceBlock<'_>,
    ) -> Vec<Block> {
        let body = self.children(compound.child_blocks());
        if self.reading.is_group(location_of(block.span()).line) {
            return body;
        }
        let kind = match compound.context_kind() {
            CompoundDelimitedContext::Example => ContainerKind::Example,
            CompoundDelimitedContext::Sidebar => ContainerKind::Sidebar,
            CompoundDelimitedContext::Open if block.declared_style() == Some(ABSTRACT_STYLE) => {
                ContainerKind::Abstract
            }
            CompoundDelimitedContext::Open => ContainerKind::Open,
        };
        self.titled(block, Block::Container(Container::new(kind, body)))
    }

    /// Maps one parsed block into zero or more model blocks.
    ///
    /// Zero or more rather than exactly one because some parsed blocks are not
    /// content in their own right: a preamble is a transparent container around
    /// the blocks before the first section, and a document attribute is a
    /// directive the parser has already applied. Flattening the first and
    /// dropping the second keeps them out of the skipped list, where they would
    /// wrongly suggest something was lost.
    fn blocks(&mut self, block: &SourceBlock<'_>) -> Vec<Block> {
        self.report_unhonoured(block);
        if !matches!(block, SourceBlock::DocumentAttribute(_)) {
            // Read there when the document is done. An entry no block comes
            // after is never carried out.
            self.footer = settings::shows_footer(&self.current);
        }

        match block {
            SourceBlock::Simple(simple) => self.simple(simple, block),

            // A discrete heading arrives as a section that holds nothing: the
            // parser gives it its own context and leaves the blocks after it
            // where they were. Mapping it to a section all the same would put
            // a container around nothing and give the engine an outline entry
            // for a heading that asked to stay out of the structure.
            SourceBlock::Section(source_section)
                if source_section.resolved_context().as_ref() == FLOATING_TITLE_CONTEXT =>
            {
                let text = self.inline(
                    source_section.section_title_inlines(),
                    location_of(source_section.span()),
                );
                vec![Block::Heading {
                    text,
                    level: clamp_level(source_section.level()),
                }]
            }

            SourceBlock::Section(source_section) => self.section(source_section),

            SourceBlock::RawDelimited(raw) => {
                // A comment maps to nothing, and nothing cannot carry a title.
                self.verbatim(raw).map_or_else(Vec::new, |verbatim| {
                    let verbatim = verbatim.fitted(self.is_fitted(block));
                    self.titled(block, Block::Verbatim(verbatim))
                })
            }

            SourceBlock::Admonition(admonition) => self.admonition(admonition, block),

            SourceBlock::Quote(quote) => self.quotation(quote, block),

            SourceBlock::CompoundDelimited(compound) => self.container(compound, block),

            SourceBlock::Break(source_break) => {
                let kind = match source_break.kind() {
                    BreakType::Page => BreakKind::Page,
                    BreakType::Thematic => BreakKind::Thematic,
                    // A kind of break added upstream after 0.33: reported, so
                    // that it is not lost without a trace.
                    _ => {
                        self.skip("break".to_owned(), block.span());
                        return Vec::new();
                    }
                };
                vec![Block::Break(kind)]
            }

            SourceBlock::List(list) => self.list(list, block),

            // A transparent container. The document's own is taken apart
            // before it gets here.
            SourceBlock::Preamble(preamble) => self.children(preamble.child_blocks()),

            SourceBlock::Toc(toc) => self.contents_macro(toc),

            // Already applied by the parser, so nothing is lost by not
            // rendering it. What is numbered, and how, depends on where one
            // stands.
            SourceBlock::DocumentAttribute(entry) => {
                self.body_entry(entry);
                Vec::new()
            }

            other => {
                self.skip(describe(other), other.span());
                Vec::new()
            }
        }
    }

    /// Maps the document's blocks, those before its first section apart.
    ///
    /// The parser's own preamble stops at a discrete heading, and a document
    /// without a title line has none, though a book then has one all the same.
    fn body(&mut self, parsed: &SourceDocument) -> Vec<Block> {
        let mut blocks = Vec::new();
        for block in parsed.child_blocks() {
            match block {
                SourceBlock::Preamble(preamble) => blocks.extend(preamble.child_blocks()),
                block => blocks.push(block),
            }
        }
        let start = blocks.iter().position(|block| is_section(block));
        let (before, sections) = blocks.split_at(start.unwrap_or(0));

        let mut mapped = self.before_sections(parsed, before, sections.first().copied());
        mapped.extend(self.children(sections.iter().copied()));
        mapped
    }

    /// Maps what comes before the first section.
    ///
    /// It is a preamble if there is a title for it to come after, or if the
    /// document is a book that does not open with an abstract. The table of
    /// contents may be asked for at its end. Under a title of its own it is a
    /// chapter, and then it has no end to put the contents at.
    fn before_sections(
        &mut self,
        parsed: &SourceDocument,
        before: &[&SourceBlock<'_>],
        next: Option<&SourceBlock<'_>>,
    ) -> Vec<Block> {
        let first = before
            .iter()
            .find(|block| !matches!(block, SourceBlock::DocumentAttribute(_)));
        let abstract_first = first.is_some_and(|block| block.declared_style() == Some("abstract"));
        let book = self.doctype == Doctype::Book;
        let preamble =
            first.is_some() && (parsed.header().title().is_some() || book && !abstract_first);

        let preface = if preamble && book && !abstract_first {
            self.preface_title.take()
        } else {
            None
        };
        let mut blocks = self.children(before.iter().copied());
        if let Some(title) = preface {
            return vec![self.preface(&title, next, blocks)];
        }
        if preamble {
            blocks.extend(self.place_contents(TocMode::Preamble, identity));
        }
        blocks
    }

    /// Sets a book's preamble under `title`, at the level of what comes next.
    ///
    /// Before a part, that is beside the parts, where everything but a part
    /// looks like one without a number.
    fn preface(&mut self, title: &str, next: Option<&SourceBlock<'_>>, body: Vec<Block>) -> Block {
        let title = Title::new(self.plain(title));
        let beside_parts = matches!(next, Some(SourceBlock::Section(section))
            if real_level(section.level(), section.declared_style(), true) == 0);
        if beside_parts {
            Self::part(title, None, None, None, body)
        } else {
            let preface = Section::new(title, clamp_level(1));
            Block::Section(body.into_iter().fold(preface, Section::with_block))
        }
    }

    /// Maps a simple block: a paragraph, or an indented literal one.
    fn simple(
        &mut self,
        simple: &asciidoc_parser::blocks::SimpleBlock<'_>,
        block: &SourceBlock<'_>,
    ) -> Vec<Block> {
        // An indented paragraph is a literal block, not body text: the
        // indentation is the author asking for it to be left alone.
        if simple.style() != SimpleBlockStyle::Paragraph {
            let kind = match simple.style() {
                SimpleBlockStyle::Listing => VerbatimKind::Listing,
                SimpleBlockStyle::Source => VerbatimKind::Source,
                _ => VerbatimKind::Literal,
            };
            let verbatim = self
                .verbatim_content(
                    kind,
                    simple.content(),
                    replacements(simple.attrlist(), Defaults::Verbatim),
                )
                .fitted(self.is_fitted(block));
            return self.titled(block, Block::Verbatim(verbatim));
        }

        let text = self.inline_with(
            simple.content().inlines(),
            SoftBreaks::Fill,
            replacements(simple.attrlist(), Defaults::Normal),
            location_of(simple.span()),
        );
        if text.is_empty() {
            return Vec::new();
        }

        let presentation = Self::paragraph_presentation(block);
        let paragraph = Block::Paragraph(Paragraph::new(text).with_presentation(presentation));
        // An abstract may be one paragraph, as it may be an open block.
        if block.declared_style() == Some(ABSTRACT_STYLE) {
            let abstract_block = Container::new(ContainerKind::Abstract, vec![paragraph]);
            return self.titled(block, Block::Container(abstract_block));
        }
        self.titled(block, paragraph)
    }

    /// Reads a paragraph's attribute list for how it asked to be set.
    ///
    /// A role this renderer has no meaning for is passed over here;
    /// [`Self::report_unhonoured`] has already named it.
    fn paragraph_presentation(block: &SourceBlock<'_>) -> ParagraphPresentation {
        let mut presentation = ParagraphPresentation::body();

        for role in block.roles() {
            if role == LEAD_ROLE {
                presentation = presentation.as_lead();
            } else if let Some(alignment) = Alignment::from_role(role) {
                presentation = presentation.with_alignment(alignment);
            }
        }

        presentation
    }

    /// Reports what a block's attribute list asked for and nothing acts on:
    /// each explicit ID, each role with no meaning here, each option.
    ///
    /// The block renders the same either way. Naming what was dropped is the
    /// promise the inline path makes about a span's attributes, kept for
    /// blocks: the omission is never silent.
    fn report_unhonoured(&mut self, block: &SourceBlock<'_>) {
        // The author asked for a comment to be left out, its attributes with
        // it.
        if matches!(block, SourceBlock::RawDelimited(raw)
            if raw.resolved_context().as_ref() == COMMENT_CONTEXT)
        {
            return;
        }

        if let Some(style) = block.declared_style()
            && !is_honoured_style(block, style)
        {
            self.skip_at(
                format!("block style {style:?}"),
                self.declared_at(block.span(), style, Which::Last),
            );
        }
        for id in explicit_ids(block) {
            let place = self.declared_at(block.span(), id, Which::Last);
            self.skip_at(format!("id {id:?}"), place);
        }
        let mut seen: Vec<&str> = Vec::new();
        for role in block.roles() {
            let before = seen.iter().filter(|seen| **seen == role).count();
            seen.push(role);
            if !is_honoured_role(block, role) {
                let place = self.declared_at(block.span(), role, Which::After(before));
                self.skip_at(format!("role {role:?}"), place);
            }
        }
        let mut seen: Vec<&str> = Vec::new();
        for option in block.options() {
            let before = seen.iter().filter(|seen| **seen == option).count();
            seen.push(option);
            if !is_applied_option(block, option) {
                let place = self.declared_at(block.span(), option, Which::After(before));
                self.skip_at(format!("option {option:?}"), place);
            }
        }
    }

    /// Where the attribute `name` is referred to, from `start` on, after so many
    /// others. The parser may say no more than where the text begins.
    fn referred_at(&self, start: SourceLocation, name: &str, others: usize) -> SourceLocation {
        let reference = format!("{{{}}}", name.to_lowercase());
        let first = usize::try_from(start.line).unwrap_or(1).saturating_sub(1);
        let lines = (start.line..).zip(self.lines.iter().skip(first));
        let lines = lines.take_while(|(_, line)| !line.trim_end().is_empty());
        let mut places = lines.flat_map(|(number, line)| {
            let found = line.to_lowercase().matches(&reference).count();
            std::iter::repeat_n(number, found)
        });
        match places.nth(others) {
            Some(line) if line != start.line => SourceLocation::new(line, 1),
            _ => start,
        }
    }

    /// Where the line is that declares `name` about the block at `span`, or the
    /// start of the block if none is found to.
    ///
    /// A block begins at the first of those lines for the parser, but for a
    /// list inside another, which begins at its first item.
    fn declared_at(&self, span: Span<'_>, name: &str, which: Which) -> SourceLocation {
        let start = location_of(span);
        let first = usize::try_from(start.line).unwrap_or(1).saturating_sub(1);
        let (above, below) = self.lines.split_at(first.min(self.lines.len()));
        let above = above.iter().rev().take_while(|line| is_above_block(line));
        let from = first - above.count();
        let below = below.iter().take_while(|line| is_above_block(line));
        let to = first + below.count();

        let names = |line: &str| {
            line.split(|c: char| !(c.is_alphanumeric() || matches!(c, '-' | '_' | ':')))
                .any(|word| word == name)
        };
        let declared = |from: usize, to: usize| {
            let lines = (1..).zip(&self.lines).skip(from).take(to - from);
            let mut found = lines
                .filter(|(_, line)| is_attribute_line(line.trim_end()) && names(line))
                .map(|(number, _)| SourceLocation::new(number, 1));
            match which {
                Which::Last => found.last(),
                Which::After(others) => found.nth(others),
            }
        };
        (declared(first, to).or_else(|| declared(from, first))).unwrap_or(start)
    }

    /// Maps a section and everything nested inside it.
    ///
    /// Usually one block. A special section written at level zero, such as an
    /// appendix beside a book's parts, is really at level one, so the level-one
    /// sections the parser nested in it are its siblings and follow it.
    fn section(&mut self, source: &SectionBlock<'_>) -> Vec<Block> {
        let heading = self.inline(source.section_title_inlines(), location_of(source.span()));
        // Asciidoctor PDF sets an article's abstract as a block with a title,
        // which is not divided, and has a number only in the numbers of what
        // it holds.
        let listed =
            self.doctype == Doctype::Book || source.declared_style() != Some(ABSTRACT_STYLE);
        let heading = if listed {
            self.divided(heading, source)
        } else {
            Title::new(heading)
        };
        self.report_section_style(source);
        if let Some(id) = anchor_after_title(source) {
            self.skip(format!("id {id:?}"), source.span());
        }

        let number = source.section_number();
        let mut assigned = self.numbering.enter(&numbering::Source {
            level: source.level(),
            style: source.declared_style(),
            title: source.section_title(),
            // Only an appendix has a caption. A section inside one has the
            // letter in its number too.
            letter: source
                .caption()
                .and(number)
                .and_then(SourceNumber::appendix_letter),
            number_parts: self.current.is_set("partnums"),
        });
        if !listed || assigned.level > self.headings(assigned.level).levels_numbered() {
            assigned.number = None;
        }
        let theme = self.declared_theme(source);
        let signifier = self.signifier(&assigned);

        self.report_sequence(source);
        let outer = std::mem::replace(
            &mut self.expected,
            ExpectedLevel::under(assigned.level, source.declared_style()),
        );

        let raised = assigned.level > source.level();
        let mut children = source.child_blocks().peekable();
        let mut body = Vec::new();
        while let Some(child) = children.next_if(|child| !(raised && is_level_one(child))) {
            body.extend(self.blocks(child));
        }
        self.numbering.leave();
        self.expected = outer;

        let block = if self.doctype == Doctype::Book && assigned.level == 0 {
            Self::part(heading, assigned.part, signifier, theme, body)
        } else {
            self.numbered_section(heading, assigned, signifier, theme, listed, body)
        };

        let mut mapped = vec![block];
        mapped.extend(children.flat_map(|sibling| self.blocks(sibling)));
        mapped
    }

    /// Divides a section's title where the document or the section names a
    /// separator. Unlike the document's title, it has no default one.
    fn divided(&self, heading: InlineText, source: &SectionBlock<'_>) -> Title {
        let own = source
            .attrlist()
            .and_then(|attrlist| attrlist.named_attribute("separator"))
            .map(ElementAttribute::value);
        let heading = Title::new(heading);
        match own.or_else(|| self.current.value("title-separator")) {
            Some(separator) => heading.divided_at(separator),
            None => heading,
        }
    }

    /// Reports a section written deeper than what it is in allows, in
    /// Asciidoctor's words.
    fn report_sequence(&mut self, source: &SectionBlock<'_>) {
        let level = source.level();
        let expected = match self.expected {
            ExpectedLevel::PartOrChapter if level > 1 => "levels 0 or 1".to_owned(),
            ExpectedLevel::Exactly(expected) if level > expected => format!("level {expected}"),
            _ => return,
        };
        self.skip(
            format!("section title out of sequence: expected {expected}, got level {level}"),
            source.section_title_source(),
        );
    }

    /// The word a numbered chapter or part sets before its number, as the
    /// document has it where the heading stands.
    ///
    /// "Chapter" and "Part" are what Asciidoctor PDF says when the document is
    /// silent, so the words belong to this adapter and not to the model.
    fn signifier(&mut self, assigned: &Assigned) -> Option<InlineText> {
        let (name, default) = match assigned {
            Assigned { part: Some(_), .. } => ("part-signifier", "Part"),
            Assigned {
                level: 1,
                number: Some(_),
                ..
            } if self.doctype == Doctype::Book => ("chapter-signifier", "Chapter"),
            _ => return None,
        };
        let word = self
            .headings(assigned.level)
            .value_or(name, default)?
            .to_owned();
        Some(self.plain(&word))
    }

    /// The attributes that say how a heading at `level` reads: those the table
    /// of contents found, if it lists the heading and has been placed.
    fn headings(&self, level: usize) -> &Attributes {
        match &self.settled_headings {
            Some((settled, depth)) if level == 0 || depth.includes(clamp_level(level)) => settled,
            _ => &self.current,
        }
    }

    /// Builds a part of a book from what its heading and body came to.
    fn part(
        heading: Title,
        number: Option<PartNumber>,
        signifier: Option<InlineText>,
        theme: Option<ThemeId>,
        body: Vec<Block>,
    ) -> Block {
        let mut part = Part::new(heading);
        if let Some(number) = number {
            part = part.with_number(number);
        }
        if let Some(signifier) = signifier {
            part = part.with_signifier(signifier);
        }
        if let Some(theme) = theme {
            part = part.with_theme(theme);
        }
        Block::Part(body.into_iter().fold(part, Part::with_block))
    }

    /// Builds a section from what its heading and body came to.
    fn numbered_section(
        &mut self,
        heading: Title,
        assigned: Assigned,
        signifier: Option<InlineText>,
        theme: Option<ThemeId>,
        listed: bool,
        body: Vec<Block>,
    ) -> Block {
        let mut section = Section::new(heading, clamp_level(assigned.level));
        // As the document has it where the appendix ends, as in Asciidoctor.
        let word = self.current.value_or("appendix-caption", "Appendix");
        if let Some(caption) = assigned.caption(word) {
            section = section.with_caption(self.plain(&caption));
        }
        if let Some(number) = assigned.number {
            section = section.with_number(number);
        }
        if let Some(signifier) = signifier {
            section = section.with_signifier(signifier);
        }
        if let Some(theme) = theme {
            section = section.with_theme(theme);
        }
        if !listed {
            section = section.unlisted();
        }
        Block::Section(body.into_iter().fold(section, Section::with_block))
    }

    /// Reports a section style that asks for something the page does not show.
    ///
    /// The styles passed over ask for nothing more than a section: the rest is
    /// numbering, which is settled elsewhere.
    fn report_section_style(&mut self, source: &SectionBlock<'_>) {
        let Some(style) = source.declared_style() else {
            return;
        };

        match style {
            "preface" | "abstract" | "glossary" | "colophon" | "dedication" | "acknowledgments"
            | "appendix" => {}
            "index" | "bibliography" => self.skip(format!("{style} section"), source.span()),
            _ if is_level_style(style) => {}
            _ => {
                let place = self.declared_at(source.span(), style, Which::Last);
                self.skip_at(format!("section style {style:?}"), place);
            }
        }
    }

    /// Maps an admonition, in either of the two forms it can take.
    fn admonition(
        &mut self,
        admonition: &asciidoc_parser::blocks::AdmonitionBlock<'_>,
        block: &SourceBlock<'_>,
    ) -> Vec<Block> {
        {
            {
                let kind = match admonition.variant() {
                    AdmonitionVariant::Note => AdmonitionKind::Note,
                    AdmonitionVariant::Tip => AdmonitionKind::Tip,
                    AdmonitionVariant::Important => AdmonitionKind::Important,
                    AdmonitionVariant::Caution => AdmonitionKind::Caution,
                    AdmonitionVariant::Warning => AdmonitionKind::Warning,
                };

                // The single-paragraph form carries its text directly; the
                // delimited form carries child blocks instead.
                let body = if let Some(content) = admonition.content() {
                    vec![Block::Paragraph(Paragraph::new(
                        // The parser gives an admonition's paragraph the normal
                        // substitutions whatever its `subs` says.
                        self.inline(content.inlines(), location_of(admonition.span())),
                    ))]
                } else {
                    self.children(admonition.child_blocks())
                };

                let caption = self.admonition_caption(kind, block);
                let admonition = Admonition::new(kind, body).with_caption(caption);
                self.titled(block, Block::Admonition(admonition))
            }
        }
    }

    /// What an admonition is labelled with: its own `caption`, or the
    /// document's caption for its kind where it stands, or the caption of its
    /// kind. Text and nothing else, as in Asciidoctor PDF, which prints a
    /// caption's `*` and `<` as they are.
    fn admonition_caption(&mut self, kind: AdmonitionKind, block: &SourceBlock<'_>) -> InlineText {
        let own = block
            .attrlist()
            .and_then(|attrlist| attrlist.named_attribute("caption"))
            .map(|caption| caption.value().to_owned());
        let name = format!("{}-caption", kind.caption().to_ascii_lowercase());
        let caption = own
            .or_else(|| self.current.value(&name).map(str::to_owned))
            .unwrap_or_else(|| kind.caption().to_owned());
        self.plain(&caption)
    }

    /// Maps a quotation, prose or verse, with whatever attribution it carries.
    fn quotation(
        &mut self,
        quote: &asciidoc_parser::blocks::QuoteBlock<'_>,
        block: &SourceBlock<'_>,
    ) -> Vec<Block> {
        {
            {
                let kind = match quote.kind() {
                    SourceQuoteType::Verse => QuotationKind::Verse,
                    SourceQuoteType::Quote => QuotationKind::Quote,
                };

                let body = if let Some(content) = quote.content() {
                    let inlines = content.inlines();
                    let location = location_of(quote.span());
                    // A verse's line endings are the content — the shape of the
                    // lines is what makes it a verse — so they become explicit
                    // breaks. A quote is prose and is filled like any other
                    // paragraph.
                    let soft_breaks = if kind == QuotationKind::Verse {
                        SoftBreaks::Keep
                    } else {
                        SoftBreaks::Fill
                    };
                    let replacements = replacements(quote.attrlist(), Defaults::Normal);
                    let text = self.inline_with(inlines, soft_breaks, replacements, location);
                    vec![Block::Paragraph(Paragraph::new(text))]
                } else {
                    self.children(quote.child_blocks())
                };

                let mut quotation = Quotation::new(kind, body);
                let location = location_of(quote.span());
                // Each is read from its tree, as body text is. Skips are
                // reported at the quote: the tree of a value from the
                // attribute list is located within the value, not the source.
                if let Some(attribution) = quote.attribution_inlines() {
                    quotation = quotation
                        .with_attribution(self.decoded(map_attribution(attribution), location));
                }
                if let Some(citation) = quote.citetitle_inlines() {
                    quotation =
                        quotation.with_citation(self.decoded(map_attribution(citation), location));
                }

                self.titled(block, Block::Quotation(quotation))
            }
        }
    }

    /// Reads a section's declared theme, recording a malformed one as skipped.
    ///
    /// A theme name that is not a well-formed identifier is reported rather than
    /// passed along: an unusable name would otherwise surface later as a
    /// confusing "unknown theme" against a name the author never typed.
    fn declared_theme(&mut self, section: &SectionBlock<'_>) -> Option<ThemeId> {
        let attribute = section.attrlist()?.named_attribute(THEME_ATTRIBUTE)?;
        let value = attribute.value();

        match ThemeId::new(value) {
            Ok(id) => Some(id),
            Err(error) => {
                self.skip(
                    format!("theme attribute {value:?} ({error})"),
                    section.span(),
                );
                None
            }
        }
    }

    /// Maps a delimited block whose content is kept exactly as written.
    ///
    /// A comment block is dropped and *not* reported: the author asked for it
    /// to be left out, so naming it as a skipped construct would report the
    /// renderer doing exactly what was asked.
    fn verbatim(
        &mut self,
        raw: &asciidoc_parser::blocks::RawDelimitedBlock<'_>,
    ) -> Option<Verbatim> {
        let context = raw.resolved_context().to_string();
        if context == COMMENT_CONTEXT {
            return None;
        }

        let kind = match context.as_str() {
            "literal" => VerbatimKind::Literal,
            "source" => VerbatimKind::Source,
            // A passthrough or stem block has no target format to pass through
            // to, so its content is set as written, which is what a literal
            // block is.
            _ => VerbatimKind::Listing,
        };

        Some(self.verbatim_content(
            kind,
            raw.content(),
            replacements(raw.attrlist(), Defaults::Verbatim),
        ))
    }

    /// Whether the text of a verbatim block is made small enough for its
    /// longest line, because the block asks for it or the document does for
    /// every one.
    fn is_fitted(&self, block: &SourceBlock<'_>) -> bool {
        block.options().contains(&AUTOFIT_OPTION) || self.current.is_set("autofit-option")
    }

    /// A verbatim block of `kind` holding the text the author typed.
    ///
    /// Verbatim content still passes through the special-character
    /// substitution, so `<` arrives as a character reference node. Mapping it
    /// gives back the character; there is no structure to find, because no
    /// other substitution ran unless the block's `subs` asked for it.
    fn verbatim_content(
        &mut self,
        kind: VerbatimKind,
        content: &asciidoc_parser::content::Content<'_>,
        replacements: Replacements,
    ) -> Verbatim {
        // Mapped, but otherwise untouched: a verbatim block is read for its
        // characters, so every space and newline in it is one the author typed.
        // Paragraphs are filled instead — see `inline`.
        let lines: Vec<VerbatimLine> = map_verbatim(content.inlines(), replacements)
            .into_iter()
            .map(|line| VerbatimLine {
                text: self.reading.without_marks(line.text),
                ..line
            })
            .collect();
        // The parser trims the ends of a delimited block only, and stops at
        // the first node that is not text (asciidoc-parser#1595), so a line
        // an empty passthrough or a mark left blank can survive it.
        let kept = without_blank_ends(&lines);
        self.text = self.text.saturating_add(kept.text.len());
        let verbatim = Verbatim::new(kind, kept.text);
        // A lone line an index term or an anchor held is written as nothing,
        // as no line is, and only the trim knows which of the two it was.
        if kept.holds_a_line {
            verbatim.holding_a_line()
        } else {
            verbatim
        }
    }

    /// Maps a list and its items.
    fn list(&mut self, list: &SourceList<'_>, block: &SourceBlock<'_>) -> Vec<Block> {
        let kind = match list.kind() {
            SourceListType::Ordered => ListKind::Ordered,
            SourceListType::Description => ListKind::Description,
            // A callout list belongs with the callouts it explains, which are
            // tier 5. Setting it as an ordinary list keeps its text.
            _ => ListKind::Unordered,
        };

        let title = self.title(block);
        let mut presentation = self.list_presentation(block.attrlist(), kind, block.span());

        let mut items = Vec::new();
        for child in list.child_blocks() {
            let SourceBlock::ListItem(source_item) = child else {
                continue;
            };
            self.report_unhonoured(child);

            let mut item = ListItem::new(self.children(source_item.child_blocks()));
            if let ListItemMarker::DefinedTerm { term, source, .. } = source_item.list_item_marker()
            {
                item = item.with_term(self.inline(term.inlines(), location_of(source)));
            }
            // The parser has already taken the `[x]` out of the item's text, so
            // nothing has to strip it here — and nothing can put it back.
            if let Some(checked) = source_item.checkbox() {
                item = item.with_checkbox(checked);
            }
            items.push(item);
        }

        // A style the source declares has its say over what the items look like.
        let is_checklist = items.iter().any(|item| item.checkbox().is_some());
        if is_checklist && presentation.form() == ListForm::Stacked {
            presentation = presentation.with_form(ListForm::Checklist);
        }
        let list = List::new(kind, items).with_presentation(presentation);
        vec![under(title, Block::List(list))]
    }

    /// Reads a list's attribute list for how it asked to be set.
    ///
    /// An attribute this renderer does not honour is reported by name, and the
    /// list still renders with its default presentation: a presentation choice
    /// must never cost an author their content.
    fn list_presentation(
        &mut self,
        attrlist: Option<&Attrlist<'_>>,
        kind: ListKind,
        span: Span<'_>,
    ) -> ListPresentation {
        let mut presentation = ListPresentation::stacked();

        if let Some(attrlist) = attrlist {
            if let Some(style) = attrlist.block_style() {
                if let Some(marker) = ListMarker::from_style(style) {
                    presentation = presentation.with_marker(marker);
                } else if let Some(form) = ListForm::from_style(style) {
                    presentation = presentation.with_form(form);
                } else if style != GLOSSARY_STYLE || kind != ListKind::Description {
                    // A glossary is a description list by another name, so
                    // that style alone asks for nothing further.
                    let place = self.declared_at(span, style, Which::Last);
                    self.skip_at(format!("list style {style:?}"), place);
                }
            }

            if let Some(start) = attrlist.named_attribute(START_ATTRIBUTE) {
                match ListStart::parse(start.value()) {
                    Ok(declared) => presentation = presentation.with_start(declared),
                    Err(error) => {
                        let place = self.declared_at(span, START_ATTRIBUTE, Which::Last);
                        self.skip_at(error.to_string(), place);
                    }
                }
            }
        }

        presentation
    }

    /// Maps a block's children.
    fn children<'a>(&mut self, blocks: impl Iterator<Item = &'a SourceBlock<'a>>) -> Vec<Block> {
        blocks.flat_map(|child| self.blocks(child)).collect()
    }

    /// Wraps a mapped block in its title, if the source gave it one.
    fn titled(&mut self, source: &SourceBlock<'_>, mapped: Block) -> Vec<Block> {
        vec![under(self.title(source), mapped)]
    }

    /// The title the source gave a block.
    fn title(&mut self, source: &SourceBlock<'_>) -> Option<InlineText> {
        let title = source.title_content()?;
        Some(self.inline(title.inlines(), location_of(source.span())))
    }

    /// Maps a run of inline nodes as prose under the normal substitutions,
    /// recording what was skipped.
    ///
    /// The location is the enclosing block's. Each parser node carries a span
    /// of its own, but reporting at the block keeps the report as it was when
    /// no finer location was available; narrowing it is a separate change.
    fn inline(&mut self, nodes: &[InlineNodeTree<'_>], location: SourceLocation) -> InlineText {
        self.inline_with(nodes, SoftBreaks::Fill, Replacements::Applied, location)
    }

    /// The same, under a chosen rule for line endings and for a block that may
    /// have chosen its substitutions.
    ///
    /// Only a verse keeps its line endings. Everything else is prose, and prose
    /// is filled.
    fn inline_with(
        &mut self,
        nodes: &[InlineNodeTree<'_>],
        soft_breaks: SoftBreaks,
        replacements: Replacements,
        location: SourceLocation,
    ) -> InlineText {
        self.decoded(
            map_inlines_under(nodes, soft_breaks, replacements),
            location,
        )
    }

    fn decoded(&mut self, decoded: DecodedInline, location: SourceLocation) -> InlineText {
        for construct in decoded.unsupported {
            self.skipped
                .push(SkippedConstruct::in_document(construct, location));
        }

        self.text = self.text.saturating_add(length(decoded.text.nodes()));
        without_marks(decoded.text, self.reading)
    }

    fn skip(&mut self, construct: String, span: Span<'_>) {
        self.skip_at(construct, location_of(span));
    }

    fn skip_at(&mut self, construct: String, location: SourceLocation) {
        self.skipped
            .push(SkippedConstruct::in_document(construct, location));
    }
}

/// The bytes of text in some inline nodes.
fn length(nodes: &[InlineNode]) -> usize {
    nodes
        .iter()
        .map(|node| match node {
            InlineNode::Text(text) => text.len(),
            InlineNode::Styled { children, .. } => length(children),
            InlineNode::LineBreak => 1,
        })
        .fold(0, usize::saturating_add)
}

/// The text without what the reading put in it to have it read as text.
fn without_marks(text: InlineText, reading: &Reading<'_>) -> InlineText {
    fn clean(node: &InlineNode, reading: &Reading<'_>) -> InlineNode {
        match node {
            InlineNode::Text(text) => InlineNode::Text(reading.without_marks(text.clone())),
            InlineNode::Styled { style, children } => InlineNode::styled(
                *style,
                children.iter().map(|child| clean(child, reading)).collect(),
            ),
            InlineNode::LineBreak => InlineNode::LineBreak,
        }
    }
    if reading.mark().is_none() {
        return text;
    }
    InlineText::from_nodes(
        text.nodes()
            .iter()
            .map(|node| clean(node, reading))
            .collect(),
    )
}

/// The lines joined, without those at either end that are blank, and without
/// the whitespace the last one ends with.
///
/// Asciidoctor's rule for verbatim content: after every substitution, a line
/// at either end that is empty once its trailing whitespace is gone is
/// dropped. A line an index term or an anchor stood on is not blank, though
/// nothing on it is drawn. Whitespace is what Ruby's `rstrip` removes, so a
/// line holding only a no-break space is kept, as there.
fn without_blank_ends(lines: &[VerbatimLine]) -> KeptLines {
    let is_kept =
        |line: &VerbatimLine| line.holds_target || !without_trailing_blanks(&line.text).is_empty();
    let start = lines.iter().position(is_kept).unwrap_or(lines.len());
    let end = lines
        .iter()
        .rposition(is_kept)
        .map_or(start, |last| last + 1);

    let mut text = String::new();
    for (index, line) in lines.iter().enumerate().take(end).skip(start) {
        if index > start {
            text.push('\n');
        }
        if index + 1 == end {
            text.push_str(without_trailing_blanks(&line.text));
        } else {
            text.push_str(&line.text);
        }
    }
    KeptLines {
        text,
        holds_a_line: end > start,
    }
}

/// The lines of a verbatim block that the trim kept, joined.
struct KeptLines {
    text: String,
    /// Whether any line was kept, which the text cannot say when the one kept
    /// line is empty.
    holds_a_line: bool,
}

/// The text without the whitespace it ends with, as Ruby's `rstrip` reads
/// whitespace.
fn without_trailing_blanks(text: &str) -> &str {
    text.trim_end_matches(['\0', '\t', '\n', '\u{b}', '\u{c}', '\r', ' '])
}

/// Whether a block is a section, and not only a heading.
fn is_section(block: &SourceBlock<'_>) -> bool {
    matches!(block, SourceBlock::Section(section)
        if section.section_type() != SectionType::Discrete)
}

/// Whether a block is a section the source wrote at level one.
fn is_level_one(block: &SourceBlock<'_>) -> bool {
    matches!(block, SourceBlock::Section(section)
        if section.level() == 1 && section.section_type() != SectionType::Discrete)
}

/// Where the header last sets an attribute.
fn entry_location(parsed: &SourceDocument, name: &str) -> SourceLocation {
    parsed
        .header()
        .attributes()
        .rfind(|entry| name_of(entry) == name)
        .map_or(SourceLocation::START, |entry| location_of(entry.span()))
}

/// What the skipped report calls a table of contents that is not set.
const CONTENTS: &str = "table of contents";

/// How deep the table of contents goes when the document does not say.
const DEFAULT_CONTENTS_DEPTH: i64 = 2;

/// `block` under its title, if it has one.
fn under(title: Option<InlineText>, block: Block) -> Block {
    match title {
        Some(title) => Block::Titled {
            title,
            block: Box::new(block),
        },
        None => block,
    }
}

/// The ID of an anchor written at the end of a section's title.
///
/// The parser takes the anchor out of the title, so what is left after the
/// title on its line is one only if the parser found one. It keeps the ID where
/// it also keeps the IDs it makes up, so the name is read from the source.
fn anchor_after_title<'src>(source: &'src SectionBlock<'src>) -> Option<&'src str> {
    let section = source.span();
    let title = source.section_title_source();
    let end = title.byte_offset() + title.data().len() - section.byte_offset();
    let line = section.data().get(end..)?.lines().next()?;

    let anchor = line.trim_start().strip_prefix("[[")?;
    anchor.split([',', ']']).next()
}

/// The context the parser gives a heading that opens no section.
const FLOATING_TITLE_CONTEXT: &str = "floating_title";

/// The list style that marks a description list as a glossary.
const GLOSSARY_STYLE: &str = "glossary";

/// The context the parser gives a comment block.
const COMMENT_CONTEXT: &str = "comment";

/// The option that turns every line ending in a paragraph into a break.
const HARD_BREAKS_OPTION: &str = "hardbreaks";

/// The option that makes the text of a verbatim block small enough for its
/// longest line.
const AUTOFIT_OPTION: &str = "autofit";

/// The IDs the author gave a block, each once, in the order they were written.
///
/// Read from the anchor and the attribute list, never from `IsBlock::id`: for
/// a section that falls back to the ID the parser generated, which no author
/// wrote and nobody should be told about.
fn explicit_ids<'src>(block: &'src SourceBlock<'src>) -> Vec<&'src str> {
    let mut ids = Vec::new();
    let mut add = |id: &'src str| {
        if !ids.contains(&id) {
            ids.push(id);
        }
    };

    if let Some(anchor) = block.anchor() {
        add(anchor.data());
    }
    if let Some(attrlist) = block.attrlist() {
        if let Some(anchor) = attrlist.anchor() {
            add(anchor);
        }
        if let Some(first) = attrlist.nth_attribute(1) {
            for item in first.shorthand_items() {
                if let Some(id) = item.strip_prefix('#') {
                    add(id);
                }
            }
        }
        if let Some(named) = attrlist.named_attribute("id") {
            add(named.value());
        }
    }

    ids
}

/// Whether the block is set as `style` asks, or the style is reported
/// elsewhere.
fn is_honoured_style(block: &SourceBlock<'_>, style: &str) -> bool {
    match block {
        _ if style == "normal" => true,
        // A section's style and a list's are reported where they are read, and
        // neither a table nor an image is set at all.
        SourceBlock::Section(_)
        | SourceBlock::List(_)
        | SourceBlock::Table(_)
        | SourceBlock::Media(_)
        // Only its style makes it one.
        | SourceBlock::Admonition(_) => true,
        SourceBlock::Simple(simple) => {
            matches!(style, "source" | "listing" | "literal")
                || (style == ABSTRACT_STYLE && simple.style() == SimpleBlockStyle::Paragraph)
        }
        // What it holds is set as it is written, whichever of these it is.
        SourceBlock::RawDelimited(_) => matches!(
            style,
            "source" | "listing" | "literal" | "pass" | "stem" | "latexmath" | "asciimath"
        ),
        SourceBlock::Quote(quote) => style == quote.kind().as_str(),
        SourceBlock::CompoundDelimited(compound) => {
            let kind = match compound.context_kind() {
                CompoundDelimitedContext::Example => "example",
                CompoundDelimitedContext::Sidebar => "sidebar",
                CompoundDelimitedContext::Open if style == ABSTRACT_STYLE => ABSTRACT_STYLE,
                CompoundDelimitedContext::Open => "open",
            };
            style == kind
        }
        _ => false,
    }
}

/// Which of the lines that declare the same thing is meant.
#[derive(Clone, Copy)]
enum Which {
    /// The last, which has its say over those before it.
    Last,
    /// The one after so many others.
    After(usize),
}

/// Whether `role` means something on this block.
///
/// Only a paragraph has roles the language gives a typographic meaning;
/// anywhere else a role is a stylesheet class with no stylesheet to define it.
fn is_honoured_role(block: &SourceBlock<'_>, role: &str) -> bool {
    matches!(block, SourceBlock::Simple(simple) if simple.style() == SimpleBlockStyle::Paragraph)
        && (role == LEAD_ROLE || Alignment::from_role(role).is_some())
}

/// Whether what `option` asks of this block is done.
///
/// `autofit` is, on a block whose text is kept as written. So is `hardbreaks`,
/// by the parser, but only on a block whose own text the attribute list
/// governs: a paragraph, or one an attribute list turned into an admonition,
/// a quote or a verse. On a container, a list or a `NOTE:` paragraph the
/// parser leaves the line endings alone, so there it is reported.
fn is_applied_option(block: &SourceBlock<'_>, option: &str) -> bool {
    let styled = || {
        block
            .attrlist()
            .is_some_and(|attrlist| attrlist.block_style().is_some())
    };

    match option {
        AUTOFIT_OPTION => match block {
            SourceBlock::Simple(simple) => simple.style() != SimpleBlockStyle::Paragraph,
            SourceBlock::RawDelimited(_) => true,
            _ => false,
        },
        HARD_BREAKS_OPTION => match block {
            SourceBlock::Simple(simple) => simple.style() == SimpleBlockStyle::Paragraph,
            SourceBlock::Admonition(admonition) => admonition.content().is_some() && styled(),
            SourceBlock::Quote(quote) => quote.content().is_some() && styled(),
            _ => false,
        },
        _ => false,
    }
}

/// Names a block the way an author would recognise it.
fn describe(block: &SourceBlock<'_>) -> String {
    match block {
        SourceBlock::Simple(_) => "paragraph",
        SourceBlock::Media(_) => "image, video or audio block",
        SourceBlock::Section(_) => "section",
        SourceBlock::List(_) => "list",
        SourceBlock::ListItem(_) => "list item",
        SourceBlock::RawDelimited(_) => "literal, listing or passthrough block",
        SourceBlock::CompoundDelimited(_) => "example, sidebar or open block",
        SourceBlock::Break(_) => "thematic or page break",
        SourceBlock::Admonition(_) => "admonition",
        SourceBlock::Quote(_) => "quote block",
        SourceBlock::Table(_) => "table",
        SourceBlock::Toc(_) => CONTENTS,
        SourceBlock::Preamble(_) => "preamble",
        SourceBlock::DocumentAttribute(_) => "document attribute",
        _ => "block",
    }
    .to_owned()
}

/// Converts a source span into a location.
fn location_of(span: Span<'_>) -> SourceLocation {
    SourceLocation::new(
        u32::try_from(span.line()).unwrap_or(1),
        u32::try_from(span.col()).unwrap_or(1),
    )
}

/// Brings a heading level into the range the model allows.
///
/// The parser reports the level the source asked for; the model permits 1 to 6.
/// Clamping keeps a too-deep heading visible as a heading rather than dropping
/// it, which is the lesser distortion.
#[allow(
    clippy::expect_used,
    reason = "the value is clamped into the accepted range on the line above, so \
              construction cannot fail"
)]
fn clamp_level(level: usize) -> HeadingLevel {
    let clamped = level.clamp(
        usize::from(HeadingLevel::MIN),
        usize::from(HeadingLevel::MAX),
    );

    HeadingLevel::new(u8::try_from(clamped).unwrap_or(HeadingLevel::MIN))
        .expect("a clamped level is within the accepted range")
}

/// Brings a depth into the range a table of contents can have.
fn clamp_depth(depth: i64) -> ContentsDepth {
    let clamped = u8::try_from(depth)
        .unwrap_or(ContentsDepth::MAX)
        .min(ContentsDepth::MAX);

    ContentsDepth::new(clamped).unwrap_or(ContentsDepth::DEEPEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_operation_that_returns_is_passed_through() {
        assert_eq!(contain("doc.adoc", || 7).ok(), Some(7));
    }

    #[test]
    fn a_panic_is_contained_as_a_refusal_naming_the_document() {
        let error = contain("chapter.adoc", || -> u8 { panic!("a defect upstream") })
            .expect_err("a panic must come back as an error");

        let DomainError::ParseFailed { path, location, .. } = &error else {
            panic!("expected a parse failure, got {error:?}");
        };
        assert_eq!(path, "chapter.adoc");
        assert_eq!(*location, SourceLocation::START);
    }

    #[test]
    fn a_contained_panic_is_distinguishable_from_a_syntax_error() {
        let message = contain("chapter.adoc", || -> u8 { panic!("a defect upstream") })
            .expect_err("refused")
            .to_string();

        assert!(
            message.contains("chapter.adoc"),
            "the error must name the document, got: {message}"
        );
        assert!(
            message.contains("asciidoc-parser"),
            "the message must say what failed, got: {message}"
        );
        assert!(
            message.contains("panicked"),
            "the message must say how it failed, got: {message}"
        );
        assert!(
            message.contains("not an error in the document"),
            "the message must not blame the author, got: {message}"
        );
    }
}
