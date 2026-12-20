//! The innermost ring of `adocpdf`: the document and theme model.
//!
//! This crate has no dependencies, not even on the rest of the workspace. Every
//! other layer may depend inward on it; it depends on nothing. Anything that
//! needs to name a file, a clock, a parser or a layout engine belongs further
//! out.
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing
    )
)]

pub mod block_look;
pub mod document;
pub mod fonts;
pub mod geometry;
pub mod header;
pub mod length;
pub mod look;
pub mod numbering;
pub mod presentation;
pub mod settings;
pub mod style;
pub mod theme;
pub mod title;
mod title_case;
pub mod typography;

pub use document::{
    Admonition, AdmonitionKind, Block, BreakKind, Container, ContainerKind, ContentsDepth, Doctype,
    Document, HeadingLevel, InlineNode, InlineStyle, InlineText, InvalidContentsDepth,
    InvalidHeadingLevel, List, ListItem, ListKind, Paragraph, Part, Quotation, QuotationKind,
    Section, TableOfContents, Verbatim, VerbatimKind,
};
pub use fonts::{FontCatalog, FontData, FontFace};
pub use geometry::{InvalidPageGeometry, Margins, PageGeometry};
pub use header::{Author, Revision};
pub use length::{InvalidLength, Length};
pub use look::{HeadingRank, Look};
pub use numbering::{InvalidPartNumber, InvalidSectionNumber, PartNumber, SectionNumber};
pub use presentation::{
    Alignment, InvalidListStart, LEAD_ROLE, ListForm, ListMarker, ListPresentation, ListStart,
    ParagraphPresentation,
};
pub use settings::{
    AuthorTemplate, Contact, DocumentSettings, InvalidSetting, Setting, StartAt, TitlePage,
};
pub use style::{Color, Distance, Factor, FontStyle, TextChange, TextStyle};
pub use theme::{InvalidThemeId, Theme, ThemeId, ThemeSet, ThemeTransition, plain_theme};
pub use title::Title;
pub use typography::{
    Avoidance, FontFamily, InvalidAvoidance, InvalidFontFamily, InvalidLanguageTag, LanguageTag,
    Typography,
};
