## Why

`{localtime}` always prints `00:00:00 UTC`, because the program asks the host
for the day and not for the time. Asciidoctor PDF prints the time of the render
with its zone. The user wants the real time, and a way to set date, time, zone
and format from the command line, the document and a theme, which also makes
tests possible. Our PDFs also lack the dates that the reference writes into them.

## What Changes

- **The real time of the render.** `{localtime}`, `{localdatetime}`, `{doctime}`
  and `{docdatetime}` print it as the reference does: `14:34:41 -0500`, or
  `19:34:41 UTC` where the offset is zero. `{docdate}` and its kin stay the
  render's, not the file's, as the user approved.
- **Date and time can be given**: `--date YYYY-MM-DD` as today, where a date alone
  is midnight UTC, and `--time HH:MM[:SS][ZONE]`.
- **`SOURCE_DATE_EPOCH`** is honoured, as in the reference.
- **The zone and the format can be chosen**: `--timezone`, `--date-format` and
  `--time-format`, or the header's `render-timezone`, `render-date-format` and
  `render-time-format`. With none set, everything prints as in the reference.
- **One order**: command line, document, theme, `SOURCE_DATE_EPOCH`, clock. The
  theme's part comes with `load-theme-files`.
- **The PDF has the creation and modification dates** the reference's has, unless
  the header sets `reproducible`, read from the header as leniently as there, and
  its author, subject, keywords, creator and producer.
- **The promise of identical output is put right**: the same input and the same
  given date and time give the same bytes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `document-rendering`: the date and time attributes, the options and attributes
  that set them, the environment variable, the PDF's dates, and what
  "deterministic" means.

## Non-goals

- The theme's keys. No theme file exists yet, so they are in `load-theme-files`
  (its design D14).
- The file's own date and time for `{docdate}` and its kin. Decided: the render's.
- `-a name=value` on the command line. It concerns every attribute and would be a
  change of its own.
- Names of months and days in other languages than English.
- The PDF's title, which is in `match-remaining-text-differences`.
- A WASM binding. The crate is empty; this only settles what one must supply.

**Recorded decisions.** Reopened: "the date is injected … so builds are
reproducible" and "nothing may depend on wall-clock time", in AGENTS.md and
`openspec/config.yaml`. The time still enters by a port only, but output now
depends on it where nobody gives one. `render-first-pdf` chose a date with no
time and no zone; this adds both.

## Impact

**Layers.** `adocpdf-domain`: a moment with its zone in the `Clock` port, the rule
that picks from what was given, the formats, and the file's time in the source
port. `adocpdf-adapters`: calendar arithmetic, and reading a date in words. `adocpdf-host`: clock, zones and
the file's time. `adocpdf-asciidoc`: the attributes. `adocpdf-typst`: the PDF's
dates. `adocpdf-shared`, `adocpdf-cli`: the options and `SOURCE_DATE_EPOCH`.
`adocpdf-wasm`: nothing.

**Dependencies.** `jiff` 1.1.1 (Unlicense OR MIT), approved by the user, in
`adocpdf-host` only, added to `architecture.toml`.

**Documentation.** README, `docs/asciidoc-support.md`, AGENTS.md,
`openspec/config.yaml`, the architecture diagrams,
`docs/asciidoctor-pdf-differences.md`.

**Order.** Fourth of eight. After `fix-captions-titles-and-outline`, whose last
step over the PDF it extends, and before `load-theme-files`, which adds the
theme's keys.
