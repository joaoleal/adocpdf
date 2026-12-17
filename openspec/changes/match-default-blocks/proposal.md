## Why

After `match-default-page-and-text`, text looks like Asciidoctor PDF's and
blocks do not. An admonition's label stands above its text, code has no box and
wide gaps between its lines, a quotation is only indented, and a description
runs on behind its term.

## What Changes

- **Admonitions**: the label at the left in capitals, a thin rule, and the text
  at the right with the block's title inside.
- **Description lists**: the term on its own line, the description indented
  below it. Horizontal and question lists get the theme's spacing too.
- **Quotations and verses**: a rule at the left, larger text, the attribution
  small and grey below.
- **Code and literal blocks**: a grey box with a border, tight lines. `%autofit`
  makes the text smaller until its longest line fits.
- **Examples and sidebars**: the reference's boxes; a sidebar's title inside and
  centred.
- **Lists, callout lists and the break between sections** (`'''`): the theme's
  indents, spacing and rule.
- **All of it by theme keys**, for which the emitter's last look constants go.

**BREAKING**: every document with such a block looks different, on purpose.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `block-constructs`: how description lists and admonitions are arranged;
  `%autofit`.
- `theming`: blocks are styled by the theme, with the reference's look by
  default.

## Non-goals

- Tables, images, footnotes, icons in admonitions, syntax colours, line numbers.
  They need constructs we do not render; their keys stay reported.
- Breaking lines that are too long: `fix-callouts-and-list-markers` does it.
- `%unbreakable` and `%breakable`, which are reported as today.
- What the header and footer say: `theme-running-content`.
- No recorded decision is reopened.

## Impact

**Layers.** `adocpdf-core`: a box style and the styles of each block on `Theme`;
an abstract's and a sidebar's title told apart. `adocpdf-theme`: rows of the key
table. `adocpdf-typst`: emission. `adocpdf-asciidoc`: `%autofit`.
`adocpdf-cli`: tests.

**Dependencies.** None. **Tests.** Expected files with such blocks change; so do
the layout tests that describe the old arrangement.

**Documentation.** `docs/theming.md`, `docs/asciidoc-support.md`, README.

**Order.** Seventh of eight. Needs `match-default-page-and-text`, and the callout
and caption values of `fix-callouts-and-list-markers` and
`fix-captions-titles-and-outline`.
