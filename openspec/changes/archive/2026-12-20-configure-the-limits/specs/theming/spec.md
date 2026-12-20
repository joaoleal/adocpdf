## MODIFIED Requirements

### Requirement: Loading the themes of a render is bounded

The system SHALL read and parse each theme file at most once per render,
however many themes and section themes name it. Per render, the themes of
sections included, it SHALL apply theme files at most as many times as the
render's `theme-applications` limit, and at most as many bytes of theme text
as its `theme-text` limit. By default these limits are 256 and 8 MiB. A theme
that passes either SHALL be treated as "A theme past a limit is replaced"
says. It SHALL report a problem that several themes share once.

#### Scenario: A file a theme insists on many times

- **WHEN** a theme extends one file of 49,000 keys 31 times with `!important`
- **THEN** that file is read and parsed once
- **AND** the render ends in seconds, not minutes

#### Scenario: Many section themes over one large file

- **WHEN** the sections of a document name, between them, more theme text
  than 8 MiB, with no limit given
- **THEN** the section theme that passes the limit is reported with the file
  and the limit, its section is set in the document's theme, and a PDF is
  written

#### Scenario: A limit raised from the command line

- **WHEN** a theme applies 300 files and the render is given
  `--limit theme-applications=400`
- **THEN** the theme is used and nothing about it is reported

#### Scenario: One problem in several themes

- **WHEN** two section themes extend one file with an unknown key
- **THEN** the unknown key is reported once

#### Scenario: A flat map of many keys

- **WHEN** a theme file is a map of 49,000 keys
- **THEN** reading it takes about as long as reading the same keys nested

### Requirement: What a theme file stands for is bounded

The system SHALL share, not copy, what a YAML alias names. A theme file whose
scalars and keys come to more than the render's `theme-file-text` limit once
its aliases are repeated, 4 MiB by default, SHALL be treated as "A theme past
a limit is replaced" says, the report naming the file and the line.

#### Scenario: Aliases of a large scalar

- **WHEN** a theme of 100 KB names a scalar of 100,000 characters through a
  map of 300 aliases named 160 times, with no limit given
- **THEN** it is reported with the limit, the default theme is used, and the
  render ends in under 2 seconds and 200 MB

#### Scenario: A limit lowered from the command line

- **WHEN** a theme file that stands for 20 KB of text is used with
  `--limit theme-file-text=16KiB`, which the default theme's file is within
- **THEN** it is reported with the limit of 16384 bytes, and the default
  theme is used

### Requirement: Applying themes is bounded in work

Per render, the system SHALL count the values it applies, the terms of the
expressions it works out, and the bytes of the keys and values it stores. The
themes of sections are included. A theme that passes the render's
`theme-values`, `theme-terms` or `theme-stored` limit, by default 200,000,
200,000 and 16 MiB, SHALL be treated as "A theme past a limit is replaced"
says, the report naming the file, the line and what passed. It SHALL work out
an expression at most once per theme while its result cannot differ.

#### Scenario: Section themes insisting on a file of many expressions

- **WHEN** seven section themes each insist 31 times on a file of 5 KB that
  stands for 48,000 expressions of 240 terms, with no limit given
- **THEN** each section theme past the limit is reported, its section is set
  in the document's theme, and the render ends in under 2 seconds and 200 MB

#### Scenario: The themes that ship and those published

- **WHEN** a document is set in a theme that ships, or in Chronicles,
  Chronicles Dark or the RISC-V theme, with no limit given
- **THEN** no limit is approached within a factor of a hundred

#### Scenario: One expression many times

- **WHEN** a theme gives 300 keys the same expression, whose variables do not
  change between them
- **THEN** the expression is worked out once

### Requirement: Fonts cost what a document uses

The system SHALL read and parse each font file at most once per render,
however many families name it. It SHALL give the layout engine only the
faces of families the document sets text in, the fallback families and the
last resort. A theme SHALL fall back on at most as many families as the
render's `font-fallbacks` limit, 16 by default; the rest SHALL be reported.

#### Scenario: Many families of one file

- **WHEN** a theme's catalog gives 24,000 families the same file
- **THEN** the file is parsed once, and the render ends in under 2 seconds
  and 200 MB

#### Scenario: The same catalog in eight section themes

- **WHEN** eight section themes each have that catalog
- **THEN** the render ends in under 2 seconds and 200 MB

#### Scenario: A catalog of the themes that ship

- **WHEN** a document is set in a theme that ships
- **THEN** its PDF is the one it was before

#### Scenario: More fallbacks than the limit

- **WHEN** a theme names 20 fallback families, with no limit given
- **THEN** the first 16 are used and the rest reported with the limit

### Requirement: A font limit is a theme limit

A theme that takes the render past any of these limits SHALL be treated as
"A theme past a limit is replaced" says:

- the `font-families` its catalogs name, 1,024 by default;
- the `font-files` they name, 256 by default;
- the `font-faces` the document's text may be set in or fall back on, 256 by
  default.

The faces SHALL be counted when the themes are loaded, before any text is
laid out.

#### Scenario: Too many families in the document's theme

- **WHEN** the document's theme names 24,000 families, with no limit given
- **THEN** it is reported, naming the limit of 1,024, and the document is
  set in the default theme

#### Scenario: Too many faces in the document's theme

- **WHEN** the document's theme sets its text in families that, with its
  fallbacks, come to more faces than `--limit font-faces=12`, which the
  default theme's 9 are within
- **THEN** it is reported, naming the limit of 12, and the document is set in
  the default theme

#### Scenario: Too many families in a section theme

- **WHEN** a section theme takes the render past 1,024 families
- **THEN** it is reported, naming the theme and the limit, its section is set
  in the document's theme, and a PDF is written

#### Scenario: A limit raised from the command line

- **WHEN** the document's theme names 2,000 families and the render is given
  `--limit font-families=4096`
- **THEN** the theme is used and nothing about it is reported

## ADDED Requirements

### Requirement: A theme past a limit is replaced

When a theme passes a limit of the render, the system SHALL report it, naming
the theme, the file where one applies, the limit, its value and how to raise
it, and SHALL go on without it. The document's theme SHALL be replaced by the
default theme. A section's theme SHALL be replaced by the theme the document
is set in. The render SHALL NOT stop.

#### Scenario: The document's theme passes a limit

- **WHEN** the document's theme passes any theme limit
- **THEN** it is reported with the limit, and the default theme is used

#### Scenario: A section's theme passes a limit

- **WHEN** the theme of one section passes any theme limit, under a document
  theme that does not
- **THEN** it is reported with the theme and the limit, that section is set
  in the document's theme, the other sections keep theirs, and a PDF is
  written

#### Scenario: A section under a replaced document theme

- **WHEN** both the document's theme and a section's theme pass a limit
- **THEN** both are reported, and the document and that section are set in
  the default theme

### Requirement: A refused section theme's spending counts

What a refused section theme spent SHALL count against the themes after it,
so that many section themes cannot each spend a whole limit. What a refused
document theme spent SHALL NOT count against the default theme that replaces
it.

#### Scenario: Many section themes over the limits

- **WHEN** 1,000 sections each name a different theme that applies the same
  large file, with no limit given
- **THEN** the sections past the limit are set in the document's theme, each
  theme is reported once, and the render ends in under 2 seconds

#### Scenario: The default theme after a refused document theme

- **WHEN** the document's theme spends 199,000 values before it passes
  `theme-values`
- **THEN** the default theme is applied in full, and nothing about it is
  reported

### Requirement: The default theme past a limit stops the render

When the default theme itself passes a limit, the system SHALL stop the
render, naming the default theme and the limit, since nothing is left to
fall back on.

#### Scenario: The default theme past a lowered limit

- **WHEN** a document is set in the default theme with
  `--limit theme-values=100`
- **THEN** the render stops, naming the default theme and the limit of 100

### Requirement: The limits fixed until now are set the same way

The limits on themes and fonts that were fixed until now SHALL be set as "A
render's limits are set from outside it" says, with today's value as the
default: `theme-file-size`, `theme-files`, `theme-depth`, `theme-events`,
`theme-expression`, `font-file-size`, `font-total-size` and `toc-leader`. A
theme past one of the first seven SHALL be replaced as for any other limit.
A leader past `toc-leader` SHALL be reported and the shipped leader kept, as
today.

#### Scenario: A document theme file over the default size

- **WHEN** the document's theme is a file of 2 MiB, with no limit given
- **THEN** it is reported naming `theme-file-size`, the default theme is used,
  and a PDF is written

#### Scenario: A section theme naming a font over the default size

- **WHEN** a section's theme names a font file of 40 MiB, with no limit given
- **THEN** it is reported naming `font-file-size`, that section is set in the
  document's theme, and a PDF is written

#### Scenario: A larger theme file allowed

- **WHEN** the same theme file of 2 MiB is named with
  `--limit theme-file-size=4MiB`
- **THEN** it is read and the theme used

#### Scenario: A longer leader allowed

- **WHEN** a theme's leader is 150 characters and the render is given
  `--limit toc-leader=200`
- **THEN** the leader is used and nothing is reported
