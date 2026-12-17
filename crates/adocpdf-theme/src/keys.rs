//! The keys Asciidoctor PDF knows.
//!
//! `reference/keys.txt` is every key it was seen to read, made by
//! `scripts/reference/keys.sh`: those its code names, those of the themes it
//! ships, and those it read converting documents with every construct it
//! renders. A key of a family it reads by building the name, such as a role's
//! or a heading level's, is known where one of its kin is listed.

/// Every key the reference was seen to read, one on a line.
const LISTED: &str = include_str!("../reference/keys.txt");

/// What the reference reads of a role, after `role_NAME_`.
const ROLE_PROPERTIES: [&str; 15] = [
    "align",
    "background_color",
    "border_color",
    "border_offset",
    "border_radius",
    "border_width",
    "font_color",
    "font_family",
    "font_size",
    "font_style",
    "text_align",
    "text_decoration",
    "text_decoration_color",
    "text_decoration_width",
    "text_transform",
];

/// Words in a name that stand for one of several, each of which the reference
/// reads alike.
const KIN: [&[&str]; 5] = [
    &["header", "footer"],
    &["recto", "verso"],
    &["left", "center", "right"],
    &["h1", "h2", "h3", "h4", "h5", "h6"],
    &["note", "tip", "important", "warning", "caution"],
];

/// Whether the reference reads `key`.
pub(crate) fn is_known(key: &str) -> bool {
    if let Some((name, property)) = key
        .strip_prefix("role_")
        .and_then(|rest| rest.split_once('_'))
    {
        return !name.is_empty() && ROLE_PROPERTIES.contains(&property);
    }
    let words: Vec<&str> = key.split('_').collect();
    // An icon is a map whose own keys the reference keeps as they are.
    if let ["admonition", "icon", kind, _, ..] = words.as_slice() {
        return kin_of(&["admonition", "icon", kind], 0);
    }
    kin_of(&words, 0)
}

/// Whether `words`, joined, is listed, with each word from `from` on replaced
/// by any of its kin.
fn kin_of(words: &[&str], from: usize) -> bool {
    let found = words
        .iter()
        .enumerate()
        .skip(from)
        .find_map(|(index, word)| kin(word).map(|kin| (index, kin)));
    let Some((index, kin)) = found else {
        return listed(&words.join("_"));
    };
    kin.iter().any(|other| {
        let changed: Vec<&str> = words
            .iter()
            .enumerate()
            .map(|(at, word)| if at == index { *other } else { *word })
            .collect();
        kin_of(&changed, index + 1)
    })
}

fn kin(word: &str) -> Option<&'static [&'static str]> {
    KIN.into_iter().find(|kin| kin.contains(&word))
}

fn listed(key: &str) -> bool {
    LISTED.lines().any(|line| line == key)
}

/// Every key listed, in order.
#[cfg(test)]
pub(crate) fn listed_keys() -> impl Iterator<Item = &'static str> {
    LISTED.lines()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_the_reference_reads_is_known() {
        for key in [
            "base_font_color",
            "heading_h2_font_size",
            "table_border_color",
            "footer_recto_right_content",
        ] {
            assert!(is_known(key), "{key}");
        }
    }

    #[test]
    fn a_key_of_a_family_is_known_by_its_kin() {
        for key in [
            "header_verso_center_content",
            "heading_h6_text_transform",
            "admonition_label_caution_font_color",
            "role_brand_font_color",
            "role_line-through_text_decoration",
            "admonition_icon_tip_stroke_color",
        ] {
            assert!(is_known(key), "{key}");
        }
    }

    #[test]
    fn a_misspelled_key_is_not_known() {
        for key in [
            "base_font_colr",
            "heading_h7_font_size",
            "role_brand_colour",
            "role__font_color",
            "foo_bar",
            "brand_blue",
        ] {
            assert!(!is_known(key), "{key}");
        }
    }

    #[test]
    fn the_list_is_in_order_and_has_each_key_once() {
        let keys: Vec<_> = listed_keys().collect();
        assert!(keys.windows(2).all(|pair| pair[0] < pair[1]));
    }
}
