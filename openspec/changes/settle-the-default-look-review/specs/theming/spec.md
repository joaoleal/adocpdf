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
library reads it: a map, or a list of maps, is merged into the map that holds
the key, the map's own keys winning; any other value is an ordinary key.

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
