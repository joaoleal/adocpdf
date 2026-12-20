//! Entities, value objects, ports and use cases.
//!
//! This layer states the business rules of rendering an AsciiDoc document, and
//! the traits ([ports]) through which it reaches the outside world. It must
//! never name Typst, the AsciiDoc parser, the filesystem, or a delivery
//! mechanism — those are implementation choices that live in the outer rings.
//!
//! [ports]: https://en.wikipedia.org/wiki/Hexagonal_architecture_(software)
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod document_plan;
pub mod error;
pub mod limits;
pub mod ports;
pub mod render_document;
pub mod sandbox;
pub mod supplied_fonts;
pub mod theme_files;

pub use document_plan::{LayoutPlan, PlanItem, plan_document};
pub use error::{DomainError, SourceLocation};
pub use limits::{DocumentLimits, Limits, RenderLimits, ThemeLimits};
pub use ports::{
    Asked, Clock, Date, DocumentParser, DocumentRenderer, InvalidDate, LoadedThemes, NoThemeFiles,
    ParseOutcome, Rendered, SkippedConstruct, SourceStore, ThemeFiles, ThemeRepository,
    ThemeRequest,
};
pub use render_document::{RenderDocument, RenderReport, RenderRequest};
pub use sandbox::{PathResolver, ProjectRoot, ResolutionError, SandboxedPath};
pub use supplied_fonts::{STAND_IN_FACES, SuppliedFonts, UnknownFace};
pub use theme_files::ConfinedThemeFiles;
