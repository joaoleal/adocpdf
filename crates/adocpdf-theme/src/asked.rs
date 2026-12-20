//! What a document asks of its page, beside what its theme says.

use adocpdf_core::theme::Theme;
use adocpdf_domain::error::DomainError;
use adocpdf_domain::limits::ThemeLimits;
use adocpdf_domain::ports::{Asked, SkippedConstruct, ThemeRequest};

use crate::model::{self, Page};
use crate::page::{Layout, written, written_margins};
use crate::reader::{Reader, alignment_named};
use crate::settings::Settings;
use crate::{invalid, report};

/// The theme `settings` make, called `name`, with the page `request` asks
/// for, and what was asked for in vain: by the document, and by an author's
/// theme file.
///
/// # Errors
///
/// Returns [`DomainError::InvalidTheme`] when the theme itself is unusable.
pub(crate) fn theme(
    settings: &Settings,
    name: &str,
    request: &ThemeRequest,
    limits: &ThemeLimits,
) -> Result<(Theme, Vec<SkippedConstruct>), DomainError> {
    let language = request.language.as_ref().map(|asked| asked.value.as_str());
    let reader = Reader::new(settings).within(limits).speaking(language);
    let plain = model::theme(&reader, &Page::default()).map_err(|error| invalid(name, &error))?;

    let (page, mut refused) = read(request);
    let theme = if page == Page::default() {
        plain
    } else {
        match model::theme(&reader, &page) {
            Ok(theme) => theme,
            // Each value means something and together they leave nothing to
            // print on. No one of them is to blame, so the theme keeps its page.
            Err(error) => {
                let reason = error.to_string();
                let understood = [
                    (SIZE, &request.page_size, page.size.is_some()),
                    (LAYOUT, &request.page_layout, page.layout.is_some()),
                    (MARGIN, &request.page_margin, page.margins.is_some()),
                ];
                for (name, asked, _) in understood.into_iter().filter(|(.., read)| *read) {
                    refused.extend(asked.iter().map(|asked| refusal(name, asked, &reason)));
                }
                let page = Page {
                    alignment: page.alignment,
                    ..Page::default()
                };
                model::theme(&reader, &page).map_err(|error| invalid(name, &error))?
            }
        }
    };
    let (meaningless, asked) = reader.finish();
    refused.extend(report::of(
        settings,
        &meaningless,
        &asked,
        limits.expression,
    ));
    Ok((theme, refused))
}

const SIZE: &str = "pdf-page-size";
const LAYOUT: &str = "pdf-page-layout";
const MARGIN: &str = "pdf-page-margin";
const ALIGNMENT: &str = "text-align";

/// What each attribute expects.
fn reason_for(name: &str) -> &'static str {
    match name {
        SIZE => "expected the name of a size, or a width and a height",
        LAYOUT => "expected portrait or landscape",
        MARGIN => "expected one to four lengths",
        _ => "expected left, center, right or justify",
    }
}

/// Checks every value. One that means nothing is left out of the page and
/// named.
fn read(request: &ThemeRequest) -> (Page, Vec<SkippedConstruct>) {
    let mut refused = Vec::new();
    let page = Page {
        size: checked(SIZE, request.page_size.as_ref(), written, &mut refused),
        layout: checked(
            LAYOUT,
            request.page_layout.as_ref(),
            Layout::named,
            &mut refused,
        ),
        margins: checked(
            MARGIN,
            request.page_margin.as_ref(),
            written_margins,
            &mut refused,
        ),
        alignment: checked(
            ALIGNMENT,
            request.text_alignment.as_ref(),
            alignment_named,
            &mut refused,
        ),
    };
    (page, refused)
}

fn checked<T>(
    name: &str,
    asked: Option<&Asked>,
    read: impl Fn(&str) -> Option<T>,
    refused: &mut Vec<SkippedConstruct>,
) -> Option<T> {
    let asked = asked?;
    let value = read(&asked.value);
    if value.is_none() {
        refused.push(refusal(name, asked, reason_for(name)));
    }
    value
}

fn refusal(name: &str, asked: &Asked, reason: &str) -> SkippedConstruct {
    SkippedConstruct::in_document(
        format!("attribute {name:?} with value {:?} ({reason})", asked.value),
        asked.location,
    )
}

#[cfg(test)]
mod tests {
    use adocpdf_core::presentation::Alignment;
    use adocpdf_domain::error::SourceLocation;

    use super::*;

    fn asked(line: u32, value: &str) -> Asked {
        Asked {
            value: value.to_owned(),
            location: SourceLocation::new(line, 1),
        }
    }

    fn set(request: &ThemeRequest) -> (Theme, Vec<SkippedConstruct>) {
        let settings = crate::library::settings(crate::DEFAULT).unwrap();
        theme(&settings, crate::DEFAULT, request, &ThemeLimits::default()).unwrap()
    }

    fn size(theme: &Theme) -> (f64, f64) {
        let geometry = theme.geometry();
        (geometry.width().points(), geometry.height().points())
    }

    #[test]
    fn a_document_can_have_a_letter_page_on_its_side() {
        let (theme, refused) = set(&ThemeRequest {
            page_size: Some(asked(2, "Letter")),
            page_layout: Some(asked(3, "landscape")),
            ..ThemeRequest::default()
        });
        assert_eq!(size(&theme), (792.0, 612.0));
        assert_eq!(refused, []);
    }

    #[test]
    fn a_document_can_have_margins_and_an_alignment_of_its_own() {
        let (theme, refused) = set(&ThemeRequest {
            page_margin: Some(asked(2, "[1in, 0.5in]")),
            text_alignment: Some(asked(3, "left")),
            ..ThemeRequest::default()
        });
        let margins = theme.geometry().margins();
        assert!((margins.top.points() - 72.0).abs() < 1e-9);
        assert!((margins.left.points() - 36.0).abs() < 1e-9);
        assert_eq!(theme.typography().alignment, Alignment::Left);
        assert_eq!(refused, []);
    }

    #[test]
    fn a_value_that_means_nothing_is_named_and_the_theme_keeps_its_own() {
        let (theme, refused) = set(&ThemeRequest {
            page_size: Some(asked(2, "Folio9")),
            page_layout: Some(asked(3, "sideways")),
            page_margin: Some(asked(4, "wide")),
            text_alignment: Some(asked(5, "")),
            ..ThemeRequest::default()
        });
        assert_eq!(theme, set(&ThemeRequest::default()).0);
        let named: Vec<_> = refused
            .iter()
            .map(|skip| (skip.location.line, skip.construct.as_str()))
            .collect();
        assert_eq!(
            named,
            [
                (
                    2,
                    "attribute \"pdf-page-size\" with value \"Folio9\" \
                     (expected the name of a size, or a width and a height)"
                ),
                (
                    3,
                    "attribute \"pdf-page-layout\" with value \"sideways\" \
                     (expected portrait or landscape)"
                ),
                (
                    4,
                    "attribute \"pdf-page-margin\" with value \"wide\" \
                     (expected one to four lengths)"
                ),
                (
                    5,
                    "attribute \"text-align\" with value \"\" \
                     (expected left, center, right or justify)"
                ),
            ]
        );
    }

    #[test]
    fn margins_wider_than_the_page_are_named_and_the_theme_keeps_its_own() {
        let (theme, refused) = set(&ThemeRequest {
            page_size: Some(asked(2, "A10")),
            page_layout: Some(asked(3, "sideways")),
            page_margin: Some(asked(4, "2in")),
            text_alignment: Some(asked(5, "center")),
            ..ThemeRequest::default()
        });
        assert_eq!(size(&theme), (595.28, 841.89));
        assert_eq!(theme.typography().alignment, Alignment::Center);
        let mut lines: Vec<_> = refused.iter().map(|skip| skip.location.line).collect();
        lines.sort_unstable();
        assert_eq!(lines, [2, 3, 4], "each once: {refused:?}");
    }
}
