# Theming

A document's look comes from a theme written in Asciidoctor PDF's theme
language. A theme file written for Asciidoctor PDF 2.3 works here unchanged:
each key it sets has the effect it has there, or is reported. The themes
Asciidoctor PDF ships ship here too, under the same names.

## Choosing a theme

The theme is the first of these that names one:

1. `--theme NAME|FILE` on the command line;
2. `:pdf-theme:` in the document's header;
3. `default-for-print`, where `:media:` is set to anything but `screen`;
4. `default`.

A name means `NAME-theme.yml` in `:pdf-themesdir:`, or, where that is not set,
a theme that ships. A name that ends in `.yml` means that file: in
`:pdf-themesdir:`, or else beside the document for `:pdf-theme:` and where the
program runs for `--theme`. Every `{docdir}` in either attribute is the
document's directory, and a `:pdf-theme:` that begins with it is that file,
whatever `:pdf-themesdir:` says. Only the header's attributes count; one set later is reported.

A theme that cannot be found or read is reported, with the file and the line
where there is one, and the document is set with the default theme, as in the
reference.

A section takes a theme of its own with `[theme=NAME]`, found the same way.
`wide` and `large-print` ship for this, and a file of either name in the themes
directory is used instead. A section's theme that is found but cannot be read
stops the render, naming the file and the section.

## Writing one

`extends` names the themes a file builds on, loaded before its own keys: one
that ships, a file beside this one when the name begins with `./`, or a file in
the themes directory. Each is loaded once, unless its name ends with
` !important`. A theme that extends nothing begins where the reference's does,
from a few values, and not from the default theme.

Keys may be nested, flat or hyphenated: `base: {font-size: 12}`,
`base_font_size: 12` and `base-font-size: 12` are the same key. Values are read
by the reference's rules: lengths with units, arithmetic with spaced operators
and `round`, `floor` and `ceil`, `$key` for a value set before, and colours
however they are written. A colour is never read as a number or a comment.
A merge key, `<<: *anchor`, merges as the reference's YAML reader merges: a map,
or a list of maps written in place, the first of a list winning; an alias of a
list merges nothing and is a key called `<<`. A key written after the merge key
wins over what it merges, and one written before it loses.

`base_hyphens` names the language words are divided in, as the reference
names it: `en_us`, `en_uk`, `de`, `fr` and so on, in any case and with a hyphen
or an underscore. `true` means the document's `:lang:`, and `en`, or no
`:lang:`, means `en_us`; `false` divides no word. A name the reference does
not know, in the theme or in `:lang:`, is reported and the value inherited
kept. In
`eu`, `ga`, `hsb`, `ia`, `id` and `ms` no word is divided, and that is reported.

## Fonts

`font: catalog:` names a family's files for `normal`, `bold`, `italic` and
`bold_italic`. They are looked for in `:pdf-fontsdir:`, a list separated by `;`
or `,` in which `GEM_FONTS_DIR` and an empty entry mean the fonts that ship
and every `{docdir}` is the document's directory;
where it is not set, in the theme's directory and then among the fonts that
ship. A family is known by the catalog's name for it, whatever the file calls
itself. The machine's own fonts are never used.

The fonts that ship measure text as Asciidoctor PDF does, each glyph cut down
to a whole thousandth of an em. A font a theme brings is measured as it is
drawn, so a line full to within about half a point can end one word earlier
than in Asciidoctor PDF.

`Helvetica`, `Times-Roman` and `Courier` need no catalog. Each is set in a face
that ships with the program, made from the whole Liberation fonts and as wide
as the named one, character for character, with Adobe's kerning and line
height. Greek, Cyrillic and Hebrew are set in it too. `Symbol` and
`ZapfDingbats` are reported and the family before them kept, unless a catalog
gives them files.

A build without the `stand-in-fonts` feature of `adocpdf-theme`, as the WASM
module is to be, does not carry those faces. Its host hands them in with the
request, by their file names, when a theme names one of the three; they are
held to the same limits as the fonts of a catalog. A face not handed in, or
refused, is reported once per family, and its text is set in the family the
default theme uses for it: Noto Serif for Helvetica and Times-Roman, M+ 1mn
for Courier.

The fonts `default-with-font-fallbacks` names ship with the command-line
program, behind the `fallback-fonts` feature of `adocpdf-theme`. A character
that no typeface of the theme has is set in DejaVu Sans where that has it, and
otherwise reported once, where it first appears.

A family a key names that no catalog has, a style a family lacks, and a file
that is not a font each stop the render, where text is set in them.

## What is reported

For a theme file of the author's, the report names, with the file and the line:

- a value that means nothing to its key;
- a variable no key before it has;
- an old name of a key, with the new one;
- a key the reference reads that has no effect here yet;
- a key nobody reads, unless a value uses it as a variable.

The keys of the themes that ship are never reported; the table below says once
what of them is not honoured.

## Limits

Theme and font files are read only from inside the project root, judged by
where a path resolves; an escaping path stops the render and names what asked
for it. A URL is never fetched. Only regular files are read.

Each file is read once per render, however many themes name it, and a font
file is parsed once, however many families name it. Applying a file counts
each time, though: once for every `!important` and every section theme that
applies it. What a render may cost is bounded by the limits below, each set
with `--limit NAME=VALUE`, which can be repeated. A count is digits; a size
is digits, optionally followed by `KiB` or `MiB`. No document and no theme
can change a limit.

Each limit, its default, and what it bounds:

- `reference-growth`, 1 MiB by default: text a document's attribute references add to it
- `reference-estimate`, 16 MiB by default: text they could stand for, judged before parsing
- `conditional-rounds`, 16 by default: times a document's conditionals are settled
- `theme-applications`, 256 by default: theme files a render applies
- `theme-text`, 8 MiB by default: text of the theme files a render applies
- `theme-file-text`, 4 MiB by default: text one theme file stands for once its aliases are repeated
- `theme-values`, 200,000 by default: values a render's themes apply
- `theme-terms`, 200,000 by default: terms of their expressions worked out
- `theme-stored`, 16 MiB by default: keys and values stored
- `theme-file-size`, 1 MiB by default: size of one theme file
- `theme-files`, 32 by default: files of one theme, with those it extends
- `theme-depth`, 64 by default: levels one theme file is nested
- `theme-events`, 100,000 by default: pieces of one theme file
- `theme-expression`, 1,000 by default: characters of one expression worked out
- `font-families`, 1,024 by default: families the catalogs of a render name
- `font-files`, 256 by default: font files a render reads
- `font-faces`, 256 by default: faces the themes of a render may set text in
- `font-fallbacks`, 16 by default: families a theme falls back on
- `font-file-size`, 32 MiB by default: size of one font file
- `font-total-size`, 128 MiB by default: size of every font file a render reads
- `toc-leader`, 100 by default: characters of `toc_dot_leader_content`

A theme past a limit is reported, naming the theme, the limit and the option
that raises it, and is replaced: the document's theme by the default theme,
and a section's theme by the theme the document is set in. What a refused
section theme spent stays counted, so that many section themes cannot each
spend a whole limit. A limit the default theme itself passes stops the
render. Three limits replace a value and not a theme: an expression past
`theme-expression` is reported and the value inherited kept, a leader past
`toc-leader` is reported and the shipped one kept, and fallbacks past
`font-fallbacks` are reported and the first used.

`font-faces` counts, when the themes are loaded, the four styles of every
family a key sets text in or a theme falls back on, and the last resort. The
default theme needs 9. The largest theme measured, the RISC-V theme, takes
578 values, 269 terms and 22 KB, and every theme that ships comes to 14 KiB
together.

These limits are differences from the reference, approved in
[asciidoctor-pdf-differences.md](asciidoctor-pdf-differences.md#a-renders-limits-can-be-configured).

## Every key

Every key Asciidoctor PDF 2.3.24 was seen to read, and what this program does
with it. "Honoured" means that setting it changes what is set:
`crates/adocpdf-cli/tests/theme_keys.rs` sets each such key in a theme and
finds a change, and `adocpdf-theme` checks that this table and what the program
reads agree. `scripts/reference/keys.sh` makes the list of keys.

| Key | Status |
|---|---|
| `abstract_first_line_font_color` | honoured |
| `abstract_first_line_font_style` | honoured |
| `abstract_first_line_text_transform` | honoured |
| `abstract_font_color` | honoured |
| `abstract_font_family` | honoured |
| `abstract_font_kerning` | honoured |
| `abstract_font_size` | honoured |
| `abstract_font_style` | honoured |
| `abstract_line_height` | honoured |
| `abstract_padding` | honoured |
| `abstract_text_align` | honoured |
| `abstract_text_transform` | honoured |
| `abstract_title_align` | an old name of `abstract_title_text_align`, read as it |
| `abstract_title_font_color` | honoured |
| `abstract_title_font_family` | honoured |
| `abstract_title_font_kerning` | honoured |
| `abstract_title_font_size` | honoured |
| `abstract_title_font_style` | honoured |
| `abstract_title_line_height` | not yet: read, but nothing changes with it |
| `abstract_title_text_align` | honoured |
| `abstract_title_text_transform` | honoured |
| `admonition_background_color` | honoured |
| `admonition_border_width` | honoured |
| `admonition_column_rule_color` | honoured |
| `admonition_column_rule_style` | honoured |
| `admonition_column_rule_width` | honoured |
| `admonition_font_color` | honoured |
| `admonition_font_family` | honoured |
| `admonition_font_kerning` | honoured |
| `admonition_font_size` | honoured |
| `admonition_font_style` | honoured |
| `admonition_icon_caution` | waits for images, which are not rendered yet |
| `admonition_icon_important` | waits for images, which are not rendered yet |
| `admonition_icon_note` | waits for images, which are not rendered yet |
| `admonition_icon_tip` | waits for images, which are not rendered yet |
| `admonition_icon_warning` | waits for images, which are not rendered yet |
| `admonition_image_width` | waits for images, which are not rendered yet |
| `admonition_label_caution_font_color` | honoured |
| `admonition_label_caution_font_family` | honoured |
| `admonition_label_caution_font_kerning` | honoured |
| `admonition_label_caution_font_size` | honoured |
| `admonition_label_caution_font_style` | honoured |
| `admonition_label_caution_line_height` | not yet: read, but nothing changes with it |
| `admonition_label_caution_text_transform` | honoured |
| `admonition_label_font_color` | honoured |
| `admonition_label_font_family` | honoured |
| `admonition_label_font_kerning` | honoured |
| `admonition_label_font_size` | honoured |
| `admonition_label_font_style` | honoured |
| `admonition_label_important_font_color` | honoured |
| `admonition_label_important_font_family` | honoured |
| `admonition_label_important_font_kerning` | honoured |
| `admonition_label_important_font_size` | honoured |
| `admonition_label_important_font_style` | honoured |
| `admonition_label_important_line_height` | not yet: read, but nothing changes with it |
| `admonition_label_important_text_transform` | honoured |
| `admonition_label_line_height` | not yet: read, but nothing changes with it |
| `admonition_label_min_width` | honoured |
| `admonition_label_note_font_color` | honoured |
| `admonition_label_note_font_family` | honoured |
| `admonition_label_note_font_kerning` | honoured |
| `admonition_label_note_font_size` | honoured |
| `admonition_label_note_font_style` | honoured |
| `admonition_label_note_line_height` | not yet: read, but nothing changes with it |
| `admonition_label_note_text_transform` | honoured |
| `admonition_label_padding` | honoured |
| `admonition_label_text_align` | not yet: read, but nothing changes with it |
| `admonition_label_text_transform` | honoured |
| `admonition_label_tip_font_color` | honoured |
| `admonition_label_tip_font_family` | honoured |
| `admonition_label_tip_font_kerning` | honoured |
| `admonition_label_tip_font_size` | honoured |
| `admonition_label_tip_font_style` | honoured |
| `admonition_label_tip_line_height` | not yet: read, but nothing changes with it |
| `admonition_label_tip_text_transform` | honoured |
| `admonition_label_vertical_align` | not yet: read, but nothing changes with it |
| `admonition_label_warning_font_color` | honoured |
| `admonition_label_warning_font_family` | honoured |
| `admonition_label_warning_font_kerning` | honoured |
| `admonition_label_warning_font_size` | honoured |
| `admonition_label_warning_font_style` | honoured |
| `admonition_label_warning_line_height` | not yet: read, but nothing changes with it |
| `admonition_label_warning_text_transform` | honoured |
| `admonition_line_height` | honoured |
| `admonition_padding` | honoured |
| `admonition_text_transform` | honoured |
| `base_border_color` | not yet |
| `base_border_radius` | not yet |
| `base_border_width` | not yet |
| `base_font_color` | honoured |
| `base_font_family` | honoured |
| `base_font_kerning` | honoured |
| `base_font_size` | honoured |
| `base_font_size_large` | not yet |
| `base_font_size_min` | honoured |
| `base_font_size_small` | not yet |
| `base_font_style` | honoured |
| `base_hyphens` | honoured |
| `base_line_height` | honoured |
| `base_line_height_length` | not yet |
| `base_text_align` | honoured |
| `base_text_decoration_width` | honoured |
| `block_anchor_top` | not yet |
| `block_margin_bottom` | honoured |
| `button_background_color` | waits for the UI macros, which are not rendered yet |
| `button_border_color` | waits for the UI macros, which are not rendered yet |
| `button_border_offset` | waits for the UI macros, which are not rendered yet |
| `button_border_radius` | waits for the UI macros, which are not rendered yet |
| `button_border_width` | waits for the UI macros, which are not rendered yet |
| `button_content` | waits for the UI macros, which are not rendered yet |
| `button_font_color` | waits for the UI macros, which are not rendered yet |
| `button_font_family` | waits for the UI macros, which are not rendered yet |
| `button_font_size` | waits for the UI macros, which are not rendered yet |
| `button_font_style` | waits for the UI macros, which are not rendered yet |
| `callout_list_font_color` | waits for `fix-callouts-and-list-markers` |
| `callout_list_font_family` | waits for `fix-callouts-and-list-markers` |
| `callout_list_font_kerning` | waits for `fix-callouts-and-list-markers` |
| `callout_list_font_size` | waits for `fix-callouts-and-list-markers` |
| `callout_list_font_style` | waits for `fix-callouts-and-list-markers` |
| `callout_list_item_spacing` | waits for `fix-callouts-and-list-markers` |
| `callout_list_line_height` | waits for `fix-callouts-and-list-markers` |
| `callout_list_margin_top_after_code` | waits for `fix-callouts-and-list-markers` |
| `callout_list_marker_font_color` | waits for `fix-callouts-and-list-markers` |
| `callout_list_text_transform` | waits for `fix-callouts-and-list-markers` |
| `caption_align` | honoured |
| `caption_background_color` | not yet: read, but nothing changes with it |
| `caption_font_color` | honoured |
| `caption_font_family` | honoured |
| `caption_font_kerning` | honoured |
| `caption_font_size` | honoured |
| `caption_font_style` | honoured |
| `caption_line_height` | honoured |
| `caption_margin_inside` | honoured |
| `caption_margin_outside` | honoured |
| `caption_text_align` | honoured |
| `caption_text_decoration` | not yet: read, but nothing changes with it |
| `caption_text_transform` | honoured |
| `code_background_color` | honoured |
| `code_border_color` | honoured |
| `code_border_radius` | honoured |
| `code_border_style` | honoured |
| `code_border_width` | honoured |
| `code_caption_align` | an old name of `code_caption_text_align`, read as it |
| `code_caption_background_color` | waits for `fix-captions-titles-and-outline` |
| `code_caption_end` | waits for `fix-captions-titles-and-outline` |
| `code_caption_font_color` | waits for `fix-captions-titles-and-outline` |
| `code_caption_font_family` | waits for `fix-captions-titles-and-outline` |
| `code_caption_font_kerning` | waits for `fix-captions-titles-and-outline` |
| `code_caption_font_size` | waits for `fix-captions-titles-and-outline` |
| `code_caption_font_style` | waits for `fix-captions-titles-and-outline` |
| `code_caption_line_height` | waits for `fix-captions-titles-and-outline` |
| `code_caption_margin_inside` | waits for `fix-captions-titles-and-outline` |
| `code_caption_margin_outside` | waits for `fix-captions-titles-and-outline` |
| `code_caption_text_align` | waits for `fix-captions-titles-and-outline` |
| `code_caption_text_transform` | waits for `fix-captions-titles-and-outline` |
| `code_font_color` | honoured |
| `code_font_family` | honoured |
| `code_font_kerning` | honoured |
| `code_font_size` | honoured |
| `code_font_style` | honoured |
| `code_highlight_background_color` | waits for source highlighting, which is not done yet |
| `code_line_gap` | not yet |
| `code_line_height` | honoured |
| `code_linenum_font_color` | waits for source highlighting, which is not done yet |
| `code_padding` | honoured |
| `code_text_transform` | not yet: read, but nothing changes with it |
| `codespan_background_color` | honoured |
| `codespan_border_color` | not yet |
| `codespan_border_offset` | not yet |
| `codespan_border_radius` | not yet |
| `codespan_border_width` | honoured |
| `codespan_font_color` | honoured |
| `codespan_font_family` | honoured |
| `codespan_font_kerning` | honoured |
| `codespan_font_size` | honoured |
| `codespan_font_style` | honoured |
| `codespan_line_height` | not yet: read, but nothing changes with it |
| `codespan_text_transform` | honoured |
| `conum_font_color` | waits for `fix-callouts-and-list-markers` |
| `conum_font_family` | waits for `fix-callouts-and-list-markers` |
| `conum_font_kerning` | waits for `fix-callouts-and-list-markers` |
| `conum_font_size` | waits for `fix-callouts-and-list-markers` |
| `conum_font_style` | waits for `fix-callouts-and-list-markers` |
| `conum_glyphs` | waits for `fix-callouts-and-list-markers` |
| `conum_line_height` | waits for `fix-callouts-and-list-markers` |
| `conum_text_transform` | waits for `fix-callouts-and-list-markers` |
| `description_list_description_indent` | honoured |
| `description_list_term_font_color` | honoured |
| `description_list_term_font_family` | honoured |
| `description_list_term_font_kerning` | honoured |
| `description_list_term_font_size` | honoured |
| `description_list_term_font_style` | honoured |
| `description_list_term_line_height` | honoured |
| `description_list_term_spacing` | honoured |
| `description_list_term_text_transform` | honoured |
| `example_background_color` | honoured |
| `example_border_color` | honoured |
| `example_border_radius` | honoured |
| `example_border_style` | honoured |
| `example_border_width` | honoured |
| `example_caption_align` | an old name of `example_caption_text_align`, read as it |
| `example_caption_background_color` | waits for `fix-captions-titles-and-outline` |
| `example_caption_end` | waits for `fix-captions-titles-and-outline` |
| `example_caption_font_color` | waits for `fix-captions-titles-and-outline` |
| `example_caption_font_family` | waits for `fix-captions-titles-and-outline` |
| `example_caption_font_kerning` | waits for `fix-captions-titles-and-outline` |
| `example_caption_font_size` | waits for `fix-captions-titles-and-outline` |
| `example_caption_font_style` | waits for `fix-captions-titles-and-outline` |
| `example_caption_line_height` | waits for `fix-captions-titles-and-outline` |
| `example_caption_margin_inside` | waits for `fix-captions-titles-and-outline` |
| `example_caption_margin_outside` | waits for `fix-captions-titles-and-outline` |
| `example_caption_text_align` | waits for `fix-captions-titles-and-outline` |
| `example_caption_text_transform` | waits for `fix-captions-titles-and-outline` |
| `example_font_color` | honoured |
| `example_font_family` | honoured |
| `example_font_kerning` | honoured |
| `example_font_size` | honoured |
| `example_font_style` | honoured |
| `example_line_height` | honoured |
| `example_padding` | honoured |
| `example_text_transform` | honoured |
| `footer_background_color` | honoured |
| `footer_background_image` | waits for images, which are not rendered yet |
| `footer_border_color` | honoured |
| `footer_border_style` | honoured |
| `footer_border_width` | honoured |
| `footer_column_rule_spacing` | waits for `theme-running-content` |
| `footer_column_rule_style` | waits for `theme-running-content` |
| `footer_column_rule_width` | waits for `theme-running-content` |
| `footer_columns` | waits for `theme-running-content` |
| `footer_content_margin` | waits for `theme-running-content` |
| `footer_font_color` | honoured |
| `footer_font_family` | honoured |
| `footer_font_kerning` | honoured |
| `footer_font_size` | honoured |
| `footer_font_style` | honoured |
| `footer_height` | honoured |
| `footer_image_vertical_align` | waits for images, which are not rendered yet |
| `footer_line_height` | honoured |
| `footer_margin` | waits for `theme-running-content` |
| `footer_padding` | honoured |
| `footer_recto_center_content` | waits for `theme-running-content` |
| `footer_recto_columns` | waits for `theme-running-content` |
| `footer_recto_content_margin` | waits for `theme-running-content` |
| `footer_recto_left_content` | waits for `theme-running-content` |
| `footer_recto_margin` | waits for `theme-running-content` |
| `footer_recto_padding` | waits for `theme-running-content` |
| `footer_recto_right_content` | waits for `theme-running-content` |
| `footer_recto_right_font_color` | waits for `theme-running-content` |
| `footer_recto_right_font_family` | waits for `theme-running-content` |
| `footer_recto_right_font_kerning` | waits for `theme-running-content` |
| `footer_recto_right_font_size` | waits for `theme-running-content` |
| `footer_recto_right_font_style` | waits for `theme-running-content` |
| `footer_recto_right_line_height` | waits for `theme-running-content` |
| `footer_recto_right_text_transform` | waits for `theme-running-content` |
| `footer_sectlevels` | waits for `theme-running-content` |
| `footer_text_transform` | waits for `theme-running-content` |
| `footer_title_style` | waits for `theme-running-content` |
| `footer_verso_center_content` | waits for `theme-running-content` |
| `footer_verso_columns` | waits for `theme-running-content` |
| `footer_verso_content_margin` | waits for `theme-running-content` |
| `footer_verso_left_content` | waits for `theme-running-content` |
| `footer_verso_left_font_color` | waits for `theme-running-content` |
| `footer_verso_left_font_family` | waits for `theme-running-content` |
| `footer_verso_left_font_kerning` | waits for `theme-running-content` |
| `footer_verso_left_font_size` | waits for `theme-running-content` |
| `footer_verso_left_font_style` | waits for `theme-running-content` |
| `footer_verso_left_line_height` | waits for `theme-running-content` |
| `footer_verso_left_text_transform` | waits for `theme-running-content` |
| `footer_verso_margin` | waits for `theme-running-content` |
| `footer_verso_padding` | waits for `theme-running-content` |
| `footer_verso_right_content` | waits for `theme-running-content` |
| `footer_vertical_align` | honoured |
| `footnotes_font_color` | waits for footnotes, which are not rendered yet |
| `footnotes_font_family` | waits for footnotes, which are not rendered yet |
| `footnotes_font_kerning` | waits for footnotes, which are not rendered yet |
| `footnotes_font_size` | waits for footnotes, which are not rendered yet |
| `footnotes_font_style` | waits for footnotes, which are not rendered yet |
| `footnotes_item_spacing` | waits for footnotes, which are not rendered yet |
| `footnotes_line_height` | waits for footnotes, which are not rendered yet |
| `footnotes_margin_top` | waits for footnotes, which are not rendered yet |
| `footnotes_text_transform` | waits for footnotes, which are not rendered yet |
| `header_font_size` | waits for `theme-running-content` |
| `header_height` | waits for `theme-running-content` |
| `header_line_height` | waits for `theme-running-content` |
| `header_vertical_align` | waits for `theme-running-content` |
| `heading_chapter_break_before` | waits for `theme-running-content` |
| `heading_font_color` | honoured |
| `heading_font_family` | honoured |
| `heading_font_kerning` | honoured |
| `heading_font_style` | honoured |
| `heading_h1_border_width` | not yet |
| `heading_h1_font_color` | honoured |
| `heading_h1_font_family` | honoured |
| `heading_h1_font_kerning` | honoured |
| `heading_h1_font_size` | honoured |
| `heading_h1_font_style` | honoured |
| `heading_h1_line_height` | honoured |
| `heading_h1_margin_bottom` | honoured |
| `heading_h1_margin_page_top` | not yet: read, but nothing changes with it |
| `heading_h1_padding` | not yet |
| `heading_h1_text_align` | honoured |
| `heading_h1_text_decoration` | not yet: read, but nothing changes with it |
| `heading_h1_text_transform` | honoured |
| `heading_h2_border_width` | not yet |
| `heading_h2_font_color` | honoured |
| `heading_h2_font_family` | honoured |
| `heading_h2_font_kerning` | honoured |
| `heading_h2_font_size` | honoured |
| `heading_h2_font_style` | honoured |
| `heading_h2_line_height` | honoured |
| `heading_h2_margin_bottom` | honoured |
| `heading_h2_margin_page_top` | not yet: read, but nothing changes with it |
| `heading_h2_margin_top` | honoured |
| `heading_h2_padding` | not yet |
| `heading_h2_text_align` | honoured |
| `heading_h2_text_decoration` | not yet: read, but nothing changes with it |
| `heading_h2_text_transform` | honoured |
| `heading_h3_border_width` | not yet |
| `heading_h3_font_color` | honoured |
| `heading_h3_font_family` | honoured |
| `heading_h3_font_kerning` | honoured |
| `heading_h3_font_size` | honoured |
| `heading_h3_font_style` | honoured |
| `heading_h3_line_height` | honoured |
| `heading_h3_margin_bottom` | honoured |
| `heading_h3_margin_top` | honoured |
| `heading_h3_padding` | not yet |
| `heading_h3_text_align` | honoured |
| `heading_h3_text_decoration` | not yet: read, but nothing changes with it |
| `heading_h3_text_transform` | honoured |
| `heading_h4_border_width` | not yet |
| `heading_h4_font_color` | honoured |
| `heading_h4_font_family` | honoured |
| `heading_h4_font_kerning` | honoured |
| `heading_h4_font_size` | honoured |
| `heading_h4_font_style` | honoured |
| `heading_h4_line_height` | honoured |
| `heading_h4_margin_bottom` | honoured |
| `heading_h4_margin_top` | honoured |
| `heading_h4_padding` | not yet |
| `heading_h4_text_align` | honoured |
| `heading_h4_text_decoration` | not yet: read, but nothing changes with it |
| `heading_h4_text_transform` | honoured |
| `heading_h5_border_width` | not yet |
| `heading_h5_font_color` | honoured |
| `heading_h5_font_family` | honoured |
| `heading_h5_font_kerning` | honoured |
| `heading_h5_font_size` | honoured |
| `heading_h5_font_style` | honoured |
| `heading_h5_line_height` | honoured |
| `heading_h5_margin_bottom` | honoured |
| `heading_h5_margin_top` | honoured |
| `heading_h5_padding` | not yet |
| `heading_h5_text_align` | honoured |
| `heading_h5_text_decoration` | not yet: read, but nothing changes with it |
| `heading_h5_text_transform` | honoured |
| `heading_h6_border_width` | not yet |
| `heading_h6_font_color` | honoured |
| `heading_h6_font_family` | honoured |
| `heading_h6_font_kerning` | honoured |
| `heading_h6_font_size` | honoured |
| `heading_h6_font_style` | honoured |
| `heading_h6_line_height` | honoured |
| `heading_h6_margin_bottom` | honoured |
| `heading_h6_margin_top` | honoured |
| `heading_h6_padding` | not yet |
| `heading_h6_text_align` | honoured |
| `heading_h6_text_decoration` | not yet: read, but nothing changes with it |
| `heading_h6_text_transform` | honoured |
| `heading_line_height` | honoured |
| `heading_margin_bottom` | honoured |
| `heading_margin_page_top` | not yet: read, but nothing changes with it |
| `heading_margin_top` | honoured |
| `heading_min_height_after` | honoured |
| `heading_part_break_after` | waits for `theme-running-content` |
| `heading_part_break_before` | waits for `theme-running-content` |
| `heading_text_align` | honoured |
| `heading_text_decoration` | not yet: read, but nothing changes with it |
| `heading_text_transform` | honoured |
| `horizontal_rhythm` | not yet |
| `image_align` | waits for images, which are not rendered yet |
| `image_alt_content` | waits for images, which are not rendered yet |
| `image_border_color` | waits for images, which are not rendered yet |
| `image_border_fit` | waits for images, which are not rendered yet |
| `image_border_width` | waits for images, which are not rendered yet |
| `image_caption_align` | an old name of `image_caption_text_align`, read as it |
| `image_caption_background_color` | waits for images, which are not rendered yet |
| `image_caption_end` | waits for images, which are not rendered yet |
| `image_caption_font_color` | waits for images, which are not rendered yet |
| `image_caption_font_family` | waits for images, which are not rendered yet |
| `image_caption_font_kerning` | waits for images, which are not rendered yet |
| `image_caption_font_size` | waits for images, which are not rendered yet |
| `image_caption_font_style` | waits for images, which are not rendered yet |
| `image_caption_line_height` | waits for images, which are not rendered yet |
| `image_caption_margin_inside` | waits for images, which are not rendered yet |
| `image_caption_margin_outside` | waits for images, which are not rendered yet |
| `image_caption_max_width` | waits for images, which are not rendered yet |
| `image_caption_text_align` | waits for images, which are not rendered yet |
| `image_caption_text_transform` | waits for images, which are not rendered yet |
| `image_float_gap` | waits for images, which are not rendered yet |
| `image_width` | waits for images, which are not rendered yet |
| `index_column_gap` | waits for the index, which is not rendered yet |
| `index_columns` | waits for the index, which is not rendered yet |
| `kbd_background_color` | waits for the UI macros, which are not rendered yet |
| `kbd_border_color` | waits for the UI macros, which are not rendered yet |
| `kbd_border_offset` | waits for the UI macros, which are not rendered yet |
| `kbd_border_radius` | waits for the UI macros, which are not rendered yet |
| `kbd_border_width` | waits for the UI macros, which are not rendered yet |
| `kbd_font_color` | waits for the UI macros, which are not rendered yet |
| `kbd_font_family` | waits for the UI macros, which are not rendered yet |
| `kbd_font_size` | waits for the UI macros, which are not rendered yet |
| `kbd_font_style` | waits for the UI macros, which are not rendered yet |
| `kbd_separator` | waits for the UI macros, which are not rendered yet |
| `link_background_color` | not yet: a link is set as the text around it |
| `link_border_offset` | not yet: a link is set as the text around it |
| `link_font_color` | not yet: a link is set as the text around it |
| `link_font_family` | not yet: a link is set as the text around it |
| `link_font_size` | not yet: a link is set as the text around it |
| `link_font_style` | not yet: a link is set as the text around it |
| `link_text_decoration` | not yet: a link is set as the text around it |
| `link_text_decoration_color` | not yet: a link is set as the text around it |
| `link_text_decoration_width` | not yet: a link is set as the text around it |
| `list_indent` | honoured |
| `list_item_spacing` | honoured |
| `list_marker_font_color` | honoured |
| `list_text_align` | honoured |
| `mark_background_color` | honoured |
| `mark_border_offset` | honoured |
| `mark_font_color` | honoured |
| `mark_font_style` | honoured |
| `menu_caret_content` | waits for the UI macros, which are not rendered yet |
| `menu_font_color` | waits for the UI macros, which are not rendered yet |
| `menu_font_family` | waits for the UI macros, which are not rendered yet |
| `menu_font_size` | waits for the UI macros, which are not rendered yet |
| `menu_font_style` | waits for the UI macros, which are not rendered yet |
| `olist_marker_font_color` | honoured |
| `olist_marker_font_family` | honoured |
| `olist_marker_font_size` | honoured |
| `olist_marker_font_style` | honoured |
| `olist_marker_line_height` | honoured |
| `page_background_color` | honoured |
| `page_background_image_recto` | waits for images, which are not rendered yet |
| `page_background_image_verso` | waits for images, which are not rendered yet |
| `page_column_gap` | waits for `theme-running-content` |
| `page_columns` | waits for `theme-running-content` |
| `page_initial_zoom` | waits for `fix-captions-titles-and-outline` |
| `page_layout` | honoured |
| `page_margin` | honoured |
| `page_margin_inner` | waits for `theme-running-content` |
| `page_margin_outer` | waits for `theme-running-content` |
| `page_margin_rotated` | waits for `theme-running-content` |
| `page_mode` | waits for `fix-captions-titles-and-outline` |
| `page_numbering_start_at` | waits for `theme-running-content` |
| `page_size` | honoured |
| `prose_margin_bottom` | honoured |
| `prose_margin_inner` | honoured |
| `prose_text_indent` | honoured |
| `prose_text_indent_inner` | not yet: read, but nothing changes with it |
| `quote_background_color` | honoured |
| `quote_border_color` | honoured |
| `quote_border_left_width` | honoured |
| `quote_border_width` | not yet: read, but nothing changes with it |
| `quote_cite_font_color` | honoured |
| `quote_cite_font_family` | honoured |
| `quote_cite_font_kerning` | honoured |
| `quote_cite_font_size` | honoured |
| `quote_cite_font_style` | honoured |
| `quote_cite_line_height` | honoured |
| `quote_cite_text_transform` | honoured |
| `quote_font_color` | honoured |
| `quote_font_family` | honoured |
| `quote_font_kerning` | honoured |
| `quote_font_size` | honoured |
| `quote_font_style` | honoured |
| `quote_line_height` | honoured |
| `quote_padding` | honoured |
| `quote_text_transform` | honoured |
| `quotes` | not yet |
| `role_big_font_size` | honoured |
| `role_lead_font_size` | honoured |
| `role_line-through_font_style` | not yet: read, but nothing changes with it |
| `role_line-through_text_decoration` | not yet: read, but nothing changes with it |
| `role_small_font_size` | honoured |
| `role_subtitle_font_color` | not yet: read, but nothing changes with it |
| `role_subtitle_font_size` | not yet: read, but nothing changes with it |
| `role_subtitle_font_style` | not yet: read, but nothing changes with it |
| `role_subtitle_text_decoration` | not yet: read, but nothing changes with it |
| `role_underline_font_style` | honoured |
| `role_underline_text_decoration` | honoured |
| `role_unresolved_font_color` | not yet |
| `running_content_start_at` | waits for `theme-running-content` |
| `section_indent` | waits for `theme-running-content` |
| `sidebar_background_color` | honoured |
| `sidebar_border_color` | honoured |
| `sidebar_border_radius` | honoured |
| `sidebar_border_style` | honoured |
| `sidebar_border_width` | honoured |
| `sidebar_font_color` | honoured |
| `sidebar_font_family` | honoured |
| `sidebar_font_kerning` | honoured |
| `sidebar_font_size` | honoured |
| `sidebar_font_style` | honoured |
| `sidebar_line_height` | honoured |
| `sidebar_padding` | honoured |
| `sidebar_text_transform` | honoured |
| `sidebar_title_align` | an old name of `sidebar_title_text_align`, read as it |
| `sidebar_title_font_color` | honoured |
| `sidebar_title_font_family` | honoured |
| `sidebar_title_font_kerning` | honoured |
| `sidebar_title_font_size` | honoured |
| `sidebar_title_font_style` | honoured |
| `sidebar_title_line_height` | not yet: read, but nothing changes with it |
| `sidebar_title_text_align` | honoured |
| `sidebar_title_text_transform` | honoured |
| `svg_fallback_font_family` | waits for images, which are not rendered yet |
| `svg_font_family` | waits for images, which are not rendered yet |
| `table_align` | waits for tables, which are not rendered yet |
| `table_asciidoc_cell_style` | waits for tables, which are not rendered yet |
| `table_background_color` | waits for tables, which are not rendered yet |
| `table_body_background_color` | waits for tables, which are not rendered yet |
| `table_body_stripe_background_color` | waits for tables, which are not rendered yet |
| `table_border_color` | waits for tables, which are not rendered yet |
| `table_border_style` | waits for tables, which are not rendered yet |
| `table_border_width` | waits for tables, which are not rendered yet |
| `table_caption_align` | an old name of `table_caption_text_align`, read as it |
| `table_caption_background_color` | waits for tables, which are not rendered yet |
| `table_caption_end` | waits for tables, which are not rendered yet |
| `table_caption_font_color` | waits for tables, which are not rendered yet |
| `table_caption_font_family` | waits for tables, which are not rendered yet |
| `table_caption_font_kerning` | waits for tables, which are not rendered yet |
| `table_caption_font_size` | waits for tables, which are not rendered yet |
| `table_caption_font_style` | waits for tables, which are not rendered yet |
| `table_caption_line_height` | waits for tables, which are not rendered yet |
| `table_caption_margin_inside` | waits for tables, which are not rendered yet |
| `table_caption_margin_outside` | waits for tables, which are not rendered yet |
| `table_caption_max_width` | waits for tables, which are not rendered yet |
| `table_caption_text_align` | waits for tables, which are not rendered yet |
| `table_caption_text_transform` | waits for tables, which are not rendered yet |
| `table_cell_line_height` | waits for tables, which are not rendered yet |
| `table_cell_padding` | waits for tables, which are not rendered yet |
| `table_font_color` | waits for tables, which are not rendered yet |
| `table_font_family` | waits for tables, which are not rendered yet |
| `table_font_kerning` | waits for tables, which are not rendered yet |
| `table_font_size` | waits for tables, which are not rendered yet |
| `table_font_style` | waits for tables, which are not rendered yet |
| `table_foot_background_color` | waits for tables, which are not rendered yet |
| `table_foot_font_color` | waits for tables, which are not rendered yet |
| `table_foot_font_family` | waits for tables, which are not rendered yet |
| `table_foot_font_size` | waits for tables, which are not rendered yet |
| `table_foot_font_style` | waits for tables, which are not rendered yet |
| `table_grid_color` | waits for tables, which are not rendered yet |
| `table_grid_style` | waits for tables, which are not rendered yet |
| `table_grid_width` | waits for tables, which are not rendered yet |
| `table_head_background_color` | waits for tables, which are not rendered yet |
| `table_head_border_bottom_color` | waits for tables, which are not rendered yet |
| `table_head_border_bottom_style` | waits for tables, which are not rendered yet |
| `table_head_border_bottom_width` | waits for tables, which are not rendered yet |
| `table_head_cell_padding` | waits for tables, which are not rendered yet |
| `table_head_font_color` | waits for tables, which are not rendered yet |
| `table_head_font_family` | waits for tables, which are not rendered yet |
| `table_head_font_kerning` | waits for tables, which are not rendered yet |
| `table_head_font_size` | waits for tables, which are not rendered yet |
| `table_head_font_style` | waits for tables, which are not rendered yet |
| `table_head_line_height` | waits for tables, which are not rendered yet |
| `table_head_text_transform` | waits for tables, which are not rendered yet |
| `table_header_cell_background_color` | waits for tables, which are not rendered yet |
| `table_header_cell_font_color` | waits for tables, which are not rendered yet |
| `table_header_cell_font_family` | waits for tables, which are not rendered yet |
| `table_header_cell_font_kerning` | waits for tables, which are not rendered yet |
| `table_header_cell_font_size` | waits for tables, which are not rendered yet |
| `table_header_cell_font_style` | waits for tables, which are not rendered yet |
| `table_header_cell_line_height` | waits for tables, which are not rendered yet |
| `table_header_cell_text_transform` | waits for tables, which are not rendered yet |
| `table_line_height` | waits for tables, which are not rendered yet |
| `table_text_transform` | waits for tables, which are not rendered yet |
| `thematic_break_border_color` | honoured |
| `thematic_break_border_style` | honoured |
| `thematic_break_border_width` | honoured |
| `thematic_break_margin_top` | not yet |
| `thematic_break_padding` | honoured |
| `title_page` | not yet |
| `title_page_authors_content` | not yet |
| `title_page_authors_content_name_only` | not yet |
| `title_page_authors_content_with_email` | not yet |
| `title_page_authors_content_with_url` | not yet |
| `title_page_authors_delimiter` | not yet |
| `title_page_authors_display` | honoured |
| `title_page_authors_font_color` | honoured |
| `title_page_authors_font_family` | honoured |
| `title_page_authors_font_kerning` | honoured |
| `title_page_authors_font_size` | honoured |
| `title_page_authors_font_style` | honoured |
| `title_page_authors_line_height` | honoured |
| `title_page_authors_margin_bottom` | honoured |
| `title_page_authors_margin_left` | honoured |
| `title_page_authors_margin_right` | honoured |
| `title_page_authors_margin_top` | honoured |
| `title_page_authors_text_transform` | honoured |
| `title_page_background_color` | honoured |
| `title_page_font_color` | honoured |
| `title_page_font_family` | honoured |
| `title_page_font_kerning` | honoured |
| `title_page_font_size` | honoured |
| `title_page_font_style` | honoured |
| `title_page_line_height` | honoured |
| `title_page_logo_align` | waits for images, which are not rendered yet |
| `title_page_logo_display` | waits for images, which are not rendered yet |
| `title_page_logo_image` | waits for images, which are not rendered yet |
| `title_page_logo_margin_left` | waits for images, which are not rendered yet |
| `title_page_logo_margin_right` | waits for images, which are not rendered yet |
| `title_page_logo_top` | waits for images, which are not rendered yet |
| `title_page_revision_delimiter` | not yet |
| `title_page_revision_display` | honoured |
| `title_page_revision_font_color` | honoured |
| `title_page_revision_font_family` | honoured |
| `title_page_revision_font_kerning` | honoured |
| `title_page_revision_font_size` | honoured |
| `title_page_revision_font_style` | honoured |
| `title_page_revision_line_height` | honoured |
| `title_page_revision_margin_bottom` | not yet: read, but nothing changes with it |
| `title_page_revision_margin_left` | honoured |
| `title_page_revision_margin_right` | honoured |
| `title_page_revision_margin_top` | honoured |
| `title_page_revision_text_transform` | honoured |
| `title_page_subtitle_display` | honoured |
| `title_page_subtitle_font_color` | honoured |
| `title_page_subtitle_font_family` | honoured |
| `title_page_subtitle_font_kerning` | honoured |
| `title_page_subtitle_font_size` | honoured |
| `title_page_subtitle_font_style` | honoured |
| `title_page_subtitle_line_height` | honoured |
| `title_page_subtitle_margin_bottom` | honoured |
| `title_page_subtitle_margin_left` | honoured |
| `title_page_subtitle_margin_right` | honoured |
| `title_page_subtitle_margin_top` | honoured |
| `title_page_subtitle_text_transform` | honoured |
| `title_page_text_align` | honoured |
| `title_page_text_transform` | honoured |
| `title_page_title_display` | honoured |
| `title_page_title_font_color` | honoured |
| `title_page_title_font_family` | honoured |
| `title_page_title_font_kerning` | honoured |
| `title_page_title_font_size` | honoured |
| `title_page_title_font_style` | honoured |
| `title_page_title_line_height` | honoured |
| `title_page_title_margin_bottom` | honoured |
| `title_page_title_margin_left` | honoured |
| `title_page_title_margin_right` | honoured |
| `title_page_title_margin_top` | honoured |
| `title_page_title_text_transform` | honoured |
| `title_page_title_top` | honoured |
| `toc_break_after` | waits for `theme-running-content` |
| `toc_dot_leader_content` | honoured |
| `toc_dot_leader_font_color` | honoured |
| `toc_dot_leader_font_size` | honoured |
| `toc_dot_leader_font_style` | honoured |
| `toc_dot_leader_levels` | honoured |
| `toc_font_color` | honoured |
| `toc_font_family` | honoured |
| `toc_font_kerning` | honoured |
| `toc_font_size` | honoured |
| `toc_font_style` | honoured |
| `toc_h1_font_color` | honoured |
| `toc_h1_font_family` | honoured |
| `toc_h1_font_kerning` | honoured |
| `toc_h1_font_size` | honoured |
| `toc_h1_font_style` | honoured |
| `toc_h1_line_height` | honoured |
| `toc_h1_text_decoration` | not yet: read, but nothing changes with it |
| `toc_h1_text_transform` | not yet: read, but nothing changes with it |
| `toc_h2_font_color` | honoured |
| `toc_h2_font_family` | honoured |
| `toc_h2_font_kerning` | honoured |
| `toc_h2_font_size` | honoured |
| `toc_h2_font_style` | honoured |
| `toc_h2_line_height` | honoured |
| `toc_h2_text_decoration` | not yet: read, but nothing changes with it |
| `toc_h2_text_transform` | not yet: read, but nothing changes with it |
| `toc_h3_font_color` | honoured |
| `toc_h3_font_family` | honoured |
| `toc_h3_font_kerning` | honoured |
| `toc_h3_font_size` | honoured |
| `toc_h3_font_style` | honoured |
| `toc_h3_line_height` | honoured |
| `toc_h3_text_decoration` | not yet: read, but nothing changes with it |
| `toc_h3_text_transform` | not yet: read, but nothing changes with it |
| `toc_hanging_indent` | honoured |
| `toc_indent` | honoured |
| `toc_line_height` | honoured |
| `toc_margin_top` | honoured |
| `toc_text_decoration` | not yet: read, but nothing changes with it |
| `toc_text_transform` | not yet: read, but nothing changes with it |
| `toc_title_font_color` | honoured |
| `toc_title_font_family` | honoured |
| `toc_title_font_kerning` | honoured |
| `toc_title_font_size` | honoured |
| `toc_title_font_style` | honoured |
| `toc_title_line_height` | honoured |
| `toc_title_text_align` | honoured |
| `toc_title_text_transform` | honoured |
| `ulist_marker_checked_content` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_checked_font_color` | honoured |
| `ulist_marker_checked_font_family` | honoured |
| `ulist_marker_checked_font_size` | honoured |
| `ulist_marker_checked_font_style` | honoured |
| `ulist_marker_checked_line_height` | honoured |
| `ulist_marker_circle_content` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_circle_font_color` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_circle_font_family` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_circle_font_size` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_circle_font_style` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_circle_line_height` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_disc_content` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_disc_font_color` | honoured |
| `ulist_marker_disc_font_family` | honoured |
| `ulist_marker_disc_font_size` | honoured |
| `ulist_marker_disc_font_style` | honoured |
| `ulist_marker_disc_line_height` | honoured |
| `ulist_marker_font_color` | honoured |
| `ulist_marker_font_family` | honoured |
| `ulist_marker_font_size` | honoured |
| `ulist_marker_font_style` | honoured |
| `ulist_marker_line_height` | honoured |
| `ulist_marker_none_content` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_none_font_color` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_none_font_family` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_none_font_size` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_none_font_style` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_none_line_height` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_square_content` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_square_font_color` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_square_font_family` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_square_font_size` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_square_font_style` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_square_line_height` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_unchecked_content` | waits for `fix-callouts-and-list-markers` |
| `ulist_marker_unchecked_font_color` | honoured |
| `ulist_marker_unchecked_font_family` | honoured |
| `ulist_marker_unchecked_font_size` | honoured |
| `ulist_marker_unchecked_font_style` | honoured |
| `ulist_marker_unchecked_line_height` | honoured |
| `verse_background_color` | honoured |
| `verse_border_color` | honoured |
| `verse_border_left_width` | honoured |
| `verse_border_width` | not yet: read, but nothing changes with it |
| `verse_cite_font_color` | honoured |
| `verse_cite_font_family` | honoured |
| `verse_cite_font_kerning` | honoured |
| `verse_cite_font_size` | honoured |
| `verse_cite_font_style` | honoured |
| `verse_cite_line_height` | honoured |
| `verse_cite_text_transform` | honoured |
| `verse_font_color` | honoured |
| `verse_font_family` | honoured |
| `verse_font_kerning` | honoured |
| `verse_font_size` | honoured |
| `verse_font_style` | honoured |
| `verse_line_height` | honoured |
| `verse_padding` | honoured |
| `verse_text_transform` | honoured |
| `vertical_rhythm` | not yet |
