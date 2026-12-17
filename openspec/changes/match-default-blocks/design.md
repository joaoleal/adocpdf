## Context

Rendered by both programs on 2026-12-17 (Asciidoctor PDF 2.3.24; ours at
`939d3f6`), one page holding each block:

| Block | Ours | Reference |
|---|---|---|
| `TIP: One line.` | "TIP" above the text, a grey rule at the left edge | "TIP" at the left, rule, text at its right |
| titled note | title above everything | title in the right column, as a caption |
| `term:: text` | on one line, wrapped lines far apart | term in bold; text below, 15 pt in |
| quotation | indented; attribution italic, close | grey rule, 13 pt text, attribution 9 pt in grey |
| verse | the same as a quotation | the same as its quotation, lines kept |
| listing | no box, wide gaps | box, 11 pt, line height 1.25 |
| `%autofit` | reported | text made smaller |
| `'''` | a short line in the middle | the whole width, in `EEEEEE` |
| abstract's title | bold italic at the left | bold, centred |

**From the default theme.** Example: border 0.75 `EEEEEE`, radius 4, padding 12.
Sidebar: `EEEEEE`, border `E1E1E1`, padding 12 and 15, title 13 bold centred.
Admonition: rule 0.5 `EEEEEE`, padding 4 and 12. List: indent 18, spacing 6.
Term spacing 3. Callout list: −6 above it after code.

**Read in the converter.** The label's column is as wide as the label, or
`label_min_width`. A term moves on where fewer lines are left than it needs with
the first of its description. A code block drops `autofit` text to
`code_font_size_min` or `base_font_size_min`. The edges of a box at a page's end
are drawn as dashes; the colour and dash are **unverified** and task 1.1 records
them.

**Verified in the spike** (Typst 0.15.1): a two-column grid with a
`grid.vline` gives the label, rule and text; a double border is two nested
boxes.

**Unverified:** a grid's rule across a page's end; `measure` on a long listing in reasonable
time. Tasks say where each is settled.

## Goals / Non-Goals

**Goals.** The reference's blocks, through keys alone.

**Non-Goals.** See the proposal.

## Decisions

**D1. `BoxStyle` in core**: background, border by side, radius, padding, each
checked. With `TextStyle` it makes the style of each block. One function in the
emitter draws any box, so that `border_style` works the same everywhere.

**D2. Admonitions are a grid** of two columns, the first as wide as the label.
The label is set once and centred in the block's height on its first page.
Typst's `table` is not used, so that a screen reader is not told of a table.

**D3. Long lines** are broken by `fix-callouts-and-list-markers`. The box gives
them its inner width; nothing else changes.

**D4. Autofit** divides the width by the longest line's and rounds down as the
reference does, with its least size.

**D5. Terms** are kept with the first line of their description by the same means
as headings in `match-default-page-and-text`.

**D6. Constants.** After this change `emitter.rs` holds no look. The check marks
are already values of the theme from `fix-callouts-and-list-markers`.

## Boundaries

- **Dependency direction.** Unchanged; `architecture.toml` is not touched.
- **Injection.** Code is the text most like instructions. It goes through
  `string_literal`, as now; boxes are drawn from checked values.
- **Determinism.** Widths come from embedded faces.

## Risks / Trade-offs

- [A page break inside these blocks is delicate: the fixes of
  `fix-page-break-in-container` and `939d3f6` rest on the old arrangement] →
  their tests stay as they are and must pass after each task; a grid that cannot
  hold a page break is stopped at in task 2.1, before others build on it.
- [`%autofit` measures every line] → a benchmark in the pull request with a
  listing of 5,000 lines.

## Migration Plan

One branch. Undone by reverting it.

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems":** the look and arrangement of admonitions, description
  lists, quotations, verses, code, examples, sidebars, lists and thematic breaks;
  `%autofit`.
- **Into "Kept on purpose":** where a page divides a box inside another box, the
  outer box's dashes are drawn over the inner one's. Approved by the user on
  2026-12-17.

## Open Questions

None for the user so far. Whatever the comparison shows at the end is put to the
user with pictures (task 4.3); it is not recorded as accepted.
