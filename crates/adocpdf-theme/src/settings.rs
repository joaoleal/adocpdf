//! The keys of a theme, one level deep, with everything worked out.
//!
//! A theme file nests its keys; `base: { font-size: 12 }` and
//! `base_font_size: 12` are the same. Here they are one list of names, filled
//! from the first file a theme extends to the theme itself, each value taking
//! the place of the one before.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use crate::arithmetic;
use crate::budget::{Budget, Spent};
use crate::value::Value;
use crate::yaml::{Kind, Node};

/// Categories that have a new name, and the name.
const RENAMED_CATEGORIES: [(&str, &str); 4] = [
    ("blockquote", "quote"),
    ("key", "kbd"),
    ("literal", "codespan"),
    ("outline_list", "list"),
];

/// Categories whose `_align` key is now called `_text_align`.
const TEXT_ALIGNED: [&str; 14] = [
    "base",
    "heading",
    "heading_h1",
    "heading_h2",
    "heading_h3",
    "heading_h4",
    "heading_h5",
    "heading_h6",
    "title_page",
    "abstract",
    "abstract_title",
    "admonition_label",
    "sidebar_title",
    "toc_title",
];

/// Paddings some themes give no room at the bottom, or less than none, to make
/// up for a margin Asciidoctor PDF no longer adds there. It reads them as if the
/// bottom had the room of the top.
const PADDINGS: [&str; 4] = [
    "example_padding",
    "quote_padding",
    "sidebar_padding",
    "verse_padding",
];

/// Where a value was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    /// The file, as a reader would name it.
    pub(crate) file: Rc<str>,
    /// The line in it.
    pub(crate) line: usize,
}

/// A value of a theme.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Setting {
    /// What the key has.
    pub(crate) value: Value,
    /// Where that was given.
    pub(crate) place: Place,
    /// What it had before, the latest last. Where what it has means
    /// nothing, the latest of these that means something counts.
    pub(crate) earlier: Vec<Value>,
    /// Whether an author's file gave it, and not one that ships.
    pub(crate) authored: bool,
    /// Which of the theme's changes gave it, so that what was worked out
    /// from it can tell whether it is still what it was.
    version: u64,
}

/// A name an author's file used that has a newer one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Renamed {
    /// The name as written, flat.
    pub(crate) old: String,
    /// The name it is read as.
    pub(crate) new: String,
    /// Where it was written.
    pub(crate) place: Place,
}

/// A variable a file names and no key before it has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnknownVariable {
    /// The variable, with its dollar sign.
    pub(crate) name: String,
    /// Where it was named.
    pub(crate) place: Place,
}

/// The paths of a typeface's faces, by the name of the style.
pub(crate) type Faces = BTreeMap<String, String>;

/// Everything a theme says, before any of it is checked.
#[derive(Debug, Clone, Default)]
pub(crate) struct Settings {
    values: BTreeMap<String, Setting>,
    /// The typefaces, by name.
    pub(crate) catalog: BTreeMap<String, Faces>,
    /// The typefaces to look in for what another lacks.
    pub(crate) fallbacks: Vec<String>,
    /// The variables nothing could be put in the place of.
    pub(crate) unknown: Vec<UnknownVariable>,
    /// The old names an author's files used.
    pub(crate) renamed: Vec<Renamed>,
    /// The keys some value took as a variable, which makes them more than
    /// unknown keys.
    pub(crate) variables: BTreeSet<String>,
    /// How many values the theme's files have given.
    changes: u64,
    /// What was worked out, to be used again where it cannot differ.
    kept: Kept,
}

/// A file whose keys are being read.
#[derive(Debug, Clone)]
pub(crate) struct File {
    /// Its name.
    pub(crate) name: Rc<str>,
    /// Whether it ships with the program.
    pub(crate) ships: bool,
    /// Whether its keys are taken with the names they have. The reference reads
    /// one theme so, the one called `base`, and a few of its keys have old names
    /// that then mean nothing.
    pub(crate) literal: bool,
}

impl Settings {
    /// What `key` has, where it has anything.
    pub(crate) fn get(&self, key: &str) -> Option<&Setting> {
        self.values.get(key)
    }

    /// The value of `key`, where it has one.
    #[cfg(test)]
    pub(crate) fn value(&self, key: &str) -> Option<&Value> {
        self.get(key)
            .map(|setting| &setting.value)
            .filter(|value| **value != Value::Null)
    }

    /// Gives `key` a value no file has given it yet: where Asciidoctor PDF
    /// begins a theme of an author's that extends nothing.
    pub(crate) fn begin_with(&mut self, key: &str, value: Value) {
        self.values
            .entry(key.to_owned())
            .or_insert_with(|| Setting {
                value,
                place: Place {
                    file: Rc::from("(the start of every theme)"),
                    line: 0,
                },
                earlier: Vec::new(),
                authored: false,
                version: 0,
            });
    }

    /// Every key that has a value, in order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &Setting)> {
        self.values
            .iter()
            .map(|(key, setting)| (key.as_str(), setting))
    }

    /// Takes every key of a file, in order, since a variable is whatever its
    /// key has at that point, counting the work against `budget`.
    ///
    /// # Errors
    ///
    /// Returns [`Spent`] where applying the file passes a limit of the
    /// render's budget; what it applied before then stays.
    pub(crate) fn read(
        &mut self,
        root: &Node,
        file: &File,
        budget: &mut Budget,
    ) -> Result<(), Spent> {
        if let Kind::Map(entries) = &*root.kind {
            for (key, node) in entries {
                if file.literal {
                    self.entry(key, node, file, budget)?;
                } else {
                    self.entry(&key.replace('-', "_"), node, file, budget)?;
                }
            }
        }
        Ok(())
    }

    fn entry(
        &mut self,
        key: &str,
        node: &Node,
        file: &File,
        budget: &mut Budget,
    ) -> Result<(), Spent> {
        budget.values(1).map_err(|spent| spent.at(node.line))?;
        match (&*node.kind, key) {
            (Kind::Map(entries), "font") => {
                for (name, node) in entries {
                    match &**name {
                        "catalog" => self.read_catalog(node, file, budget)?,
                        "fallbacks" => self.read_fallbacks(node, file, budget)?,
                        _ => {}
                    }
                }
            }
            (_, "font_catalog") => self.read_catalog(node, file, budget)?,
            (_, "font_fallbacks") => self.read_fallbacks(node, file, budget)?,
            (Kind::Map(entries), _) => {
                let category = renamed(&RENAMED_CATEGORIES, key).unwrap_or(key);
                if category != key && !file.ships {
                    self.renamed.push(Renamed {
                        old: key.to_owned(),
                        new: category.to_owned(),
                        place: Place {
                            file: Rc::clone(&file.name),
                            line: node.line,
                        },
                    });
                }
                for (name, node) in entries {
                    budget
                        .bytes(category.len() + name.len() + 1)
                        .map_err(|spent| spent.at(node.line))?;
                    // The name of a role is an author's own, hyphens and all.
                    let name = if category == "role" {
                        name.to_string()
                    } else {
                        name.replace('-', "_")
                    };
                    self.entry(&format!("{category}_{name}"), node, file, budget)?;
                }
            }
            _ => self.set(key, node, file, budget)?,
        }
        Ok(())
    }

    fn set(
        &mut self,
        key: &str,
        node: &Node,
        file: &File,
        budget: &mut Budget,
    ) -> Result<(), Spent> {
        let place = Place {
            file: Rc::clone(&file.name),
            line: node.line,
        };
        let key = if file.literal {
            key.to_owned()
        } else {
            let new = current_name(key);
            if new != key && !file.ships {
                self.renamed.push(Renamed {
                    old: key.to_owned(),
                    new: new.clone(),
                    place: place.clone(),
                });
            }
            new
        };
        let given = node.to_value();
        let value = self
            .value_of(&key, given, &place, budget)
            .map_err(|spent| spent.at(place.line))?;
        let earlier = self
            .values
            .remove(&key)
            .map(|before| {
                let mut earlier = before.earlier;
                earlier.push(before.value);
                earlier
            })
            .unwrap_or_default();
        self.changes += 1;
        self.values.insert(
            key,
            Setting {
                value,
                place,
                earlier,
                authored: !file.ships,
                version: self.changes,
            },
        );
        Ok(())
    }

    /// What `given` comes to as the value of `key`.
    fn value_of(
        &mut self,
        key: &str,
        given: Value,
        place: &Place,
        budget: &mut Budget,
    ) -> Result<Value, Spent> {
        budget.bytes(key.len() + size_of(&given))?;
        Ok(if key.ends_with("_color") {
            self.expand(given, place, false, budget)?.into_color()
        } else if key.ends_with("_content") {
            match given {
                Value::Null => Value::Null,
                other => Value::Text(self.expand_text(&other.to_text(), place, budget)?.to_text()),
            }
        } else {
            let value = self.expand(given, place, !key.ends_with("_align"), budget)?;
            if PADDINGS.contains(&key) {
                with_room_below(value)
            } else {
                value
            }
        })
    }

    fn read_catalog(&mut self, node: &Node, file: &File, budget: &mut Budget) -> Result<(), Spent> {
        let Kind::Map(entries) = &*node.kind else {
            self.catalog.clear();
            return Ok(());
        };
        let merges = entries
            .iter()
            .any(|(name, node)| &**name == "merge" && node.to_value() == Value::Bool(true));
        if !merges {
            self.catalog.clear();
        }
        for (name, node) in entries {
            let mut faces = Faces::new();
            match &*node.kind {
                Kind::Map(styles) => {
                    for (style, path) in styles {
                        self.read_face(&mut faces, style, path, file, budget)?;
                    }
                }
                Kind::Scalar(Value::Text(_)) => {
                    self.read_face(&mut faces, "*", node, file, budget)?;
                }
                _ => continue,
            }
            self.catalog.insert(name.to_string(), faces);
        }
        Ok(())
    }

    fn read_face(
        &mut self,
        faces: &mut Faces,
        style: &str,
        path: &Node,
        file: &File,
        budget: &mut Budget,
    ) -> Result<(), Spent> {
        let place = Place {
            file: Rc::clone(&file.name),
            line: path.line,
        };
        let given = path.to_value().to_text();
        let at = |spent: Spent| spent.at(place.line);
        budget.values(1).map_err(at)?;
        budget.bytes(style.len() + given.len()).map_err(at)?;
        let path = self
            .expand_text(&given, &place, budget)
            .map_err(at)?
            .to_text();
        let styles: &[&str] = match style {
            "*" => &["normal", "bold", "italic", "bold_italic"],
            "regular" => &["normal"],
            other => &[other],
        };
        for style in styles {
            faces.insert((*style).to_owned(), path.clone());
        }
        Ok(())
    }

    fn read_fallbacks(
        &mut self,
        node: &Node,
        file: &File,
        budget: &mut Budget,
    ) -> Result<(), Spent> {
        let Kind::List(items) = &*node.kind else {
            self.fallbacks.clear();
            return Ok(());
        };
        let mut fallbacks = Vec::with_capacity(items.len());
        for item in items {
            let place = Place {
                file: Rc::clone(&file.name),
                line: item.line,
            };
            let given = item.to_value().to_text();
            let at = |spent: Spent| spent.at(place.line);
            budget.values(1).map_err(at)?;
            budget.bytes(given.len()).map_err(at)?;
            fallbacks.push(
                self.expand_text(&given, &place, budget)
                    .map_err(at)?
                    .to_text(),
            );
        }
        self.fallbacks = fallbacks;
        Ok(())
    }

    /// Puts values in the place of variables, and works out what is left where
    /// `calculates` says so.
    fn expand(
        &mut self,
        value: Value,
        place: &Place,
        calculates: bool,
        budget: &mut Budget,
    ) -> Result<Value, Spent> {
        Ok(match value {
            Value::Text(text) => match self.expand_text(&text, place, budget)? {
                Value::Text(text) if calculates => self.worked_out(text, budget)?,
                other => other,
            },
            Value::List(items) => {
                budget.values(items.len())?;
                let mut expanded = Vec::with_capacity(items.len());
                for item in items {
                    expanded.push(self.expand(item, place, calculates, budget)?);
                }
                Value::List(expanded)
            }
            other => other,
        })
    }

    /// What `expression` comes to, worked out once for each text: the
    /// arithmetic is a function of the text alone.
    fn worked_out(&mut self, expression: String, budget: &mut Budget) -> Result<Value, Spent> {
        let longest = budget.longest_expression();
        if expression.len() > longest {
            return Ok(arithmetic::evaluate(&expression, longest));
        }
        if let Some(value) = self.kept.worked_out.get(&expression) {
            return Ok(value.clone());
        }
        budget.terms(expression.split_whitespace().count())?;
        let value = arithmetic::evaluate(&expression, longest);
        self.kept.worked_out.insert(expression, value.clone());
        Ok(value)
    }

    /// The text with each variable replaced. A text that is nothing but a
    /// variable becomes its value, whatever kind that is.
    ///
    /// What a text came to is kept, with what each of its variables
    /// was, and used again while none of them has changed. A text naming a
    /// variable nothing has is never kept: each time it is named is reported.
    fn expand_text(
        &mut self,
        text: &str,
        place: &Place,
        budget: &mut Budget,
    ) -> Result<Value, Spent> {
        if !text.contains('$') {
            return Ok(Value::Text(text.to_owned()));
        }
        if let Some(value) = self.kept_expansion(text) {
            return Ok(value);
        }
        let mut seen = Vec::new();
        let value = self.expand_variables(text, place, budget, &mut seen)?;
        if seen.iter().all(|(_, at)| at.is_some()) {
            // What is kept is stored too.
            budget.bytes(text.len() + size_of(&value))?;
            self.kept
                .expanded
                .insert(text.to_owned(), (seen, value.clone()));
        }
        Ok(value)
    }

    /// What `text` came to before, where none of its variables has changed
    /// since.
    fn kept_expansion(&self, text: &str) -> Option<Value> {
        let (seen, value) = self.kept.expanded.get(text)?;
        seen.iter()
            .all(|(name, at)| {
                self.resolve(name)
                    .map(|(key, setting)| (key, setting.version))
                    == at.as_ref().map(|(key, version)| (key.as_str(), *version))
            })
            .then(|| value.clone())
    }

    fn expand_variables(
        &mut self,
        text: &str,
        place: &Place,
        budget: &mut Budget,
        seen: &mut Seen,
    ) -> Result<Value, Spent> {
        if let Some(name) = text.strip_prefix('$').filter(|name| is_variable(name)) {
            budget.terms(1)?;
            return Ok(self.variable(name, place, seen));
        }
        if let Some(name) = text.strip_prefix("-$").filter(|name| is_variable(name)) {
            budget.terms(1)?;
            return Ok(match self.variable(name, place, seen) {
                Value::Number(number) => Value::Number(-number),
                other => Value::Text(format!("-{}", other.to_text())),
            });
        }
        let start = text.find('$').unwrap_or(text.len());
        let (before, mut rest) = text.split_at(start);
        let mut result = before.to_owned();
        while let Some(after) = rest.strip_prefix('$') {
            let end = after
                .find(|letter: char| !in_variable(letter))
                .unwrap_or(after.len());
            let (name, tail) = after.split_at(end);
            if name.is_empty() {
                result.push('$');
            } else {
                budget.terms(1)?;
                let value = self.variable(name, place, seen).to_text();
                budget.bytes(value.len())?;
                result.push_str(&value);
            }
            let next = tail.find('$').unwrap_or(tail.len());
            let (plain, following) = tail.split_at(next);
            result.push_str(plain);
            rest = following;
        }
        Ok(Value::Text(result))
    }

    /// The key a variable names, and what it has, where anything has it.
    fn resolve(&self, name: &str) -> Option<(&str, &Setting)> {
        let key = name.replace('-', "_");
        self.values
            .get_key_value(&key)
            .or_else(|| {
                let renamed = RENAMED_CATEGORIES.iter().find_map(|(old, new)| {
                    let rest = key.strip_prefix(old)?.strip_prefix('_')?;
                    Some(format!("{new}_{rest}"))
                });
                self.values
                    .get_key_value(&renamed.unwrap_or_else(|| current_name(&key)))
            })
            .map(|(key, setting)| (key.as_str(), setting))
    }

    /// The value of a variable, or its name where nothing has it, noting in
    /// `seen` what it resolved to.
    fn variable(&mut self, name: &str, place: &Place, seen: &mut Seen) -> Value {
        let found = self
            .resolve(name)
            .map(|(key, setting)| ((key.to_owned(), setting.version), setting.value.clone()));
        if !seen.iter().any(|(known, _)| known == name) {
            seen.push((name.to_owned(), found.as_ref().map(|(at, _)| at.clone())));
        }
        if let Some((_, value)) = found {
            self.variables.insert(name.replace('-', "_"));
            return value;
        }
        let name = format!("${name}");
        self.unknown.push(UnknownVariable {
            name: name.clone(),
            place: place.clone(),
        });
        Value::Text(name)
    }
}

/// Each variable a text names, and the key and version of the value it
/// resolved to, or nothing where nothing has it.
type Seen = Vec<(String, Option<(String, u64)>)>;

/// What a theme has worked out, to be used again where it cannot differ.
#[derive(Debug, Clone, Default)]
struct Kept {
    /// What an expression came to, by its text.
    worked_out: HashMap<String, Value>,
    /// What a text came to with its variables in place, by the text as
    /// written, with what each variable was then.
    expanded: HashMap<String, (Seen, Value)>,
}

/// About how many bytes `value` holds.
fn size_of(value: &Value) -> usize {
    match value {
        Value::Text(text) => text.len(),
        Value::List(items) => items.iter().map(size_of).sum(),
        _ => 8,
    }
}

/// The padding with at least the room at the bottom that it has at the top,
/// where the bottom has none.
fn with_room_below(mut padding: Value) -> Value {
    if let Value::List(sides) = &mut padding
        && let [Value::Number(top), _, bottom, ..] = sides.as_mut_slice()
        && *top >= 0.0
        && matches!(bottom, Value::Number(room) if *room <= 0.0)
    {
        *bottom = Value::Number(*top);
    }
    padding
}

/// Whether a letter can be in the name of a variable.
fn in_variable(letter: char) -> bool {
    letter.is_ascii_lowercase() || letter.is_ascii_digit() || matches!(letter, '_' | '-')
}

/// Whether `text` is the name of a variable and nothing else.
fn is_variable(text: &str) -> bool {
    !text.is_empty() && text.chars().all(in_variable)
}

/// The new name in `table` of something called `old`.
fn renamed(table: &[(&'static str, &'static str)], old: &str) -> Option<&'static str> {
    table
        .iter()
        .find_map(|(name, new)| (*name == old).then_some(*new))
}

/// What a key is called now, which for nearly all is what it was always called.
fn current_name(key: &str) -> String {
    if key == "table_caption_side" {
        return "table_caption_end".to_owned();
    }
    if let Some(category) = key.strip_suffix("_align") {
        let is_role = category.starts_with("role_") && !category.ends_with("_text");
        if is_role || TEXT_ALIGNED.contains(&category) {
            return format!("{category}_text_align");
        }
    }
    key.to_owned()
}

#[cfg(test)]
mod tests {
    use adocpdf_core::style::Color;

    use super::*;
    use crate::yaml;

    fn file(ships: bool) -> File {
        File {
            name: Rc::from("my-theme.yml"),
            ships,
            literal: false,
        }
    }

    fn settings(text: &str) -> Settings {
        let mut settings = Settings::default();
        settings
            .read(
                &yaml::read(text).unwrap().unwrap(),
                &file(false),
                &mut Budget::default(),
            )
            .unwrap();
        settings
    }

    fn text(value: &str) -> Value {
        Value::Text(value.to_owned())
    }

    /// The settings `text` gives, and the work of giving them.
    fn with_work(text: &str) -> (Settings, (usize, usize, usize)) {
        let mut settings = Settings::default();
        let mut budget = Budget::default();
        settings
            .read(
                &yaml::read(text).unwrap().unwrap(),
                &file(false),
                &mut budget,
            )
            .unwrap();
        (settings, budget.done())
    }

    #[test]
    fn one_expression_given_to_300_keys_is_worked_out_once() {
        let keys: Vec<String> = (0..300).map(|key| format!("k{key}: *e")).collect();
        let text = format!("v: 2\ne: &e '$v + $v * 3'\nm: {{{}}}", keys.join(", "));

        let (settings, (_, terms, _)) = with_work(&text);

        assert_eq!(settings.value("m_k299"), Some(&Value::Number(8.0)));
        assert_eq!(terms, 2 + 5, "two variables and five words, once");
    }

    #[test]
    fn an_expression_is_worked_out_again_once_a_variable_in_it_changes() {
        let mut settings = Settings::default();
        let mut budget = Budget::default();
        for text in ["v: 1\na: $v * 2\nb: $v * 2", "v: 5\nc: $v * 2"] {
            settings
                .read(
                    &yaml::read(text).unwrap().unwrap(),
                    &file(false),
                    &mut budget,
                )
                .unwrap();
        }

        assert_eq!(settings.value("a"), Some(&Value::Number(2.0)));
        assert_eq!(settings.value("b"), Some(&Value::Number(2.0)));
        assert_eq!(settings.value("c"), Some(&Value::Number(10.0)));
        assert_eq!(budget.done().1, (1 + 3) * 2, "for a, and again for c");
    }

    #[test]
    fn a_variable_nothing_has_is_reported_each_time_it_is_named() {
        let (settings, _) = with_work("a: $nope * 2\nb: $nope * 2");

        let lines: Vec<usize> = settings.unknown.iter().map(|it| it.place.line).collect();
        assert_eq!(lines, [1, 2]);
    }

    #[test]
    fn applying_a_file_counts_its_values_and_bytes() {
        let (_, (values, _, bytes)) = with_work("base: {font-size: 12}\nx: [1, 2]");

        assert_eq!(values, 3 + 2, "base, its key, x and two items");
        assert!(bytes > "base_font_size".len() + "x".len(), "{bytes}");
    }

    #[test]
    fn nested_keys_and_flat_ones_are_the_same() {
        for source in [
            "base:\n  font-size: 12",
            "base:\n  font_size: 12",
            "base-font-size: 12",
            "base_font_size: 12",
        ] {
            assert_eq!(
                settings(source).value("base_font_size"),
                Some(&Value::Number(12.0)),
                "{source}"
            );
        }
    }

    #[test]
    fn the_name_of_a_role_keeps_its_hyphens() {
        assert_eq!(
            settings("role:\n  line-through:\n    font-size: 3")
                .value("role_line-through_font_size"),
            Some(&Value::Number(3.0))
        );
    }

    #[test]
    fn a_variable_is_the_value_its_key_has_at_that_point() {
        let settings = settings(
            "base: {font_size: 10}\nlead: $base_font_size * 2\nbase_font_size: 99\nlate: $base-font-size",
        );
        assert_eq!(settings.value("lead"), Some(&Value::Number(20.0)));
        assert_eq!(settings.value("late"), Some(&Value::Number(99.0)));
    }

    #[test]
    fn a_variable_alone_keeps_the_kind_of_its_value() {
        let settings = settings("a: [1, 2]\nb: $a\nc: 4\nd: -$c\ne_color: f00\nf_color: $e_color");
        assert_eq!(settings.value("b"), settings.value("a"));
        assert_eq!(settings.value("d"), Some(&Value::Number(-4.0)));
        assert_eq!(
            settings.value("f_color"),
            Some(&Value::Color(Color::rgb(0xFF, 0, 0)))
        );
    }

    #[test]
    fn a_list_is_worked_out_value_by_value() {
        assert_eq!(
            settings("r: 12\np: [$r / 3, $r, 0.5in, 0]").value("p"),
            Some(&Value::List(
                [4.0, 12.0, 36.0, 0.0].map(Value::Number).to_vec()
            ))
        );
    }

    #[test]
    fn content_is_text_and_is_not_calculated() {
        let settings = settings("a_content: 1 + 1\nb_content: 5\nn: 3\nc_content: x $n y");
        assert_eq!(settings.value("a_content"), Some(&text("1 + 1")));
        assert_eq!(settings.value("b_content"), Some(&text("5")));
        assert_eq!(settings.value("c_content"), Some(&text("x 3 y")));
    }

    #[test]
    fn a_variable_nothing_has_is_kept_and_remembered() {
        let settings = settings("a: 1\nb: $nope * 2");
        assert_eq!(settings.value("b"), Some(&text("$nope * 2")));
        let [unknown] = settings.unknown.as_slice() else {
            panic!("expected one unknown variable");
        };
        assert_eq!((unknown.name.as_str(), unknown.place.line), ("$nope", 2));
    }

    #[test]
    fn old_names_are_read_as_the_new_ones() {
        let settings = settings(
            "blockquote:\n  font-size: 3\nheading_align: left\nrole_x_align: right\ncopy: $blockquote_font_size",
        );
        assert_eq!(settings.value("quote_font_size"), Some(&Value::Number(3.0)));
        assert_eq!(settings.value("heading_text_align"), Some(&text("left")));
        assert_eq!(settings.value("role_x_text_align"), Some(&text("right")));
        assert_eq!(settings.value("copy"), Some(&Value::Number(3.0)));
    }

    #[test]
    fn a_catalog_replaces_the_one_before_unless_it_merges() {
        let mut settings = settings("font:\n  catalog:\n    A: a.ttf\n  fallbacks: [A]");
        assert_eq!(settings.catalog["A"].len(), 4, "one file for every style");
        let merged = "font:\n  catalog:\n    merge: true\n    B:\n      regular: b.ttf";
        settings
            .read(
                &yaml::read(merged).unwrap().unwrap(),
                &file(false),
                &mut Budget::default(),
            )
            .unwrap();
        assert_eq!(settings.catalog.keys().collect::<Vec<_>>(), ["A", "B"]);
        assert_eq!(settings.catalog["B"]["normal"], "b.ttf");
        assert_eq!(settings.fallbacks, ["A"]);
        let alone = "font:\n  catalog:\n    C: c.ttf";
        settings
            .read(
                &yaml::read(alone).unwrap().unwrap(),
                &file(false),
                &mut Budget::default(),
            )
            .unwrap();
        assert_eq!(settings.catalog.keys().collect::<Vec<_>>(), ["C"]);
    }

    #[test]
    fn a_padding_with_no_room_below_has_that_of_the_top() {
        let settings = settings("quote_padding: [4, 12, 0, 12]\ncode_padding: [4, 12, 0, 12]");
        let sides = |sides: [f64; 4]| Value::List(sides.map(Value::Number).to_vec());
        assert_eq!(
            settings.value("quote_padding"),
            Some(&sides([4.0, 12.0, 4.0, 12.0]))
        );
        assert_eq!(
            settings.value("code_padding"),
            Some(&sides([4.0, 12.0, 0.0, 12.0]))
        );
    }

    #[test]
    fn each_value_a_key_had_before_is_remembered() {
        let mut settings = Settings::default();
        settings
            .read(
                &yaml::read("a: 1").unwrap().unwrap(),
                &file(true),
                &mut Budget::default(),
            )
            .unwrap();
        assert_eq!(settings.get("a").unwrap().earlier, []);
        for later in ["a: 2", "a: wrong"] {
            settings
                .read(
                    &yaml::read(later).unwrap().unwrap(),
                    &file(false),
                    &mut Budget::default(),
                )
                .unwrap();
        }
        assert_eq!(
            settings.get("a").unwrap().earlier,
            [Value::Number(1.0), Value::Number(2.0)]
        );
    }
}
