//! The names a render's limits go by outside the program.
//!
//! The domain sees only fields; a delivery mechanism sees names. The table
//! between the two lives here, beside the rest of the boundary mapping, so
//! that the command line and the WASM module give a limit the same name.
//!
//! A count is digits. A size is digits, optionally followed by `KiB` or `MiB`
//! with no space between. Underscores and commas are refused, so that `2,000`
//! cannot quietly mean 2.

use std::error::Error;
use std::fmt;

use adocpdf_domain::limits::Limits;

/// Whether a limit counts things or bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    /// A number of things: digits only.
    Count,
    /// A number of bytes: digits, optionally with `KiB` or `MiB`.
    Bytes,
}

/// Where a limit's value is stored.
type Set = fn(&mut Limits, u64) -> Result<(), ()>;

/// Stores a value in a `usize` field, failing when it does not fit.
fn into(field: &mut usize, value: u64) -> Result<(), ()> {
    *field = usize::try_from(value).map_err(|_| ())?;
    Ok(())
}

/// Every limit that can be set, by name, in the order `--help` lists them.
const NAMES: [(&str, Unit, Set); 21] = [
    ("reference-growth", Unit::Bytes, |l, v| {
        into(&mut l.document.reference_growth, v)
    }),
    ("reference-estimate", Unit::Bytes, |l, v| {
        into(&mut l.document.reference_estimate, v)
    }),
    ("conditional-rounds", Unit::Count, |l, v| {
        into(&mut l.document.conditional_rounds, v)
    }),
    ("theme-applications", Unit::Count, |l, v| {
        into(&mut l.theme.applications, v)
    }),
    ("theme-text", Unit::Bytes, |l, v| {
        l.theme.text = v;
        Ok(())
    }),
    ("theme-file-text", Unit::Bytes, |l, v| {
        into(&mut l.theme.file_text, v)
    }),
    ("theme-values", Unit::Count, |l, v| {
        into(&mut l.theme.values, v)
    }),
    ("theme-terms", Unit::Count, |l, v| {
        into(&mut l.theme.terms, v)
    }),
    ("theme-stored", Unit::Bytes, |l, v| {
        into(&mut l.theme.stored, v)
    }),
    ("theme-file-size", Unit::Bytes, |l, v| {
        l.theme.file_size = v;
        Ok(())
    }),
    ("theme-files", Unit::Count, |l, v| {
        into(&mut l.theme.files_per_theme, v)
    }),
    ("theme-depth", Unit::Count, |l, v| {
        into(&mut l.theme.depth, v)
    }),
    ("theme-events", Unit::Count, |l, v| {
        into(&mut l.theme.events, v)
    }),
    ("theme-expression", Unit::Count, |l, v| {
        into(&mut l.theme.expression, v)
    }),
    ("font-families", Unit::Count, |l, v| {
        into(&mut l.theme.families, v)
    }),
    ("font-files", Unit::Count, |l, v| {
        into(&mut l.theme.files, v)
    }),
    // The theme counts faces when it is loaded, and the renderer keeps the
    // same number as a backstop: one name sets both, so they cannot disagree.
    ("font-faces", Unit::Count, |l, v| {
        into(&mut l.theme.faces, v)?;
        into(&mut l.render.faces, v)
    }),
    ("font-fallbacks", Unit::Count, |l, v| {
        into(&mut l.theme.fallbacks, v)
    }),
    ("font-file-size", Unit::Bytes, |l, v| {
        l.theme.font_file_size = v;
        Ok(())
    }),
    ("font-total-size", Unit::Bytes, |l, v| {
        l.theme.font_total_size = v;
        Ok(())
    }),
    ("toc-leader", Unit::Count, |l, v| {
        into(&mut l.theme.leader, v)
    }),
];

/// The names of every limit that can be set, in a stable order.
#[must_use]
pub fn names() -> Vec<&'static str> {
    NAMES.iter().map(|(name, _, _)| *name).collect()
}

/// Why a set of limits could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LimitError {
    /// No limit goes by this name.
    Unknown {
        /// The name given.
        name: String,
    },
    /// The value is not a whole number of the limit's unit, or is too large.
    Malformed {
        /// The limit's name.
        name: String,
        /// The value given.
        value: String,
    },
    /// The same limit was given more than once.
    Twice {
        /// The limit's name.
        name: String,
    },
}

impl fmt::Display for LimitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown { name } => write!(
                f,
                "no limit is named {name:?}; the limits are {}",
                names().join(", ")
            ),
            Self::Malformed { name, value } => write!(
                f,
                "the limit {name} is given {value:?}, which is not a whole number{}",
                if unit_of(name) == Some(Unit::Bytes) {
                    " of bytes, KiB or MiB"
                } else {
                    ""
                }
            ),
            Self::Twice { name } => write!(f, "the limit {name} is given more than once"),
        }
    }
}

impl Error for LimitError {}

/// The unit of the limit with this name, if there is one.
fn unit_of(name: &str) -> Option<Unit> {
    NAMES
        .iter()
        .find(|(known, _, _)| *known == name)
        .map(|(_, unit, _)| *unit)
}

/// Reads a value in a limit's unit.
fn value_of(text: &str, unit: Unit) -> Option<u64> {
    let (digits, scale) = match unit {
        Unit::Count => (text, 1),
        Unit::Bytes => text
            .strip_suffix("MiB")
            .map(|digits| (digits, 1 << 20))
            .or_else(|| text.strip_suffix("KiB").map(|digits| (digits, 1 << 10)))
            .unwrap_or((text, 1)),
    };

    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }

    digits.parse::<u64>().ok()?.checked_mul(scale)
}

/// Reads limits given as name and value pairs over the defaults.
///
/// # Errors
///
/// Returns [`LimitError`] for a name no limit goes by, a value that is not a
/// whole number of the limit's unit or does not fit, or a name given twice.
pub fn read(given: &[(String, String)]) -> Result<Limits, LimitError> {
    let mut limits = Limits::default();
    let mut seen: Vec<&str> = Vec::new();

    for (name, text) in given {
        let Some((known, unit, set)) = NAMES.iter().find(|(known, _, _)| known == name) else {
            return Err(LimitError::Unknown { name: name.clone() });
        };

        if seen.contains(known) {
            return Err(LimitError::Twice { name: name.clone() });
        }
        seen.push(known);

        let malformed = || LimitError::Malformed {
            name: name.clone(),
            value: text.clone(),
        };
        let value = value_of(text, *unit).ok_or_else(malformed)?;
        set(&mut limits, value).map_err(|()| malformed())?;
    }

    Ok(limits)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(name: &str, value: &str) -> Result<Limits, LimitError> {
        read(&[(name.to_owned(), value.to_owned())])
    }

    #[test]
    fn nothing_given_leaves_every_limit_as_it_was() {
        assert_eq!(read(&[]), Ok(Limits::default()));
    }

    #[test]
    fn every_name_sets_a_limit_of_its_own() {
        let defaults = Limits::default();
        let mut changed = Vec::new();

        for name in names() {
            let limits = one(name, "7").unwrap();
            assert_ne!(limits, defaults, "{name} changed nothing");
            assert!(
                !changed.contains(&limits),
                "{name} sets what another name sets"
            );
            changed.push(limits);
        }

        assert_eq!(changed.len(), 21);
    }

    #[test]
    fn each_name_reaches_the_field_it_names() {
        assert_eq!(
            one("reference-growth", "5")
                .unwrap()
                .document
                .reference_growth,
            5
        );
        assert_eq!(
            one("reference-estimate", "5")
                .unwrap()
                .document
                .reference_estimate,
            5
        );
        assert_eq!(
            one("conditional-rounds", "32")
                .unwrap()
                .document
                .conditional_rounds,
            32
        );
        assert_eq!(
            one("theme-applications", "5").unwrap().theme.applications,
            5
        );
        assert_eq!(one("theme-text", "5").unwrap().theme.text, 5);
        assert_eq!(one("theme-file-text", "5").unwrap().theme.file_text, 5);
        assert_eq!(one("theme-values", "5").unwrap().theme.values, 5);
        assert_eq!(one("theme-terms", "5").unwrap().theme.terms, 5);
        assert_eq!(one("theme-stored", "5").unwrap().theme.stored, 5);
        assert_eq!(one("theme-file-size", "5").unwrap().theme.file_size, 5);
        assert_eq!(one("theme-files", "5").unwrap().theme.files_per_theme, 5);
        assert_eq!(one("theme-depth", "5").unwrap().theme.depth, 5);
        assert_eq!(one("theme-events", "5").unwrap().theme.events, 5);
        assert_eq!(one("theme-expression", "5").unwrap().theme.expression, 5);
        assert_eq!(one("font-families", "5").unwrap().theme.families, 5);
        assert_eq!(one("font-files", "5").unwrap().theme.files, 5);
        assert_eq!(one("font-fallbacks", "5").unwrap().theme.fallbacks, 5);
        assert_eq!(one("font-file-size", "5").unwrap().theme.font_file_size, 5);
        assert_eq!(
            one("font-total-size", "5").unwrap().theme.font_total_size,
            5
        );
        assert_eq!(one("toc-leader", "5").unwrap().theme.leader, 5);
    }

    #[test]
    fn the_faces_set_the_theme_and_the_renderer_alike() {
        let limits = one("font-faces", "300").unwrap();

        assert_eq!((limits.theme.faces, limits.render.faces), (300, 300));
    }

    #[test]
    fn zero_means_what_it_says() {
        assert_eq!(
            one("reference-growth", "0")
                .unwrap()
                .document
                .reference_growth,
            0
        );
    }

    #[test]
    fn a_size_may_carry_a_unit() {
        let growth = |value| {
            one("reference-growth", value)
                .unwrap()
                .document
                .reference_growth
        };

        assert_eq!(growth("2MiB"), 2_097_152);
        assert_eq!(growth("2KiB"), 2048);
        assert_eq!(growth("2048"), 2048);
    }

    #[test]
    fn a_count_carries_no_unit() {
        assert!(matches!(
            one("font-files", "2KiB"),
            Err(LimitError::Malformed { .. })
        ));
    }

    #[test]
    fn a_value_that_is_not_a_whole_number_is_refused_naming_the_limit_and_value() {
        for value in [
            "many", "-1", "", "2,000", "2_000", "+5", " 5", "5 ", "2 MiB", "MiB", "1.5", "2mib",
        ] {
            let error = one("font-files", value).expect_err(value);

            assert_eq!(
                error,
                LimitError::Malformed {
                    name: "font-files".to_owned(),
                    value: value.to_owned(),
                }
            );
            let message = error.to_string();
            assert!(message.contains("font-files"), "{message}");
            assert!(message.contains(&format!("{value:?}")), "{message}");
        }
    }

    #[test]
    fn a_value_too_large_to_hold_is_refused() {
        assert!(one("theme-text", "18446744073709551616").is_err());
        assert!(one("theme-text", "18446744073709551615MiB").is_err());
        assert_eq!(
            one("theme-text", "18446744073709551615")
                .unwrap()
                .theme
                .text,
            u64::MAX
        );
    }

    #[test]
    fn an_unknown_name_is_refused_listing_the_known_ones() {
        let error = one("reference-grwoth", "10").expect_err("no such limit");

        assert_eq!(
            error,
            LimitError::Unknown {
                name: "reference-grwoth".to_owned()
            }
        );
        let message = error.to_string();
        assert!(message.contains("\"reference-grwoth\""), "{message}");
        for name in names() {
            assert!(message.contains(name), "{name} missing from {message}");
        }
    }

    #[test]
    fn the_attribute_entries_cannot_be_set() {
        assert!(matches!(
            one("attribute-entries", "3000"),
            Err(LimitError::Unknown { .. })
        ));
    }

    #[test]
    fn a_name_given_twice_is_refused_even_with_the_same_value() {
        for second in ["20", "10"] {
            let given = [
                ("font-files".to_owned(), "10".to_owned()),
                ("font-files".to_owned(), second.to_owned()),
            ];

            let error = read(&given).expect_err("given twice");

            assert_eq!(
                error,
                LimitError::Twice {
                    name: "font-files".to_owned()
                }
            );
            assert!(error.to_string().contains("font-files"));
        }
    }

    #[test]
    fn different_names_together_each_take_their_value() {
        let given = [
            ("reference-estimate".to_owned(), "32MiB".to_owned()),
            ("reference-growth".to_owned(), "32MiB".to_owned()),
        ];

        let limits = read(&given).unwrap();

        assert_eq!(limits.document.reference_estimate, 32 << 20);
        assert_eq!(limits.document.reference_growth, 32 << 20);
    }

    #[test]
    fn a_size_message_names_its_units() {
        let message = one("theme-text", "lots").unwrap_err().to_string();

        assert!(message.contains("KiB or MiB"), "{message}");
        assert!(
            !one("font-files", "lots")
                .unwrap_err()
                .to_string()
                .contains("KiB"),
            "a count has no units"
        );
    }
}
