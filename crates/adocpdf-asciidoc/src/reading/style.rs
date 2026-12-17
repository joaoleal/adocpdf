//! What the style of a block makes of it.

use super::line::Holds;

/// The styles that make a note of a paragraph.
pub(super) const ADMONITIONS: [&str; 5] = ["NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"];

/// What a delimited block holds that begins with `line` and has this style.
pub(super) fn holds_with(holds: Holds, line: &str, style: Option<&str>) -> Holds {
    match style {
        Some("verse") if line == "--" || line.starts_with('_') => Holds::Lines,
        Some("comment" | "literal" | "listing" | "pass" | "source") if line == "--" => Holds::Lines,
        _ => holds,
    }
}

/// Whether the style makes code or verse of a paragraph, whatever is in it.
pub(super) fn is_code_style(style: &str) -> bool {
    matches!(
        style,
        "comment" | "literal" | "listing" | "source" | "verse"
    )
}

/// Whether the style makes another block of a paragraph, which Asciidoctor then
/// reads to its end without looking for items.
pub(super) fn holds_items_as_text(style: &str) -> bool {
    style != "normal" && is_paragraph_style(style)
}

/// Whether it does, and the paragraph's text is text in it.
pub(super) fn makes_another_of_text(style: &str) -> bool {
    style != "pass" && holds_items_as_text(style)
}

/// Whether the style makes something else of an indented paragraph.
pub(super) fn is_paragraph_style(style: &str) -> bool {
    matches!(
        style,
        "example" | "normal" | "open" | "pass" | "quote" | "sidebar" | "abstract" | "partintro"
    ) || ADMONITIONS.contains(&style)
}
