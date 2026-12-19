//! The work one render may do applying its themes.
//!
//! The caps of the shelf count the text of the files a render applies. Text
//! is not work: through aliases a few kilobytes stand for tens of thousands
//! of values, each an expression of hundreds of terms, and every application
//! works them all out again. So the work is counted as it is done, for every
//! theme of the render, the themes of sections included.

/// How many values a render may apply: each key, a map's included, each
/// item of a list, each font of a catalog and each fallback.
pub(crate) const MAX_VALUES: usize = 200_000;

/// How many terms a render may work out: each variable put in the place of
/// its name, and each word of an expression worked out.
pub(crate) const MAX_TERMS: usize = 200_000;

/// How many bytes a render may store: of each key, once its categories are
/// joined to it, of each value, and of the text variables add to a value as
/// they are put in place.
pub(crate) const MAX_BYTES: usize = 16 << 20;

/// What a render has done so far.
#[derive(Debug, Clone, Default)]
pub(crate) struct Budget {
    values: usize,
    terms: usize,
    bytes: usize,
}

/// A limit of the budget, passed, and the line of the file being applied
/// where it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spent {
    /// What was counted.
    pub(crate) what: &'static str,
    /// How much of it a render may do.
    pub(crate) limit: usize,
    /// The line, or zero where none is known yet.
    pub(crate) line: usize,
}

impl Spent {
    /// The same, at `line`, where no line was known.
    pub(crate) const fn at(mut self, line: usize) -> Self {
        if self.line == 0 {
            self.line = line;
        }
        self
    }
}

impl Budget {
    /// Counts `count` values applied.
    ///
    /// # Errors
    ///
    /// Returns [`Spent`] where the render has applied more than it may.
    pub(crate) fn values(&mut self, count: usize) -> Result<(), Spent> {
        spend(&mut self.values, count, "values applied", MAX_VALUES)
    }

    /// Counts `count` terms worked out.
    ///
    /// # Errors
    ///
    /// Returns [`Spent`] where the render has worked out more than it may.
    pub(crate) fn terms(&mut self, count: usize) -> Result<(), Spent> {
        spend(&mut self.terms, count, "terms worked out", MAX_TERMS)
    }

    /// Counts `count` bytes stored.
    ///
    /// # Errors
    ///
    /// Returns [`Spent`] where the render has stored more than it may.
    pub(crate) fn bytes(&mut self, count: usize) -> Result<(), Spent> {
        spend(
            &mut self.bytes,
            count,
            "bytes of keys and values",
            MAX_BYTES,
        )
    }

    /// What has been done so far: values, terms and bytes.
    #[cfg(test)]
    pub(crate) const fn done(&self) -> (usize, usize, usize) {
        (self.values, self.terms, self.bytes)
    }
}

fn spend(total: &mut usize, count: usize, what: &'static str, limit: usize) -> Result<(), Spent> {
    *total = total.saturating_add(count);
    if *total > limit {
        return Err(Spent {
            what,
            limit,
            line: 0,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_limit_is_passed_by_one_more_and_names_itself() {
        let mut budget = Budget::default();
        assert_eq!(budget.values(MAX_VALUES), Ok(()));
        let spent = budget.values(1).unwrap_err();
        assert_eq!((spent.what, spent.limit), ("values applied", MAX_VALUES));
        assert!(budget.terms(MAX_TERMS + 1).is_err());
        assert!(budget.bytes(MAX_BYTES + 1).is_err());
        assert_eq!(spent.at(7).at(9).line, 7, "the first line known is kept");
    }
}
