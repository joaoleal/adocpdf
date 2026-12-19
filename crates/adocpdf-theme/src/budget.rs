//! The work one render may do applying its themes.
//!
//! The caps of the shelf count the text of the files a render applies. Text
//! is not work: through aliases a few kilobytes stand for tens of thousands
//! of values, each an expression of hundreds of terms, and every application
//! works them all out again. So the work is counted as it is done, for every
//! theme of the render, the themes of sections included.

use adocpdf_domain::limits::ThemeLimits;

/// What a render has done so far, and what it may do: `theme-values`, the
/// values it may apply, each key, a map's included, each item of a list, each
/// font of a catalog and each fallback; `theme-terms`, the terms it may work
/// out, each variable put in the place of its name, and each word of an
/// expression worked out; and `theme-stored`, the bytes it may store, of each
/// key, once its categories are joined to it, of each value, and of the text
/// variables add to a value as they are put in place.
#[derive(Debug, Clone, Default)]
pub(crate) struct Budget {
    values: usize,
    terms: usize,
    bytes: usize,
    limits: ThemeLimits,
}

/// A limit of the budget, passed, and the line of the file being applied
/// where it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Spent {
    /// What was counted.
    pub(crate) what: &'static str,
    /// The name of the limit.
    pub(crate) name: &'static str,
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
    /// Nothing done yet, within `limits`.
    pub(crate) fn new(limits: &ThemeLimits) -> Self {
        Self {
            limits: *limits,
            ..Self::default()
        }
    }

    /// How long an expression may be worked out: `theme-expression`.
    pub(crate) const fn longest_expression(&self) -> usize {
        self.limits.expression
    }

    /// Counts `count` values applied.
    ///
    /// # Errors
    ///
    /// Returns [`Spent`] where the render has applied more than it may.
    pub(crate) fn values(&mut self, count: usize) -> Result<(), Spent> {
        let limit = self.limits.values;
        spend(
            &mut self.values,
            count,
            ("values applied", "theme-values"),
            limit,
        )
    }

    /// Counts `count` terms worked out.
    ///
    /// # Errors
    ///
    /// Returns [`Spent`] where the render has worked out more than it may.
    pub(crate) fn terms(&mut self, count: usize) -> Result<(), Spent> {
        let limit = self.limits.terms;
        spend(
            &mut self.terms,
            count,
            ("terms worked out", "theme-terms"),
            limit,
        )
    }

    /// Counts `count` bytes stored.
    ///
    /// # Errors
    ///
    /// Returns [`Spent`] where the render has stored more than it may.
    pub(crate) fn bytes(&mut self, count: usize) -> Result<(), Spent> {
        let limit = self.limits.stored;
        spend(
            &mut self.bytes,
            count,
            ("bytes of keys and values", "theme-stored"),
            limit,
        )
    }

    /// What has been done so far: values, terms and bytes.
    #[cfg(test)]
    pub(crate) const fn done(&self) -> (usize, usize, usize) {
        (self.values, self.terms, self.bytes)
    }
}

/// Adds `count` to `total`, refusing past `limit`: `what` names what is
/// counted, and the limit's own name.
fn spend(
    total: &mut usize,
    count: usize,
    (what, name): (&'static str, &'static str),
    limit: usize,
) -> Result<(), Spent> {
    *total = total.saturating_add(count);
    if *total > limit {
        return Err(Spent {
            what,
            name,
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
        let limits = ThemeLimits::default();
        let mut budget = Budget::default();
        assert_eq!(budget.values(limits.values), Ok(()));
        let spent = budget.values(1).unwrap_err();
        assert_eq!(
            (spent.what, spent.name, spent.limit),
            ("values applied", "theme-values", limits.values)
        );
        assert!(budget.terms(limits.terms + 1).is_err());
        assert!(budget.bytes(limits.stored + 1).is_err());
        assert_eq!(spent.at(7).at(9).line, 7, "the first line known is kept");
    }

    #[test]
    fn each_limit_is_the_one_it_is_given() {
        let limits = ThemeLimits {
            values: 2,
            terms: 3,
            stored: 4,
            ..ThemeLimits::default()
        };
        let mut budget = Budget::new(&limits);
        assert_eq!(budget.values(2), Ok(()));
        assert!(budget.values(1).is_err());
        assert_eq!(budget.terms(3), Ok(()));
        assert!(budget.terms(1).is_err());
        assert_eq!(budget.bytes(4), Ok(()));
        assert!(budget.bytes(1).is_err());
    }
}
