//! The arithmetic of a theme file.
//!
//! An expression is a text, and is worked out by replacing: first each
//! measurement by its points, then each product, then each sum. That is how
//! Asciidoctor PDF does it, and it is why an operator needs a space on each
//! side and why there are no brackets.

use crate::value::Value;

/// The units a measurement can have, and how many points one of each is.
const UNITS: [(&str, f64); 6] = [
    ("in", 72.0),
    ("mm", 72.0 / 25.4),
    ("cm", 720.0 / 25.4),
    ("pt", 1.0),
    ("px", 0.75),
    ("pc", 12.0),
];

/// What `expression` comes to: a number where there is something to work out,
/// and the text itself where there is not.
///
/// What comes to no finite number, as a division by zero does, stays text, and
/// so is no measurement to whoever reads it. Nor is an expression longer than
/// `longest` worked out: working one out reads it many times over, and nothing
/// a theme has to say about a size is anywhere near as long.
pub(crate) fn evaluate(expression: &str, longest: usize) -> Value {
    if expression.len() > longest {
        return Value::Text(expression.to_owned());
    }
    let mut text = with_measurements(expression);
    for operators in [['*', '/', '^'].as_slice(), &['+', '-']] {
        while let Some(next) = with_operations(&text, operators) {
            text = next;
        }
    }
    let rounded = rounding(&text);
    if rounded.is_none() && text == expression {
        return Value::Text(text);
    }
    let number = rounded.unwrap_or_else(|| leading_number(&text));
    if number.is_finite() && !text.contains("inf") && !text.contains("NaN") {
        Value::Number(number)
    } else {
        Value::Text(expression.to_owned())
    }
}

/// The length `text` gives, in points: a number and perhaps a unit.
pub(crate) fn points(text: &str) -> Option<f64> {
    let text = text.trim();
    let (number, factor) = UNITS
        .iter()
        .find_map(|(unit, factor)| Some((text.strip_suffix(unit)?, *factor)))
        .unwrap_or((text, 1.0));
    if !number
        .bytes()
        .all(|byte| byte.is_ascii_digit() || matches!(byte, b'.' | b'-'))
    {
        return None;
    }
    let number: f64 = number.parse().ok()?;
    Some(number * factor).filter(|points| points.is_finite())
}

/// The text with every measurement replaced by its points.
fn with_measurements(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    for piece in text.split_inclusive([' ', '(', ')']) {
        let word = piece.trim_end_matches([' ', '(', ')']);
        let has_unit = UNITS.iter().any(|(unit, _)| word.ends_with(unit));
        match points(word).filter(|_| has_unit && starts_a_number(word)) {
            Some(points) => {
                result.push_str(&points.to_string());
                result.push_str(piece.get(word.len()..).unwrap_or_default());
            }
            None => result.push_str(piece),
        }
    }
    result
}

/// Whether `word` begins with a digit, or with a minus sign and a digit.
fn starts_a_number(word: &str) -> bool {
    word.strip_prefix('-')
        .unwrap_or(word)
        .starts_with(|letter: char| letter.is_ascii_digit())
}

/// The text with each operation of `operators` worked out once, from left to
/// right, or nothing where there is none.
fn with_operations(text: &str, operators: &[char]) -> Option<String> {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    let mut changed = false;
    while let Some(letter) = rest.chars().next() {
        if let Some((value, after)) = operation(rest, operators) {
            result.push_str(&value.to_string());
            rest = after;
            changed = true;
        } else {
            result.push(letter);
            rest = rest.get(letter.len_utf8()..).unwrap_or_default();
        }
    }
    changed.then_some(result)
}

/// The operation `text` begins with, worked out, and what is after it.
fn operation<'a>(text: &'a str, operators: &[char]) -> Option<(f64, &'a str)> {
    let (left, rest) = number(text)?;
    let rest = after_spaces(rest)?;
    let operator = rest
        .chars()
        .next()
        .filter(|sign| operators.contains(sign))?;
    let rest = after_spaces(rest.get(1..)?)?;
    let (right, rest) = number(rest)?;
    let value = match operator {
        '*' => left * right,
        '/' => left / right,
        '^' => left.powf(right),
        '+' => left + right,
        _ => left - right,
    };
    Some((value, rest))
}

/// What follows the spaces `text` begins with, of which there must be one.
fn after_spaces(text: &str) -> Option<&str> {
    let rest = text.trim_start_matches(' ');
    (rest.len() < text.len()).then_some(rest)
}

/// The number `text` begins with, and what is after it.
fn number(text: &str) -> Option<(f64, &str)> {
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let sign = usize::from(text.starts_with('-'));
    let whole = digits(text.get(sign..)?);
    if whole == 0 {
        return None;
    }
    let mut end = sign + whole;
    if let Some(fraction) = text.get(end..)?.strip_prefix('.') {
        let length = digits(fraction);
        if length > 0 {
            end += 1 + length;
        }
    }
    let value = text.get(..end)?.parse().ok()?;
    Some((value, text.get(end..)?))
}

/// What `round(…)`, `floor(…)` or `ceil(…)` comes to, where `text` is one.
fn rounding(text: &str) -> Option<f64> {
    let (name, rest) = text.split_once('(')?;
    let value = leading_number(rest.strip_suffix(')')?);
    match name {
        "round" => Some(value.round()),
        "floor" => Some(value.floor()),
        "ceil" => Some(value.ceil()),
        _ => None,
    }
}

/// The number at the start of `text`, or zero.
fn leading_number(text: &str) -> f64 {
    number(text.trim_start()).map_or(0.0, |(value, _)| value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The longest expression worked out by default.
    const LONGEST: usize = 1_000;

    fn comes_to(expression: &str, expected: f64) {
        let Value::Number(value) = evaluate(expression, LONGEST) else {
            panic!("{expression} is not a number");
        };
        assert!(
            (value - expected).abs() < 1e-9,
            "{expression} came to {value}, not {expected}"
        );
    }

    #[test]
    fn operations_are_worked_out_by_rank_and_then_from_the_left() {
        comes_to("2 + 3 * 4", 14.0);
        comes_to("20 - 5 - 3", 12.0);
        comes_to("12 / 10.5", 12.0 / 10.5);
        comes_to("2 ^ 3", 8.0);
        comes_to("-12 / 2", -6.0);
        comes_to("10 - -2", 12.0);
    }

    #[test]
    fn measurements_become_points() {
        comes_to("0.5in", 36.0);
        comes_to("100px", 75.0);
        comes_to("2.54cm", 72.0);
        comes_to("25.4mm", 72.0);
        comes_to("1pc + 3pt", 15.0);
    }

    #[test]
    fn a_number_can_be_rounded() {
        comes_to("round(10.5 * 1.25)", 13.0);
        comes_to("floor(10.5 * 2.6)", 27.0);
        comes_to("ceil(10.5)", 11.0);
    }

    #[test]
    fn a_text_with_nothing_to_work_out_stays_as_it_is() {
        for text in [
            "Noto Serif",
            "1.2em",
            "12",
            "normal_italic",
            "line-through",
            "3*4",
            "a - b",
        ] {
            assert_eq!(
                evaluate(text, LONGEST),
                Value::Text(text.to_owned()),
                "{text}"
            );
        }
    }

    #[test]
    fn what_comes_to_no_number_is_left_as_written() {
        for text in ["1 / 0", "0 / 0", "10 ^ 400"] {
            assert_eq!(
                evaluate(text, LONGEST),
                Value::Text(text.to_owned()),
                "{text}"
            );
        }
    }

    #[test]
    fn an_endless_expression_is_not_worked_out() {
        let long = format!("1 + {}", "9".repeat(LONGEST));
        assert_eq!(evaluate(&long, LONGEST), Value::Text(long.clone()));
        assert_eq!(evaluate("1 + 2", 4), Value::Text("1 + 2".to_owned()));
        assert_eq!(evaluate("1 + 2", 5), Value::Number(3.0));
    }

    #[test]
    fn a_length_is_a_number_and_perhaps_a_unit() {
        assert_eq!(points("12"), Some(12.0));
        assert_eq!(points("1in"), Some(72.0));
        assert_eq!(points("-2pt"), Some(-2.0));
        for text in ["", "in", "wide", "1em", "inf", "1 2", "NaN"] {
            assert_eq!(points(text), None, "{text}");
        }
    }
}
