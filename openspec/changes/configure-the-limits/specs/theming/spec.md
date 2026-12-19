## MODIFIED Requirements

### Requirement: Loading the themes of a render is bounded

The system SHALL read and parse each theme file at most once per render,
however many themes and section themes name it. It SHALL apply theme files
at most as many times as the render's `theme-applications` limit, and at most
as many bytes of theme text as its `theme-text` limit, per render, the themes
of sections included. By default these limits are 256 and 8 MiB. Passing
either SHALL be reported with the file, the limit and how to raise it. It
SHALL report a problem that several themes share once.

#### Scenario: A file a theme insists on many times

- **WHEN** a theme extends one file of 49,000 keys 31 times with `!important`
- **THEN** that file is read and parsed once
- **AND** the render ends in seconds, not minutes

#### Scenario: Many section themes over one large file

- **WHEN** the sections of a document name, between them, more theme text
  than 8 MiB, with no limit given
- **THEN** the render stops with an error naming the section theme, the file
  and the limit

#### Scenario: The document's theme passes a limit

- **WHEN** the document's theme passes either limit
- **THEN** it is reported with the file and the limit, and the default theme
  is used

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

The system SHALL share, not copy, what a YAML alias names. It SHALL refuse a
theme file whose scalars and keys come to more than the render's
`theme-file-text` limit once its aliases are repeated. By default the limit
is 4 MiB. The refusal SHALL report the file, the line, the limit and how to
raise it.

#### Scenario: Aliases of a large scalar

- **WHEN** a theme of 100 KB names a scalar of 100,000 characters through a
  map of 300 aliases named 160 times, with no limit given
- **THEN** it is reported with the limit, the default theme is used, and the
  render ends in under 2 seconds and 200 MB

#### Scenario: A limit lowered from the command line

- **WHEN** a theme file of 2 KB is used with `--limit theme-file-text=1KiB`
- **THEN** it is reported with the limit of 1024 bytes, and the default theme
  is used

### Requirement: Applying themes is bounded in work

Per render, the system SHALL count the values it applies, the terms of the
expressions it works out, and the bytes of the keys and values it stores. The
themes of sections are included. It SHALL stop applying a theme that passes
the render's `theme-values`, `theme-terms` or `theme-stored` limit. By
default these are 200,000, 200,000 and 16 MiB. It SHALL report the file, the
line, what passed, the limit and how to raise it. It SHALL work out an
expression at most once per theme while its result cannot differ.

#### Scenario: Section themes insisting on a file of many expressions

- **WHEN** seven section themes each insist 31 times on a file of 5 KB that
  stands for 48,000 expressions of 240 terms, with no limit given
- **THEN** the render stops naming the limit, in under 2 seconds and 200 MB

#### Scenario: The themes that ship and those published

- **WHEN** a document is set in a theme that ships, or in Chronicles,
  Chronicles Dark or the RISC-V theme, with no limit given
- **THEN** no limit is approached within a factor of a hundred

#### Scenario: A limit lowered from the command line

- **WHEN** a document is set in the default theme with
  `--limit theme-values=100`
- **THEN** the default theme is reported as passing the limit of 100 values,
  and the render stops: the default theme is the one fallen back to, so
  nothing is left to fall back on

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

A document theme SHALL be reported, naming the limit and how to raise it,
and the default theme used, when it takes the render past any of these
limits:

- the `font-families` its catalogs name, 1,024 by default;
- the `font-files` they name, 256 by default;
- the `font-faces` the document's text may be set in or fall back on, 256 by
  default.

A section theme that does SHALL stop the render. The faces SHALL be counted
when the themes are loaded, before any text is laid out.

#### Scenario: Too many families in the document's theme

- **WHEN** the document's theme names 24,000 families, with no limit given
- **THEN** it is reported, naming the limit of 1,024, and the document is
  set in the default theme

#### Scenario: Too many faces in the document's theme

- **WHEN** the document's theme sets its base, headings and code in families
  that, with its fallbacks, come to more faces than `--limit font-faces=8`
- **THEN** it is reported, naming the limit of 8, and the document is set in
  the default theme

#### Scenario: Too many families in a section theme

- **WHEN** a section theme takes the render past 1,024 families
- **THEN** the render is refused, naming the limit

#### Scenario: A limit raised from the command line

- **WHEN** the document's theme names 2,000 families and the render is given
  `--limit font-families=4096`
- **THEN** the theme is used and nothing about it is reported
