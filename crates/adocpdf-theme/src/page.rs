//! The pages a theme or a document can name, and how either gives a size.

use adocpdf_core::geometry::Margins;
use adocpdf_core::length::Length;
use adocpdf_core::style::Distance;

use crate::arithmetic::points;

/// Every size with a name: its width and height in points.
const SIZES: [(&str, f64, f64); 50] = [
    ("4A0", 4767.87, 6740.79),
    ("2A0", 3370.39, 4767.87),
    ("A0", 2383.94, 3370.39),
    ("A1", 1683.78, 2383.94),
    ("A2", 1190.55, 1683.78),
    ("A3", 841.89, 1190.55),
    ("A4", 595.28, 841.89),
    ("A5", 419.53, 595.28),
    ("A6", 297.64, 419.53),
    ("A7", 209.76, 297.64),
    ("A8", 147.4, 209.76),
    ("A9", 104.88, 147.4),
    ("A10", 73.7, 104.88),
    ("B0", 2834.65, 4008.19),
    ("B1", 2004.09, 2834.65),
    ("B2", 1417.32, 2004.09),
    ("B3", 1000.63, 1417.32),
    ("B4", 708.66, 1000.63),
    ("B5", 498.9, 708.66),
    ("B6", 354.33, 498.9),
    ("B7", 249.45, 354.33),
    ("B8", 175.75, 249.45),
    ("B9", 124.72, 175.75),
    ("B10", 87.87, 124.72),
    ("C0", 2599.37, 3676.54),
    ("C1", 1836.85, 2599.37),
    ("C2", 1298.27, 1836.85),
    ("C3", 918.43, 1298.27),
    ("C4", 649.13, 918.43),
    ("C5", 459.21, 649.13),
    ("C6", 323.15, 459.21),
    ("C7", 229.61, 323.15),
    ("C8", 161.57, 229.61),
    ("C9", 113.39, 161.57),
    ("C10", 79.37, 113.39),
    ("RA0", 2437.8, 3458.27),
    ("RA1", 1729.13, 2437.8),
    ("RA2", 1218.9, 1729.13),
    ("RA3", 864.57, 1218.9),
    ("RA4", 609.45, 864.57),
    ("SRA0", 2551.18, 3628.35),
    ("SRA1", 1814.17, 2551.18),
    ("SRA2", 1275.59, 1814.17),
    ("SRA3", 907.09, 1275.59),
    ("SRA4", 637.8, 907.09),
    ("EXECUTIVE", 521.86, 756.0),
    ("FOLIO", 612.0, 936.0),
    ("LEGAL", 612.0, 1008.0),
    ("LETTER", 612.0, 792.0),
    ("TABLOID", 792.0, 1224.0),
];

/// Which way up a page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
    /// As its size is given.
    Portrait,
    /// With its width and height changed over.
    Landscape,
}

impl Layout {
    /// The layout called `name`.
    pub(crate) fn named(name: &str) -> Option<Self> {
        match name {
            "portrait" => Some(Self::Portrait),
            "landscape" => Some(Self::Landscape),
            _ => None,
        }
    }
}

/// The width and height of the page called `name`, in capitals or not.
pub(crate) fn named(name: &str) -> Option<(Length, Length)> {
    SIZES
        .iter()
        .find(|(size, ..)| size.eq_ignore_ascii_case(name))
        .and_then(|(_, width, height)| lengths(*width, *height))
}

/// The page that is as wide and as tall as two numbers of points say.
pub(crate) fn lengths(width: f64, height: f64) -> Option<(Length, Length)> {
    Some((
        Length::from_points(width).ok()?,
        Length::from_points(height).ok()?,
    ))
}

/// The page a document's `pdf-page-size` asks for: a name, `8in x 10in`, or
/// `[8in, 10in]`.
pub(crate) fn written(text: &str) -> Option<(Length, Length)> {
    let text = text.trim();
    if let Some(size) = named(text) {
        return Some(size);
    }
    let (width, height) = text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .map_or_else(|| text.split_once('x'), |inner| inner.split_once(','))?;
    lengths(points(width)?, points(height)?)
}

/// The margins a document's `pdf-page-margin` asks for: one length, or up to
/// four in square brackets, from the top and clockwise.
pub(crate) fn written_margins(text: &str) -> Option<Margins> {
    let text = text.trim();
    let sides: Vec<f64> = match text
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    {
        Some(inner) => inner.split(',').map(points).collect::<Option<_>>()?,
        None => vec![points(text)?],
    };
    margins(&sides)
}

/// Margins from one to four numbers of points, as a padding is given: what is
/// left out is the same as on the other side.
pub(crate) fn margins(sides: &[f64]) -> Option<Margins> {
    let [top, right, bottom, left] = four(sides)?;
    let side = |points: f64| {
        Distance::from_points(points)
            .ok()
            .filter(|side| side.points() >= 0.0)
    };
    Some(Margins {
        top: side(top)?,
        right: side(right)?,
        bottom: side(bottom)?,
        left: side(left)?,
    })
}

/// Four sides from one to four of them, from the top and clockwise.
pub(crate) fn four<T: Copy>(sides: &[T]) -> Option<[T; 4]> {
    match *sides {
        [all] => Some([all; 4]),
        [ends, sides] => Some([ends, sides, ends, sides]),
        [top, sides, bottom] => Some([top, sides, bottom, sides]),
        [top, right, bottom, left, ..] => Some([top, right, bottom, left]),
        [] => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn size(text: &str) -> Option<(f64, f64)> {
        written(text).map(|(width, height)| (width.points(), height.points()))
    }

    #[test]
    fn a_page_can_be_named_or_measured() {
        assert_eq!(size("Letter"), Some((612.0, 792.0)));
        assert_eq!(size("a4"), Some((595.28, 841.89)));
        assert_eq!(size("[8in, 10in]"), Some((576.0, 720.0)));
        assert_eq!(size("8in x 10in"), Some((576.0, 720.0)));
        assert_eq!(size("576x720"), Some((576.0, 720.0)));
    }

    #[test]
    fn what_is_no_page_is_none() {
        for text in ["", "Folio9", "[8in]", "[8in, wide]", "0 x 10", "-1 x 5"] {
            assert_eq!(written(text), None, "{text}");
        }
    }

    #[test]
    fn margins_are_given_for_one_to_four_sides() {
        let sides = |text: &str| {
            written_margins(text).map(|margins| {
                [margins.top, margins.right, margins.bottom, margins.left].map(Distance::points)
            })
        };
        assert_eq!(sides("1in"), Some([72.0; 4]));
        assert_eq!(sides("[10, 20]"), Some([10.0, 20.0, 10.0, 20.0]));
        assert_eq!(sides("[1, 2, 3]"), Some([1.0, 2.0, 3.0, 2.0]));
        assert_eq!(sides("[1, 2, 3, 4]"), Some([1.0, 2.0, 3.0, 4.0]));
        assert_eq!(sides("0"), Some([0.0; 4]));
        for text in ["", "[]", "wide", "[1, x]", "-5"] {
            assert_eq!(sides(text), None, "{text}");
        }
    }
}
