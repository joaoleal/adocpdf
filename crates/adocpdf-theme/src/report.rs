//! What an author's theme file asked for and did not get.
//!
//! The themes that ship are never reported on: their keys are the reference's,
//! and what we do not honour of them is listed in `docs/theming.md` once,
//! rather than in every report.

use std::collections::BTreeSet;

use adocpdf_domain::error::SourceLocation;
use adocpdf_domain::limits::raise;
use adocpdf_domain::ports::SkippedConstruct;

use crate::keys;
use crate::reader::Meaningless;
use crate::settings::{Place, Settings};

/// Everything to report of `settings`, given what reading it made nothing of
/// and which keys were asked for.
///
/// A value longer than `longest` characters is not worked out at all, so
/// its report names the limit `theme-expression` rather than the value.
pub(crate) fn of(
    settings: &Settings,
    meaningless: &[Meaningless],
    asked: &BTreeSet<String>,
    longest: usize,
) -> Vec<SkippedConstruct> {
    let mut reports = Vec::new();
    for value in meaningless {
        let construct = value.why.as_ref().map_or_else(
            || {
                if value.value.len() > longest {
                    format!(
                        "theme key {:?}, whose value is not worked out, being longer than \
                         {longest} characters; {}",
                        value.key,
                        raise("theme-expression")
                    )
                } else {
                    format!(
                        "theme key {:?} with value {:?}, which means nothing to it",
                        value.key, value.value
                    )
                }
            },
            |why| format!("theme key {:?}, which is {why}", value.key),
        );
        reports.push(at(&value.place, construct));
    }
    for unknown in &settings.unknown {
        reports.push(at(
            &unknown.place,
            format!(
                "theme variable {:?}, which no key before it has",
                unknown.name
            ),
        ));
    }
    for renamed in &settings.renamed {
        reports.push(at(
            &renamed.place,
            format!(
                "theme key {:?}, an old name of {:?}",
                renamed.old, renamed.new
            ),
        ));
    }
    for (key, setting) in settings.iter() {
        if !setting.authored || keys::takes_effect(key, asked) {
            continue;
        }
        if keys::is_known(key) {
            reports.push(at(
                &setting.place,
                format!("theme key {key:?}, which has no effect yet"),
            ));
        } else if !settings.variables.contains(key) {
            reports.push(at(
                &setting.place,
                format!("theme key {key:?}, which is not known"),
            ));
        }
    }
    reports
}

/// A report of something at `place`.
fn at(place: &Place, construct: String) -> SkippedConstruct {
    SkippedConstruct {
        construct,
        location: SourceLocation::new(u32::try_from(place.line).unwrap_or(u32::MAX), 1),
        file: Some(place.file.to_string()),
    }
}
