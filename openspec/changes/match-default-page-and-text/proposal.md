## Why

A document that names no theme comes out in DejaVu Sans, black, with tight
headings and a centred title page. Asciidoctor PDF's comes out in Noto Serif,
dark grey, airy, with its title page set to the right. The user's rule is that
the default is the same as Asciidoctor PDF. Themes can now be loaded, so the
look can come from its theme instead of from constants in the emitter.

## What Changes

- **The default theme is Asciidoctor PDF's**, from the file that ships with us.
  Today's default values go.
- **Every key for the page and its text works**: the page and its colour, base
  text, headings by level, paragraphs and their indents, roles, inline code, marked
  text, captions, the abstract, the contents, the title page, and the rule and
  text of the footer.
- **Line spacing is the reference's**: a line is as tall as its typeface says
  plus the theme's spacing, so a page holds the same number of lines.
- **`pdf-page-size`, `pdf-page-layout`, `pdf-page-margin` and `text-align`** are
  honoured over the theme.
- **Inline code has the reference's typeface, colour and size.**
- **A comparison with the reference runs in the tests.** Positions, sizes,
  typefaces and colours measured from Asciidoctor PDF are stored, and our layout
  is compared with them.

**BREAKING**: every document looks different, on purpose. `large-print` and
`wide` follow the new default.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `theming`: the default look, themable text and headings, line spacing.
- `document-rendering`: the look of the title page and the footer; four page
  attributes are honoured.

## Non-goals

- Code blocks, admonitions, quotes, lists and the other blocks:
  `match-default-blocks`. Until it merges they keep their shape, in the new
  typeface and colour.
- What the header and footer say, columns, side margins for print:
  `theme-running-content`.
- Line breaks at the same words. Optimal line breaking is a recorded decision
  and an existing requirement; it stays.
- Links, keys and menus, which are not set as such yet.

No recorded decision is reopened.

## Impact

**Layers.** `adocpdf-core`: text, heading, caption, title page and contents
styles on `Theme`. `adocpdf-theme`: rows of the key table. `adocpdf-typst`: the
emitter takes each look constant from the theme; of DejaVu's six faces only
Sans Regular stays, as a last resort. `adocpdf-asciidoc`: four attributes. `adocpdf-cli`: tests.

**Dependencies.** None.

**Size.** Five DejaVu faces leave, 2,669,576 bytes.

**Tests.** Every stored expected file changes, and every layout test that
states a position or a size. See design D7.

**Documentation.** `docs/theming.md`, `docs/asciidoc-support.md`, README with
new pictures, `LICENSING.md`.

**Order.** Sixth of eight. Needs `load-theme-files`.
