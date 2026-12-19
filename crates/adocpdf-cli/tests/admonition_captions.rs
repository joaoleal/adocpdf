//! What an admonition is labelled with: its caption, in the case the theme
//! asks for. Each expectation was read from Asciidoctor PDF 2.3.24.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use adocpdf_asciidoc::parser::AsciidocParser;
use adocpdf_domain::ports::{Date, DocumentParser};

/// A note, a tip after the document names its caption, a note with a caption
/// of its own, and a caution whose caption has markup characters.
const CAPTIONS: &str = "= Captions\n\nNOTE: One.\n\n:tip-caption: Hinweis\n\nTIP: Two.\n\n\
                        [NOTE,caption=Eigen]\nThree.\n\n\
                        :caution-caption: *Bold* & <x>\n\nCAUTION: Four.\n\nWARNING: Five.\n";

/// The text of the first page.
fn text(pages: &[layout::Page]) -> String {
    pages[0].line_texts().join("\n")
}

#[test]
fn a_theme_that_changes_no_case_prints_each_caption_as_written() {
    let themes = layout::changed(|look| look.admonition.label.letter_case = Some(None));

    let text = text(&layout::render_with(CAPTIONS, &themes));

    for label in ["Note", "Hinweis", "Eigen", "*Bold* & <x>", "Warning"] {
        assert!(text.contains(label), "{label:?} in {text}");
    }
    assert!(!text.contains("NOTE"), "{text}");
}

#[test]
fn the_default_theme_prints_each_caption_in_capitals() {
    let text = text(&layout::render(CAPTIONS));

    // Not `<x>`: the reference's capitals skip what is between angle
    // brackets, as if it were a tag, and ours do not.
    for label in ["NOTE", "HINWEIS", "EIGEN", "*BOLD* & ", "WARNING"] {
        assert!(text.contains(label), "{label:?} in {text}");
    }
}

#[test]
fn a_caption_is_not_reported_as_an_attribute_nothing_acts_on() {
    let outcome = AsciidocParser
        .parse(
            CAPTIONS,
            "captions.adoc",
            Date::new(2026, 8, 22).unwrap(),
            &adocpdf_domain::limits::DocumentLimits::default(),
        )
        .unwrap();

    assert!(
        outcome
            .skipped
            .iter()
            .all(|skipped| !skipped.construct.contains("caption")),
        "{:?}",
        outcome.skipped
    );
}

#[test]
fn a_caption_is_text_and_never_markup() {
    // The reference prints `AB` for the first and `*BOLD* & <x>` for the
    // second; both are put to the user in asciidoctor-pdf-differences.md.
    let text = text(&layout::render(
        "= T\n\n[NOTE,caption=a <x> b]\nOne.\n\n:caution-caption: *Bold* & <x>\n\nCAUTION: Two.\n",
    ));

    for label in ["A <X> B", "*BOLD* & <X>"] {
        assert!(text.contains(label), "{label:?} in {text}");
    }
}

#[test]
fn an_unset_caption_attribute_leaves_the_default_caption() {
    // The reference stops on this source; see asciidoctor-pdf-differences.md.
    let text = text(&layout::render(
        "= T\n:warning-caption!:\n\nWARNING: One.\n",
    ));

    assert!(text.contains("WARNING"), "{text}");
}

#[test]
fn a_capitalised_caption_begins_with_the_title_case_of_its_letter() {
    let themes = layout::changed(|look| {
        look.admonition.label.letter_case = Some(Some(adocpdf_core::style::LetterCase::Capitalize));
    });

    let text = text(&layout::render_with(
        "= T\n\n[NOTE,caption=ǆungla]\nOne.\n\n[TIP,caption=\"ᲐA\"]\nTwo.\n",
        &themes,
    ));

    // `Ǆungla` were it upper case, as Ruby's `capitalize` does not.
    assert!(text.contains("ǅungla"), "{text}");
    // Mkhedruli, as the reference prints it, and not the Mtavruli capital.
    assert!(text.contains("აa"), "{text}");
}
