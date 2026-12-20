## ADDED Requirements

### Requirement: Loading the themes of a render is bounded

The system SHALL read and parse each theme file at most once per render,
however many themes and section themes name it. It SHALL apply theme files
at most 256 times, and at most 8 MiB of theme text, per render, the themes of
sections included, and SHALL report passing either limit with the file and
the limit. It SHALL report a problem that several themes share once.

#### Scenario: A file a theme insists on many times

- **WHEN** a theme extends one file of 49,000 keys 31 times with `!important`
- **THEN** that file is read and parsed once
- **AND** the render ends in seconds, not minutes

#### Scenario: Many section themes over one large file

- **WHEN** the sections of a document name, between them, more theme text
  than 8 MiB
- **THEN** the render stops with an error naming the section theme, the file
  and the limit

#### Scenario: The document's theme passes a limit

- **WHEN** the document's theme passes either limit
- **THEN** it is reported with the file and the limit, and the default theme
  is used

#### Scenario: One problem in several themes

- **WHEN** two section themes extend one file with an unknown key
- **THEN** the unknown key is reported once

#### Scenario: A flat map of many keys

- **WHEN** a theme file is a map of 49,000 keys
- **THEN** reading it takes about as long as reading the same keys nested

### Requirement: A theme may merge maps with merge keys

The system SHALL read a YAML merge key (`<<`) as Asciidoctor PDF's YAML
library reads it: a map, an alias of one, or a list of maps written in place
is merged into the map that holds the key, the map's own keys winning; an
alias whose text is `<<` read as a key merges too; any other value, an alias
of a list included, is an ordinary key.

#### Scenario: A brand merged into a heading

- **WHEN** a theme has `brand: &brand {font-color: FF0000}` and
  `heading: {<<: *brand, font-style: italic}`
- **THEN** headings are red and italic

#### Scenario: A list of maps

- **WHEN** `<<: [*a, *b]` merges two maps that share a key
- **THEN** the value of the first map in the list wins

#### Scenario: Not a map

- **WHEN** `<<` has a word as its value
- **THEN** it is a key called `<<`, reported as unknown

#### Scenario: An alias of a list of maps

- **WHEN** `<<: *both` names a list of two maps
- **THEN** nothing is merged, and `<<` is a key

#### Scenario: An alias of `<<` as a key

- **WHEN** `k: &k '<<'` is followed by a map with `*k : *brand`
- **THEN** the brand is merged into that map

### Requirement: The leader of a table of contents is bounded

The system SHALL refuse a `toc_dot_leader_content` longer than 100
characters, report it with the limit, and use the leader of the theme it
extends.

#### Scenario: A leader of 450 KB

- **WHEN** a theme gives the leader 450 KB of text, with 50 headings and a
  table of contents
- **THEN** it is reported with the limit, and the render ends quickly

#### Scenario: A leader of a few characters

- **WHEN** a theme gives the leader `-`
- **THEN** it is used, and nothing is reported

### Requirement: A thematic break is drawn without a border colour

The system SHALL draw a thematic break whose theme gives no border colour in
black, half a point thick unless the theme gives a width, as Asciidoctor PDF
does.

#### Scenario: The base theme

- **WHEN** a document under the base theme has a thematic break
- **THEN** a black rule half a point thick is drawn

#### Scenario: Asked to be transparent

- **WHEN** a theme gives the break's border colour as `transparent`
- **THEN** nothing is drawn

### Requirement: What a theme file stands for is bounded

The system SHALL share, not copy, what a YAML alias names, and SHALL refuse a
theme file whose scalars and keys come to more than 4 MiB once its aliases
are repeated, reporting the file, the line and the limit.

#### Scenario: Aliases of a large scalar

- **WHEN** a theme of 100 KB names a scalar of 100,000 characters through a
  map of 300 aliases named 160 times
- **THEN** it is reported with the limit, the default theme is used, and the
  render ends in under 2 seconds and 200 MB

### Requirement: Applying themes is bounded in work

The system SHALL count, per render, the values it applies, the terms of the
expressions it works out and the bytes of the keys and values it stores, the
themes of sections included, and SHALL stop applying a theme that passes a
limit, reporting the file, the line, what passed and the limit. It SHALL work
out an expression at most once per theme while its result cannot differ.

#### Scenario: Section themes insisting on a file of many expressions

- **WHEN** seven section themes each insist 31 times on a file of 5 KB that
  stands for 48,000 expressions of 240 terms
- **THEN** the render stops naming the limit, in under 2 seconds and 200 MB

#### Scenario: The themes that ship and those published

- **WHEN** a document is set in a theme that ships, or in Chronicles,
  Chronicles Dark or the RISC-V theme
- **THEN** no limit is approached within a factor of a hundred

#### Scenario: One expression many times

- **WHEN** a theme gives 300 keys the same expression, whose variables do not
  change between them
- **THEN** the expression is worked out once

### Requirement: Fonts cost what a document uses

The system SHALL read and parse each font file at most once per render,
however many families name it, and SHALL give the layout engine only the
faces of families the document sets text in, the fallback families and the
last resort. A render whose text needs more than 256 faces SHALL be
refused, naming the limit. The system SHALL use at most 16 fallback
families, reporting the rest.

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

### Requirement: A font limit is a theme limit

A document theme whose catalog takes the render past 1,024 families or 256
font files SHALL be reported, naming the limit, and the default theme used;
a section theme that does SHALL stop the render.

#### Scenario: Too many families in the document's theme

- **WHEN** the document's theme names 24,000 families
- **THEN** it is reported, naming the limit of 1,024, and the document is
  set in the default theme

#### Scenario: Too many families in a section theme

- **WHEN** a section theme takes the render past 1,024 families
- **THEN** the render is refused, naming the limit
