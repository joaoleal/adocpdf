//! What the tests of this crate set their documents in.

use adocpdf_core::fonts::{FontCatalog, FontData, FontFace};
use adocpdf_core::length::Length;
use adocpdf_core::look::{HeadingLook, Headings, Look};
use adocpdf_core::style::{Color, Distance, FontStyle, InlineLook, Size, TextChange, TextStyle};
use adocpdf_core::theme::{Theme, ThemeSet, plain_theme};
use adocpdf_core::typography::{FontFamily, Typography};

use crate::fonts::{LAST_RESORT, LAST_RESORT_FAMILY};

/// The family of code in these themes.
pub(crate) const CODE: &str = "Test Code";

pub(crate) fn family(name: &str) -> FontFamily {
    FontFamily::new(name).unwrap()
}

/// The one face this crate holds, for both families and in every style.
pub(crate) fn fonts() -> FontCatalog {
    let face = FontFace {
        file: "DejaVuSans.ttf".to_owned(),
        data: FontData::new(LAST_RESORT),
    };
    let mut fonts = FontCatalog::new();
    for name in [LAST_RESORT_FAMILY, CODE] {
        for style in FontStyle::ALL {
            fonts = fonts.with_face(family(name), style, face.clone());
        }
    }
    fonts
}

/// A theme with a size for every heading, and code in a family of its own.
pub(crate) fn theme() -> Theme {
    let plain = plain_theme();
    let typography = Typography::new(TextStyle {
        family: family(LAST_RESORT_FAMILY),
        ..plain.typography().text.clone()
    });
    let sizes = [30.0, 24.0, 20.0, 16.0, 14.0, 13.0];
    let look = Look {
        headings: Headings::new(
            sizes.map(|points| HeadingLook {
                text: TextChange {
                    size: Some(Size::Fixed(Length::from_points(points).unwrap())),
                    style: Some(FontStyle::Bold),
                    ..TextChange::default()
                },
                ..HeadingLook::default()
            }),
            Distance::ZERO,
        ),
        codespan: InlineLook {
            text: TextChange {
                family: Some(family(CODE)),
                ..TextChange::default()
            },
            ..InlineLook::default()
        },
        mark: InlineLook {
            background: Some(Color::rgb(0xFF, 0xFF, 0)),
            ..InlineLook::default()
        },
        ..Look::default()
    };
    Theme::new(*plain.geometry(), typography).with_look(look)
}

pub(crate) fn themes() -> ThemeSet {
    ThemeSet::new(theme()).with_fonts(fonts())
}
