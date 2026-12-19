//! Our pages against those of Asciidoctor PDF.
//!
//! The documents under `tests/reference/` were rendered by Asciidoctor PDF, and
//! `scripts/reference/measure.sh` wrote down where it put everything: the files
//! under `tests/reference/measured/`. Here the same documents are laid out, and
//! every text, line and box has to be where it is there, to half a point, in
//! the same typeface, size and colour.
//!
//! Both programs fill each line of a paragraph in turn, so every document,
//! long paragraphs included, is compared by where each line begins and where
//! it ends: that is what shows whether a block's text is justified, and that
//! its lines hold the same words.
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod layout;

use std::fs;
use std::path::{Path, PathBuf};

use layout::{Page, Shape};

/// How far something may be from its place, in points.
const SLACK: f64 = 0.5;

/// How far a size or a thickness may be from what it should be, which is how
/// exactly the measured ones are written down.
const EXACT: f64 = 0.006;

/// How exactly a line our specification moves is as far from the one above
/// as it says, in points.
const SHIFT_SLACK: f64 = 0.02;

/// How exactly the line after a moved one is as far from it as in the
/// reference, in points. Wider than [`SHIFT_SLACK`] by what the base theme
/// already leaves between two paragraphs of Helvetica: 0.02 or 0.03 points
/// less than the reference, moved line or not.
const AFTER_SHIFT_SLACK: f64 = 0.04;

/// Where the text of a page ends and its running content begins, for every
/// theme in the corpus, in points from the top. A moved line moves nothing
/// below it.
const BODY_BOTTOM: f64 = 800.0;

/// The lines our specification places lower than the reference, and by how
/// much: the document, the text the line begins with, and the points. The
/// first line of a paragraph is as far below the one above as its tallest
/// run reaches, line gap included, where the reference takes the tallest
/// ascender alone; under the base theme bold Helvetica reaches 0.40 points
/// higher than regular with its line gap, and the two share an ascender.
/// Each such line, told by its face and its first words, is compared as
/// that much further from the line above it,
/// to [`SHIFT_SLACK`], the line after it as far from it as in the
/// reference, and everything below it on its page as that much lower.
const SHIFTED: [(&str, &str, &str, f64); 4] = [
    (
        "stand-ins",
        "Helvetica-Bold",
        "AVAVAVAVAVAVAVAVAVAV ToToToToToTo",
        0.40,
    ),
    (
        "stand-ins",
        "Helvetica-BoldOblique",
        "AVAVAVAVAVAVAVAVAVAV ToToToToToTo",
        0.40,
    ),
    (
        "stand-ins",
        "Helvetica-Bold",
        "\u{af}\u{af}\u{af}\u{af}\u{af}",
        0.40,
    ),
    (
        "stand-ins",
        "Helvetica-Bold",
        "Bold Helvetica over several lines",
        0.40,
    ),
];

/// The runs whose text holds a pair that Noto kerns in the second subtable
/// of its `kern` table, which the reference does not read (see "A pair the
/// reference does not kern" in `docs/asciidoctor-pdf-differences.md`): the
/// document, the run's text, and how much narrower the font's kerning makes
/// it, in points. Each such run is compared as exactly that much narrower,
/// about its middle, since every one of them is centred.
const KERNED: [(&str, &str, f64); 1] = [(
    "page-attributes",
    "A Page of the Document\u{2019}s Own",
    // `’s`, kerned by -102 of Noto Serif Bold's 2,048 units, at 27 points.
    -102.0 / 2048.0 * 27.0,
)];

/// `piece` as ours sets it, if it is one of [`KERNED`].
fn kerned(name: &str, mut piece: Piece) -> Piece {
    for (document, text, by) in KERNED {
        if document == name && piece.text == text {
            piece.x -= by / 2.0;
            piece.right += by / 2.0;
            piece.inked += by / 2.0;
        }
    }
    piece
}

/// The fonts every PDF reader has, which the reference names and does not
/// embed, and the stand-ins we embed in their place.
const STAND_INS: [(&str, &str); 12] = [
    ("Helvetica", "AdocpdfSans-Regular"),
    ("Helvetica-Bold", "AdocpdfSans-Bold"),
    ("Helvetica-Oblique", "AdocpdfSans-Italic"),
    ("Helvetica-BoldOblique", "AdocpdfSans-BoldItalic"),
    ("Times-Roman", "AdocpdfSerif-Regular"),
    ("Times-Bold", "AdocpdfSerif-Bold"),
    ("Times-Italic", "AdocpdfSerif-Italic"),
    ("Times-BoldItalic", "AdocpdfSerif-BoldItalic"),
    ("Courier", "AdocpdfMono-Regular"),
    ("Courier-Bold", "AdocpdfMono-Bold"),
    ("Courier-Oblique", "AdocpdfMono-Italic"),
    ("Courier-BoldOblique", "AdocpdfMono-BoldItalic"),
];

/// The face we should have where the reference has `face`.
fn ours(face: &str) -> String {
    STAND_INS
        .iter()
        .find(|(adobe, _)| *adobe == face)
        .map_or(face, |(_, stand_in)| stand_in)
        .to_owned()
}

/// A text on one line, all of it in one face, size and colour.
#[derive(Debug, Clone)]
struct Piece {
    page: usize,
    x: f64,
    y: f64,
    right: f64,
    /// Where its last character that is not a space ends. The reference has no
    /// spaces at the end of a line, and we do.
    inked: f64,
    size: f64,
    face: String,
    color: String,
    text: String,
}

impl Piece {
    /// Where it ends, as the reference has it.
    const fn end(&self) -> f64 {
        self.right
    }

    /// Where it ends, as `expected` ends: with a space or without.
    fn end_like(&self, expected: &Self) -> f64 {
        if expected.text.ends_with(char::is_whitespace) {
            self.right
        } else {
            self.inked
        }
    }

    /// Whether `other` goes on where this ends.
    fn goes_on_in(&self, other: &Self) -> bool {
        self.page == other.page
            && (self.y - other.y).abs() < 0.01
            && (self.size - other.size).abs() < EXACT
            && self.face == other.face
            && self.color == other.color
            && (self.right - other.x).abs() < SLACK
    }

    fn is_like(&self, other: &Self) -> bool {
        self.page == other.page
            && self.text.trim() == other.text.trim()
            && (self.x - other.x).abs() < SLACK
            && (self.y - other.y).abs() < SLACK
            && (self.end() - other.end_like(self)).abs() < 2.0 * SLACK
            && (self.size - other.size).abs() < EXACT
            && self.face == other.face
            && self.color == other.color
    }
}

/// Puts together what each program divides in its own way, and leaves out what
/// only leaves room: spaces, and the dots that lead to a page number, whose
/// count is a matter of hundredths of a point.
fn joined(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut joined: Vec<Piece> = Vec::new();
    for piece in pieces {
        match joined.last_mut() {
            Some(last) if last.goes_on_in(&piece) => {
                last.text.push_str(&piece.text);
                last.right = piece.right;
                last.inked = piece.inked;
            }
            _ => joined.push(piece),
        }
    }
    joined.retain(|piece| !piece.text.trim_matches([' ', '.', '\u{a0}']).is_empty());
    joined
}

fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/reference")
}

/// How wide an area may be that is drawn in place of a line.
const THIN: f64 = 5.0;

/// `shape`, or the upright line it stands for: the engine fills the area of a
/// border that only one side has, where the reference draws a line.
fn as_a_line(shape: Shape) -> Shape {
    let [left, top, width, height] = shape.place;
    if shape.stroke.is_some() || width <= 0.0 || width >= THIN || height <= width {
        return shape;
    }
    Shape {
        place: [left + width / 2.0, top, 0.0, height],
        stroke: Some(width),
        ..shape
    }
}

/// The text at the end of `line`, which is in quotes. The reference makes the
/// spaces that indent a line of code ones that cannot break, and ours does
/// not, so a no-break space is read as a space on both sides; that one is
/// kept where the source has it is `no_break_spaces_are_not_collapsed`.
fn written_text(line: &str) -> String {
    let (_, text) = line.split_once('"').expect("a text");
    text.strip_suffix('"')
        .expect("its end")
        .replace(r#"\""#, "\"")
        .replace('\u{a0}', " ")
}

/// What the reference has, from the file of that name.
fn expected(name: &str) -> (Vec<Piece>, Vec<(usize, Shape)>) {
    let path = corpus().join("measured").join(format!("{name}.txt"));
    let written = fs::read_to_string(&path).expect("every document has been measured");
    let (mut pieces, mut shapes) = (Vec::new(), Vec::new());
    for line in written.lines() {
        let words: Vec<&str> = line.split(' ').collect();
        let number = |index: usize| words[index].parse::<f64>().expect("a number");
        let page = words[1].parse().expect("a page");
        match words[0] {
            "text" => pieces.push(Piece {
                page,
                x: number(2),
                y: number(3),
                right: number(2) + number(4),
                inked: number(2) + number(4),
                size: number(5),
                face: ours(words[6]),
                color: words[7].to_owned(),
                text: written_text(line),
            }),
            "shape" => shapes.push((
                page,
                Shape {
                    place: [number(2), number(3), number(4), number(5)],
                    color: words[7].to_owned(),
                    stroke: (words[6] == "stroke").then(|| number(8)),
                    dashed: words.last() == Some(&"dashed"),
                },
            )),
            other => panic!("{name}: what is {other:?}?"),
        }
    }
    (joined(pieces), shapes)
}

/// What we have.
fn found(pages: &[Page]) -> (Vec<Piece>, Vec<(usize, Shape)>) {
    let (mut pieces, mut shapes) = (Vec::new(), Vec::new());
    for (index, page) in pages.iter().enumerate() {
        pieces.extend(page.runs.iter().chain(&page.footer).map(|run| Piece {
            page: index + 1,
            x: run.x,
            y: run.y,
            right: run.right(),
            inked: run.x + run.inked,
            size: run.size,
            face: run.face.clone(),
            color: run.color.clone(),
            text: run.text.replace('\u{a0}', " "),
        }));
        shapes.extend(
            page.shapes
                .iter()
                .map(|shape| (index + 1, as_a_line(shape.clone()))),
        );
    }
    (joined(pieces), shapes)
}

fn pages(name: &str) -> Vec<Page> {
    let source = fs::read_to_string(corpus().join(format!("{name}.adoc")))
        .expect("the corpus document can be read");
    layout::render(&source)
}

/// The lines of `name` our specification moves, as each is in `expected`,
/// with how far.
fn shifts(name: &str, expected: &[Piece]) -> Vec<(Piece, f64)> {
    SHIFTED
        .iter()
        .filter(|(document, ..)| *document == name)
        .map(|(_, face, start, by)| {
            let piece = expected
                .iter()
                .find(|piece| piece.face == ours(face) && piece.text.starts_with(start))
                .unwrap_or_else(|| panic!("{name} has no line in {face} that begins {start:?}"));
            (piece.clone(), *by)
        })
        .collect()
}

/// How much lower than in the reference our specification puts what is at
/// `y` on `page`.
fn lowered(shifts: &[(Piece, f64)], page: usize, y: f64) -> f64 {
    shifts
        .iter()
        .filter(|(line, _)| line.page == page && line.y - SLACK < y && y < BODY_BOTTOM)
        .map(|(_, by)| by)
        .sum()
}

/// Whether each moved line is as far from the line above it as the reference
/// puts it and the specification adds, and the line below it as far from it
/// as in the reference.
fn shifted_exactly(shifts: &[(Piece, f64)], expected: &[Piece], found: &[Piece]) -> Vec<String> {
    let line = |pieces: &[Piece], page: usize, y: f64, below: bool| -> Option<f64> {
        let ys = pieces
            .iter()
            .filter(|piece| piece.page == page && piece.y < BODY_BOTTOM)
            .map(|piece| piece.y)
            .filter(|other| {
                if below {
                    *other > y + SLACK
                } else {
                    *other < y - SLACK
                }
            });
        if below {
            ys.reduce(f64::min)
        } else {
            ys.reduce(f64::max)
        }
    };
    let placed = |piece: &Piece| {
        found
            .iter()
            .find(|other| {
                other.page == piece.page
                    && other.text.trim() == piece.text.trim()
                    && other.face == piece.face
            })
            .map(|other| other.y)
    };
    let mut wrong = Vec::new();
    for (piece, by) in shifts {
        let Some(at) = placed(piece) else {
            wrong.push(format!("moved line not found: {piece:?}"));
            continue;
        };
        for (below, more) in [(false, *by), (true, 0.0)] {
            let theirs = line(expected, piece.page, piece.y, below).map(|y| (y - piece.y).abs());
            let mine = line(found, piece.page, at, below).map(|y| (y - at).abs());
            let side = if below { "below" } else { "above" };
            if theirs.is_some() != mine.is_some() {
                wrong.push(format!("{:?}: no line {side} on one side", piece.text));
            }
            if let (Some(theirs), Some(mine)) = (theirs, mine)
                && (mine - theirs - more).abs()
                    > if below {
                        AFTER_SHIFT_SLACK
                    } else {
                        SHIFT_SLACK
                    }
            {
                wrong.push(format!(
                    "{:?}: {mine:.3} from the line {side} where {:.3} was expected",
                    piece.text,
                    theirs + more
                ));
            }
        }
    }
    wrong
}

/// Everything in which our pages are not those of the reference.
fn differences(name: &str) -> Vec<String> {
    let (expected, expected_shapes) = expected(name);
    let (mut found, mut found_shapes) = found(&pages(name));
    let shifts = shifts(name, &expected);
    let mut differences = shifted_exactly(&shifts, &expected, &found);
    differences.extend(
        KERNED
            .iter()
            .filter(|(document, text, _)| {
                *document == name && !expected.iter().any(|piece| piece.text == *text)
            })
            .map(|(_, text, _)| format!("kerned run not found: {text:?}")),
    );

    for piece in expected {
        let mut piece = kerned(name, piece);
        piece.y += lowered(&shifts, piece.page, piece.y);
        match found.iter().position(|other| piece.is_like(other)) {
            Some(index) => drop(found.remove(index)),
            None => differences.push(format!("missing {piece:?}")),
        }
    }
    differences.extend(found.iter().map(|piece| format!("ours alone {piece:?}")));

    for (page, mut shape) in expected_shapes {
        shape.place[1] += lowered(&shifts, page, shape.place[1]);
        let place = found_shapes.iter().position(|(other_page, other)| {
            let near = shape.place.iter().zip(other.place);
            *other_page == page
                && near
                    .into_iter()
                    .all(|(one, other)| (one - other).abs() < SLACK)
                && shape.color == other.color
                && shape.dashed == other.dashed
                && match (shape.stroke, other.stroke) {
                    (None, None) => true,
                    (Some(one), Some(other)) => (one - other).abs() < EXACT,
                    _ => false,
                }
        });
        match place {
            Some(index) => drop(found_shapes.remove(index)),
            None => differences.push(format!("missing on page {page} {shape:?}")),
        }
    }
    differences.extend(
        found_shapes
            .iter()
            .map(|(page, shape)| format!("ours alone on page {page} {shape:?}")),
    );
    differences
}

/// The document whose paragraphs are longer than a line.
const LONG: &str = "long-text";

#[test]
fn everything_on_the_page_is_where_the_reference_has_it() {
    let mut compared = 0;
    let mut found = Vec::new();
    for entry in fs::read_dir(corpus()).expect("the corpus exists") {
        let path = entry.expect("an entry").path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        if path.extension().is_none_or(|extension| extension != "adoc") {
            continue;
        }
        found.extend(
            differences(&name)
                .into_iter()
                .map(|difference| format!("{name}: {difference}")),
        );
        compared += 1;
    }
    assert!(found.is_empty(), "differences:\n{}", found.join("\n"));
    assert!(compared >= 23, "only {compared} documents were compared");
}

#[test]
fn the_lines_of_a_long_paragraph_begin_where_the_reference_s_do() {
    let starts = |pieces: Vec<Piece>| {
        let mut starts: Vec<(usize, f64, f64)> = Vec::new();
        for piece in pieces {
            match starts.last() {
                Some((page, _, y)) if *page == piece.page && (y - piece.y).abs() < 0.1 => {}
                _ => starts.push((piece.page, piece.x, piece.y)),
            }
        }
        starts
    };
    let (expected, found) = (starts(expected(LONG).0), starts(found(&pages(LONG)).0));

    assert!(expected.len() > 8, "{expected:?}");
    assert_eq!(expected.len(), found.len(), "as many lines");
    for (one, other) in expected.iter().zip(&found) {
        assert!(
            one.0 == other.0 && (one.1 - other.1).abs() < SLACK && (one.2 - other.2).abs() < SLACK,
            "a line at {other:?} and not at {one:?}"
        );
    }
}
