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

/// The lines whose place is our own, by the specification: the first line of
/// a paragraph is as far below the one above as its tallest run reaches, line
/// gap included, where the reference takes the tallest ascender alone. Under
/// the base theme bold Helvetica reaches 0.4 points higher than regular, so
/// each paragraph that begins with bold moves what follows it down by that
/// much; `base_theme_first_lines_are_as_far_down_as_the_specification_puts_them`
/// pins how far. They stand last in their document, from the one that begins
/// like this, and are compared in everything but how far down the page.
const MOVED: [(&str, &str); 1] = [("stand-ins", "AVAVAVAVAVAVAVAVAVAV ToToToToToTo")];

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

    fn is_like(&self, other: &Self, anywhere_down_the_page: bool) -> bool {
        self.page == other.page
            && self.text.trim() == other.text.trim()
            && (self.x - other.x).abs() < SLACK
            && (anywhere_down_the_page || (self.y - other.y).abs() < SLACK)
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
/// spaces that indent a line of code ones that cannot break.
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
            text: run.text.clone(),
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

/// Everything in which our pages are not those of the reference.
fn differences(name: &str) -> Vec<String> {
    let (expected, expected_shapes) = expected(name);
    let (mut found, mut found_shapes) = found(&pages(name));
    let moved_from = MOVED
        .iter()
        .find(|(document, _)| *document == name)
        .and_then(|(_, start)| expected.iter().find(|piece| piece.text.starts_with(start)))
        .map_or(f64::INFINITY, |piece| piece.y - piece.size);

    let mut differences = Vec::new();
    for piece in expected {
        let moved = piece.y > moved_from;
        match found.iter().position(|other| piece.is_like(other, moved)) {
            Some(index) => drop(found.remove(index)),
            None => differences.push(format!("missing {piece:?}")),
        }
    }
    differences.extend(found.iter().map(|piece| format!("ours alone {piece:?}")));

    for (page, shape) in expected_shapes {
        // Its top, as the place of a moved line is, is not compared.
        let moved = shape.place[1] > moved_from;
        let place = found_shapes.iter().position(|(other_page, other)| {
            let near = shape.place.iter().zip(other.place).enumerate();
            *other_page == page
                && near
                    .into_iter()
                    .all(|(at, (one, other))| (moved && at == 1) || (one - other).abs() < SLACK)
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
