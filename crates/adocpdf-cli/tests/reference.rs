//! Our pages against those of Asciidoctor PDF.
//!
//! The documents under `tests/reference/` were rendered by Asciidoctor PDF, and
//! `scripts/reference/measure.sh` wrote down where it put everything: the files
//! under `tests/reference/measured/`. Here the same documents are laid out, and
//! every text, line and box has to be where it is there, to half a point, in
//! the same typeface, size and colour.
//!
//! The documents are written so that each text fits on one line. Where the two
//! programs break a longer one is not the same, by the user's decision, so the
//! document of long paragraphs is compared by its lines alone.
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

/// The lines whose place is our own, by the specification: text of another size
/// within a line does not move that line or those below, and in the reference
/// it does. They stand last in their document, from the one that begins like
/// this.
const MOVED: [(&str, &str); 1] = [("text", "Sizes: ")];

/// A text on one line, all of it in one face, size and colour.
#[derive(Debug, Clone)]
struct Piece {
    page: usize,
    x: f64,
    y: f64,
    right: f64,
    size: f64,
    face: String,
    color: String,
    text: String,
}

impl Piece {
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
            && (self.right - other.right).abs() < 2.0 * SLACK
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
                size: number(5),
                face: words[6].to_owned(),
                color: words[7].to_owned(),
                text: line
                    .split_once('"')
                    .expect("a text")
                    .1
                    .trim_end_matches('"')
                    .to_owned(),
            }),
            "shape" => shapes.push((
                page,
                Shape {
                    place: [number(2), number(3), number(4), number(5)],
                    color: words[7].to_owned(),
                    stroke: (words[6] == "stroke").then(|| number(8)),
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
            size: run.size,
            face: run.face.clone(),
            color: run.color.clone(),
            text: run.text.clone(),
        }));
        shapes.extend(page.shapes.iter().map(|shape| (index + 1, shape.clone())));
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
        let place = found_shapes.iter().position(|(other_page, other)| {
            let near = shape.place.iter().zip(other.place);
            *other_page == page
                && near
                    .into_iter()
                    .all(|(one, other)| (one - other).abs() < SLACK)
                && shape.color == other.color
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
    for entry in fs::read_dir(corpus()).expect("the corpus exists") {
        let path = entry.expect("an entry").path();
        let name = path.file_stem().unwrap().to_str().unwrap().to_owned();
        if path.extension().is_none_or(|extension| extension != "adoc") || name == LONG {
            continue;
        }
        let differences = differences(&name);
        assert!(
            differences.is_empty(),
            "{name} is not as the reference sets it:\n{}",
            differences.join("\n")
        );
        compared += 1;
    }
    assert!(compared >= 8, "only {compared} documents were compared");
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
