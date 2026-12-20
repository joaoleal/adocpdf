## Why

Themes are three sets of values compiled into the binary. An author cannot
change a margin or a typeface, and everyone coming from Asciidoctor PDF has a
theme file we ignore. The next changes give every construct the reference's
look; before that, the look needs a place to come from, so that nothing is fixed
in code first and made themable later.

## What Changes

- **Asciidoctor PDF theme files are read as they are**: the same YAML, the same
  key names, `$variables`, arithmetic, units, colours, `extends`, the font
  catalog and the deprecated names. A new crate, `adocpdf-theme`, does it.
- **A theme is chosen as there**: `pdf-theme`, `pdf-themesdir`, `pdf-fontsdir`
  and `media` in the document, or a new `--theme` on the command line, which
  wins. `NAME` means `NAME-theme.yml`; a name ending in `.yml` is a file.
- **Asciidoctor PDF's own themes ship with us**: `base`, `default`,
  `default-sans`, `default-for-print` and the variants with fallback fonts, so
  that `extends: default` means the same as there.
- **`wide` and `large-print` become theme files** that extend the default one.
  `[theme=NAME]` on a section finds an author's own theme too.
- **Helvetica, Times and Courier need no file**, as there. Typefaces with the same
  widths stand in for them.
- **Authors can use their own fonts**, TrueType or OpenType, through the font
  catalog.
- **Every key that has a meaning today works**: page size, layout and margins,
  the base text, the monospaced typeface, callouts, bullets, the title page
  settings, page numbering, the footer and how the PDF opens.
- **A character the theme's typefaces lack is printed** from DejaVu Sans, and
  reported where that lacks it too.
- **A theme can give the date and time** that `{localdate}`, `{localtime}` and their
  kin print, their zone and their format, with five keys the reference does not
  have.
- **Nothing is dropped silently.** A key with a value that means nothing, a key
  we know but do not act on yet, and a key nobody knows are each reported with
  file and line, where the author's own file sets them.
- **Theme and font files stay inside the project root**, like every other file.

A document that names no theme looks as it does today. The default look
changes with the next two changes.

## Capabilities

### New Capabilities

- `theme-files`: the theme language, how a theme and its fonts are found, and
  what is reported.

### Modified Capabilities

- `theming`: values in a theme file that mean nothing are reported and the
  inherited value kept; a section may name a theme file.
- `project-sandbox`: theme and font files are confined.
- `document-rendering`: the theme attributes are honoured, no longer reported.

## Non-goals

- The reference's default look, and keys for what we render but cannot style
  yet: `match-default-page-and-text`, `match-default-blocks`,
  `theme-running-content`. Until each merges, its keys are reported.
- Keys for what we do not render: tables, images, links, footnotes, keyboard
  keys, the index. They are reported, and start to work with the construct.
- `-a name=value` on the command line. Only `--theme` is added.
- A theme language of our own, and TrueType collections or WOFF fonts, which the
  reference does not read either.
- Loading a theme from a URL, ever.

**Recorded decisions.** "Adding a file-backed repository is additive" in
`themes.rs` holds. One non-goal of `render-document-structure`, a theme file
format, is what this change is. None in `openspec/config.yaml` is reopened; a
tenth crate joins its table.

## Impact

**Layers.** `adocpdf-core`: no new dependency; a theme reference, the list of
fonts a theme brings. `adocpdf-domain`: the theme port takes what the document
asks for and a confined way to read files; the source port reads bytes.
`adocpdf-theme` (new, frameworks ring): the language, the key table, the bundled
files. `adocpdf-asciidoc`: reads the attributes. `adocpdf-typst`: gives up
`themes.rs`, takes fonts from the plan. `adocpdf-shared`, `adocpdf-adapters`:
`theme` in the request, a file name in the report. `adocpdf-host`: reads bytes.
`adocpdf-cli`: `--theme`.

**Dependencies.** `saphyr-parser` 0.4.1 (MIT OR Apache-2.0), in `adocpdf-theme`
only, added to `architecture.toml`.

**Fonts.** Noto Serif (949,284 bytes) and the other three faces of M+ 1mn
(166,612 bytes), both Asciidoctor PDF's subsets; Noto Sans (733,184 bytes) for
`default-sans`. Apache-2.0 and the M+ licence. The fallback fonts,
M+ 1p and Noto Emoji (1,960,184 bytes, M+ licence and Apache-2.0), are in the
program and not in the WASM module. Liberation Sans, Serif and Mono stand in for
Helvetica, Times and Courier, cut to the characters those have in the reference:
about 520 KB instead of 4,360,440 bytes, OFL-1.1, renamed as that licence asks.

**Documentation.** A page for theme authors, `docs/theming.md`, with an
inventory of keys a test keeps true; `docs/asciidoc-support.md`, README,
`LICENSING.md`, AGENTS.md, `openspec/config.yaml`, the architecture diagrams.

**Order.** Fifth of eight. Needs the theme values that
`fix-callouts-and-list-markers` and `fix-captions-titles-and-outline` add, and
for the date and time `render-date-and-time`.
