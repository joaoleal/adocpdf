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

/// Keys that are read into the theme and that change nothing yet: the look
/// they belong to has no place for them, or the construct is not drawn as
/// the reference draws it. They are reported as having no effect, and
/// `docs/theming.md` does not call them honoured.
/// `crates/adocpdf-cli/tests/theme_keys.rs` finds them: it sets every key the
/// page calls honoured and looks for a change.
pub(crate) const WITHOUT_EFFECT: [&str; 53] = [
    "abstract_title_line_height",
    "admonition_label_caution_line_height",
    "admonition_label_important_line_height",
    "admonition_label_line_height",
    "admonition_label_note_line_height",
    "admonition_label_text_align",
    "admonition_label_tip_line_height",
    "admonition_label_vertical_align",
    "admonition_label_warning_line_height",
    "caption_background_color",
    "caption_text_decoration",
    "code_text_transform",
    "codespan_line_height",
    "footer_text_transform",
    "heading_h1_margin_page_top",
    "heading_h1_text_decoration",
    "heading_h2_margin_page_top",
    "heading_h2_text_decoration",
    "heading_h3_text_decoration",
    "heading_h4_text_decoration",
    "heading_h5_text_decoration",
    "heading_h6_text_decoration",
    "heading_margin_page_top",
    "heading_text_decoration",
    "prose_text_indent_inner",
    "quote_border_width",
    "role_line-through_font_style",
    "role_line-through_text_decoration",
    "role_subtitle_font_color",
    "role_subtitle_font_size",
    "role_subtitle_font_style",
    "role_subtitle_text_decoration",
    "sidebar_title_line_height",
    "title_page_revision_margin_bottom",
    "toc_h1_text_decoration",
    "toc_h1_text_transform",
    "toc_h2_text_decoration",
    "toc_h2_text_transform",
    "toc_h3_text_decoration",
    "toc_h3_text_transform",
    "toc_text_decoration",
    "toc_text_transform",
    "ulist_marker_circle_font_color",
    "ulist_marker_circle_font_family",
    "ulist_marker_circle_font_size",
    "ulist_marker_circle_font_style",
    "ulist_marker_circle_line_height",
    "ulist_marker_square_font_color",
    "ulist_marker_square_font_family",
    "ulist_marker_square_font_size",
    "ulist_marker_square_font_style",
    "ulist_marker_square_line_height",
    "verse_border_width",
];

/// Whether `key` is read and changes what is set.
pub(crate) fn takes_effect(key: &str, asked: &std::collections::BTreeSet<String>) -> bool {
    asked.contains(key) && !WITHOUT_EFFECT.contains(&key)
}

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
