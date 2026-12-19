## Why

The reviews of the branch that gives documents the look of Asciidoctor PDF
put limits on what one render may cost. They are on the themes it applies,
what a theme file stands for, the work of applying themes, the fonts its
catalogs name, the text its attribute references add, and its attribute
entries. Each limit was put to the user as a difference from the reference,
which has none of them. On 2026-12-19 the user decided:

- **The limits stay, and can be changed.** Each keeps today's value as its
  default. They are changed from outside the document and outside the theme:
  the limits exist to protect a render from hostile input, so the input
  must not be able to raise them.
- **A font limit falls back to the default theme**, as the other theme limits
  do.
- **The leader of a table of contents keeps its fixed limit of 100
  characters.**
- **`:warning-caption!:` prints `WARNING`, and angle brackets in a caption are
  printed as typed.** Both stay as they are now.
- **Combining marks copied twice from the PDF are left to the engine.** They
  stay listed as the engine's problem. No issue is drafted.

## What Changes

- **A render has limits, given with the request.** The domain gets a value
  object, `Limits`, that holds every configurable limit. Its default holds
  today's values. A request carries one, and the use case hands each adapter
  the limits that concern it. The values are no longer constants inside
  `adocpdf-asciidoc`, `adocpdf-theme` and `adocpdf-typst`.
- **The command line sets them** with one repeatable option,
  `--limit NAME=VALUE`. The names are listed in `--help` and in
  `docs/theming.md`. An unknown name, a malformed value or a name given twice
  is a usage error (exit 64).
- **The boundary DTO carries them**, so the WASM module, when it gets a binding
  surface, takes the same names and values through its API.
- **A refusal or a report names the limit and how to raise it**, for example:
  `more than 2000 attribute entries (2100); raise it with --limit
  attribute-entries=N`.
- **The faces a render may need become a theme limit.** They are counted when
  the themes are loaded, with the families and the font files. A document
  theme that passes any font limit is reported and the default theme is used.
  A section theme stops the render, as for the other theme limits.
- **`docs/asciidoctor-pdf-differences.md` records the decisions.**
  - The leader limit, the unset caption and the angle brackets move to *Kept
    on purpose*, approved 2026-12-19.
  - The limits on themes, fonts, references and entries become one approved
    entry, *A render's limits can be configured*.
  - The doubled combining marks become an engine entry under *Open problems*.

## Non-goals

- **No limit can be set by a document or a theme.** No attribute and no theme
  key changes one.
- **No environment variable.** It is state the user cannot see in the command,
  and the project reads none.
- **The limits that were approved as fixed are not made configurable.**
  - A theme file of 1 MiB, 32 files to a theme, and 64 levels.
  - 100,000 YAML events.
  - A font file of 32 MiB, and 128 MiB of fonts together.
  - The 16 rounds of settling conditionals, and the leader of 100 characters.
- **No WASM binding.** `adocpdf-wasm` is empty and stays so. Only the shape it
  will take is settled here.
- **No change to what is counted**, nor to when a limit applies. Only where
  the number comes from changes.

## Layers touched

- `adocpdf-domain`: the `Limits` value object, a field of `RenderRequest`, and
  a parameter of the parser, theme and renderer ports.
- `adocpdf-shared` and `adocpdf-adapters`: the DTO field and its mapping.
- `adocpdf-asciidoc`, `adocpdf-theme` and `adocpdf-typst`: they read the
  limits they are given instead of constants.
- `adocpdf-cli`: the option.
- Documentation.

## Capabilities

### Modified Capabilities

- `document-rendering`: the limits on what a document stands for take their
  values from the request.
- `theming`: the limits on loading themes, on the work of applying them and on
  fonts take their values from the request. A font limit, faces included,
  falls back to the default theme.
