//! What a key of a theme file has for a value.

use std::fmt::Write as _;

use adocpdf_core::style::{Color, InkShare};

/// A value as a theme file has it, once variables and arithmetic are done.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    /// `~`, or nothing at all.
    Null,
    /// `true` or `false`, or one of the other words YAML 1.1 has for them.
    Bool(bool),
    /// A number.
    Number(f64),
    /// Anything else that is one value.
    Text(String),
    /// Several values.
    List(Vec<Self>),
    /// A colour, from a key whose name says it is one.
    Color(Color),
    /// No colour, asked for by name.
    Transparent,
}

impl Value {
    /// The value as it reads inside a longer text.
    pub(crate) fn to_text(&self) -> String {
        match self {
            Self::Null => String::new(),
            Self::Bool(value) => value.to_string(),
            Self::Number(value) => value.to_string(),
            Self::Text(text) => text.clone(),
            Self::List(items) => {
                let items: Vec<_> = items.iter().map(Self::to_text).collect();
                format!("[{}]", items.join(", "))
            }
            Self::Color(Color::Rgb { red, green, blue }) => hex(*red, *green, *blue),
            Self::Color(Color::Cmyk(shares)) => {
                let shares = shares.map(|share| share.percent().to_string());
                format!("[{}]", shares.join(", "))
            }
            Self::Transparent => TRANSPARENT.to_owned(),
        }
    }

    /// The colour a key that ends in `_color` has from this value, by the rules
    /// of Asciidoctor PDF, where it can be read as one.
    ///
    /// A number is the digits it is written with, filled up with zeros on the
    /// left, so `000000` is black although YAML reads the number zero.
    pub(crate) fn into_color(self) -> Self {
        match self {
            Self::Null | Self::Color(_) | Self::Transparent => self,
            Self::List(items) => match items.as_slice() {
                [_, _, _, _] => cmyk(&items),
                [red, green, blue] => match (byte(red), byte(green), byte(blue)) {
                    (Some(red), Some(green), Some(blue)) => {
                        Self::Color(Color::rgb(red, green, blue))
                    }
                    _ => Self::List(items),
                },
                _ => Self::List(items),
            },
            Self::Text(text) if text == TRANSPARENT => Self::Transparent,
            Self::Bool(_) | Self::Number(_) | Self::Text(_) => {
                let text = self.to_text();
                from_hex(&text).map_or(Self::Text(text), Self::Color)
            }
        }
    }
}

/// The word for no colour.
const TRANSPARENT: &str = "transparent";

/// A colour as six digits.
fn hex(red: u8, green: u8, blue: u8) -> String {
    let mut digits = String::with_capacity(6);
    // Writing to a string cannot fail.
    let _ = write!(digits, "{red:02X}{green:02X}{blue:02X}");
    digits
}

/// The colour `digits` stand for: three are each doubled, and any other number
/// is cut or filled up with zeros to six.
fn from_hex(digits: &str) -> Option<Color> {
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let six: String = if digits.len() == 3 {
        digits.chars().flat_map(|digit| [digit, digit]).collect()
    } else {
        format!("{:0>6}", digits.get(..6).unwrap_or(digits))
    };
    let all = u32::from_str_radix(&six, 16).ok()?;
    let [_, red, green, blue] = all.to_be_bytes();
    Some(Color::rgb(red, green, blue))
}

/// One part of a colour given as three numbers.
fn byte(value: &Value) -> Option<u8> {
    match value {
        Value::Number(number) if number.fract() == 0.0 && (0.0..=255.0).contains(number) => {
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a whole number from 0 to 255, checked by the guard"
            )]
            let byte = *number as u8;
            Some(byte)
        }
        _ => None,
    }
}

/// A colour from the shares of four inks: each a percentage, or a fraction
/// where it is no more than one.
fn cmyk(items: &[Value]) -> Value {
    let share = |item: &Value| {
        let percent = match item {
            Value::Number(number) if *number <= 1.0 => number * 100.0,
            Value::Number(number) => *number,
            other => other.to_text().trim_end_matches('%').parse().ok()?,
        };
        InkShare::from_percent(percent).ok()
    };
    let shares: Option<Vec<_>> = items.iter().map(share).collect();
    let Some(Ok(shares)) = shares.map(<[InkShare; 4]>::try_from) else {
        return Value::List(items.to_vec());
    };
    // No ink is white, and all of every ink is black, on a screen as well.
    if shares.iter().all(|share| share.percent() <= 0.0) {
        Value::Color(Color::rgb(0xFF, 0xFF, 0xFF))
    } else if shares.iter().all(|share| share.percent() >= 100.0) {
        Value::Color(Color::BLACK)
    } else {
        Value::Color(Color::Cmyk(shares))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(values: &[f64]) -> Value {
        Value::List(values.iter().copied().map(Value::Number).collect())
    }

    #[test]
    fn hex_digits_are_a_colour_however_many_there_are() {
        for (text, expected) in [
            ("428BCA", Color::rgb(0x42, 0x8B, 0xCA)),
            ("f00", Color::rgb(0xFF, 0, 0)),
            ("ff", Color::rgb(0, 0, 0xFF)),
            ("11223344", Color::rgb(0x11, 0x22, 0x33)),
        ] {
            assert_eq!(
                Value::Text(text.to_owned()).into_color(),
                Value::Color(expected),
                "{text}"
            );
        }
    }

    #[test]
    fn a_number_is_the_digits_of_a_colour() {
        assert_eq!(
            Value::Number(0.0).into_color(),
            Value::Color(Color::BLACK),
            "YAML reads 000000 as zero"
        );
        assert_eq!(
            Value::Number(333_333.0).into_color(),
            Value::Color(Color::rgb(0x33, 0x33, 0x33))
        );
    }

    #[test]
    fn four_shares_of_ink_are_a_colour() {
        let Value::Color(Color::Cmyk(shares)) = numbers(&[50.0, 1.0, 0.0, 0.25]).into_color()
        else {
            panic!("expected a colour of four inks");
        };
        let percents = shares.map(InkShare::percent);
        for (percent, expected) in percents.into_iter().zip([50.0, 100.0, 0.0, 25.0]) {
            assert!((percent - expected).abs() < 1e-9, "{percents:?}");
        }
        assert_eq!(
            numbers(&[0.0; 4]).into_color(),
            Value::Color(Color::rgb(0xFF, 0xFF, 0xFF))
        );
        assert_eq!(
            numbers(&[100.0; 4]).into_color(),
            Value::Color(Color::BLACK)
        );
    }

    #[test]
    fn three_numbers_are_red_green_and_blue() {
        assert_eq!(
            numbers(&[1.0, 2.0, 255.0]).into_color(),
            Value::Color(Color::rgb(1, 2, 255))
        );
    }

    #[test]
    fn what_is_not_a_colour_stays_what_it_was() {
        for value in [
            Value::Text("reddish".to_owned()),
            Value::Text(String::new()),
            numbers(&[1.0, 2.0]),
            numbers(&[1.0, 2.0, 256.0]),
            numbers(&[1.0, 2.0, 3.0, 101.0]),
        ] {
            assert_eq!(value.clone().into_color(), value);
        }
    }

    #[test]
    fn no_colour_can_be_asked_for() {
        assert_eq!(
            Value::Text("transparent".to_owned()).into_color(),
            Value::Transparent
        );
        assert_eq!(Value::Null.into_color(), Value::Null);
    }

    #[test]
    fn a_colour_reads_as_its_digits_inside_a_text() {
        assert_eq!(
            Value::Color(Color::rgb(0xB1, 0x21, 0x46)).to_text(),
            "B12146"
        );
        assert_eq!(numbers(&[1.0, 2.5]).to_text(), "[1, 2.5]");
    }
}
