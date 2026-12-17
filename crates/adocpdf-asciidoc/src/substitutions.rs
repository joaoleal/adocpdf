//! What a block's `subs` attribute means for character references.
//!
//! The parser applies a block's substitutions and does not say which they
//! were. One fact about them is needed afterwards: whether the replacements
//! substitution saw the values attribute references were replaced by. This
//! module answers that, following Asciidoctor's rules for the attribute.

use asciidoc_parser::attributes::Attrlist;

use crate::inline::Replacements;

/// The block attribute that chooses a block's substitutions.
const SUBS_ATTRIBUTE: &str = "subs";

/// The two substitutions whose order matters here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Attributes,
    Replacements,
}

/// The substitutions a block has unless it chooses its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Defaults {
    /// Those of a paragraph.
    Normal,
    /// Those of a listing or literal block, which replace neither attribute
    /// references nor anything else that matters here.
    Verbatim,
}

impl Defaults {
    const fn steps(self) -> &'static [Step] {
        match self {
            Self::Normal => &[Step::Attributes, Step::Replacements],
            Self::Verbatim => &[],
        }
    }
}

/// Whether a block with this attribute list applies replacements to the values
/// its attribute references gave.
pub(crate) fn replacements(attrlist: Option<&Attrlist<'_>>, defaults: Defaults) -> Replacements {
    let subs = attrlist.and_then(|attrlist| attrlist.named_attribute(SUBS_ATTRIBUTE));
    let chosen = subs.map(|subs| steps(subs.value(), defaults));

    // The first time a step is named is the one that counts.
    let steps = chosen.as_deref().unwrap_or_else(|| defaults.steps());
    let position = |step| steps.iter().position(|&named| named == step);

    match (position(Step::Attributes), position(Step::Replacements)) {
        (Some(attributes), Some(replacements)) if attributes < replacements => {
            Replacements::Applied
        }
        _ => Replacements::Omitted,
    }
}

/// The steps a `subs` value names, in order, repeats included.
///
/// A name on its own adds to the list. `+name` adds at the end, `name+` at the
/// start and `-name` takes away, and the first of these to appear before any
/// plain name starts from the block's defaults.
fn steps(subs: &str, defaults: Defaults) -> Vec<Step> {
    let mut steps: Option<Vec<Step>> = None;

    for key in subs.split(',').map(str::trim) {
        if let Some(name) = key.strip_prefix('-') {
            let removed = named(name);
            steps
                .get_or_insert_with(|| defaults.steps().to_vec())
                .retain(|step| !removed.contains(step));
        } else if let Some(name) = key.strip_prefix('+') {
            steps
                .get_or_insert_with(|| defaults.steps().to_vec())
                .extend(named(name));
        } else if let Some(name) = key.strip_suffix('+') {
            steps
                .get_or_insert_with(|| defaults.steps().to_vec())
                .splice(0..0, named(name).iter().copied());
        } else {
            steps.get_or_insert_default().extend(named(key));
        }
    }

    steps.unwrap_or_default()
}

/// The steps one name stands for. Any other substitution is of no interest.
fn named(name: &str) -> &'static [Step] {
    match name {
        "normal" => Defaults::Normal.steps(),
        "attributes" => &[Step::Attributes],
        "replacements" => &[Step::Replacements],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::{Defaults, Replacements, replacements};
    use asciidoc_parser::Parser;
    use asciidoc_parser::blocks::{FindBlocks, IsBlock};

    fn of(subs: &str, defaults: Defaults) -> Replacements {
        let document = Parser::default().parse(&format!("[subs=\"{subs}\"]\nText.\n"));
        let block = document.child_blocks().next().unwrap();
        replacements(block.attrlist(), defaults)
    }

    #[test]
    fn a_block_that_chooses_nothing_has_its_defaults() {
        assert_eq!(replacements(None, Defaults::Normal), Replacements::Applied);
        assert_eq!(
            replacements(None, Defaults::Verbatim),
            Replacements::Omitted
        );
    }

    #[test]
    fn subs_is_read_as_asciidoctor_reads_it() {
        use Replacements::{Applied, Omitted};

        // Each value, and the outcome for a paragraph and for a listing.
        for (subs, paragraph, listing) in [
            ("normal", Applied, Applied),
            ("macros,normal", Applied, Applied),
            ("+normal", Applied, Applied),
            ("attributes", Omitted, Omitted),
            ("quotes,attributes", Omitted, Omitted),
            ("specialchars,attributes", Omitted, Omitted),
            ("replacements", Omitted, Omitted),
            ("none", Omitted, Omitted),
            ("verbatim", Omitted, Omitted),
            ("attributes,replacements", Applied, Applied),
            ("attributes, replacements", Applied, Applied),
            ("attributes,+replacements", Applied, Applied),
            // Too early to see the value.
            ("replacements,attributes", Omitted, Omitted),
            ("replacements,attributes,replacements", Omitted, Omitted),
            ("normal,-replacements", Omitted, Omitted),
            // These start from the block's own defaults.
            ("+attributes", Applied, Omitted),
            ("+replacements", Applied, Omitted),
            ("-macros", Applied, Omitted),
            ("-attributes", Omitted, Omitted),
            ("-replacements", Omitted, Omitted),
            ("-quotes, -replacements", Omitted, Omitted),
            ("-replacements,+replacements", Applied, Omitted),
            ("attributes+", Applied, Omitted),
            ("replacements+", Omitted, Omitted),
            ("+attributes,+replacements", Applied, Applied),
        ] {
            assert_eq!(of(subs, Defaults::Normal), paragraph, "{subs:?}, paragraph");
            assert_eq!(of(subs, Defaults::Verbatim), listing, "{subs:?}, listing");
        }
    }
}
