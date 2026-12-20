## ADDED Requirements

### Requirement: The shipped fonts measure text as the reference measures it

Every font that ships with the system and that Asciidoctor PDF also ships
SHALL give each character the width Prawn gives it: the font's advance cut
down to a whole thousandth of an em. Each SHALL have the ascender, descender
and line gap Prawn gives it. The stand-ins for Helvetica, Times and Courier
SHALL give each character exactly Adobe's width. Fonts a theme brings SHALL
keep their own measurements.

#### Scenario: A paragraph the reference fills to within half a point

- **WHEN** the paragraph `x x x x x x x x x x x x x x x x x x x x x x x x x x x
  x x x x x x x x x pages 1990–2000 and before–after end` is set under the
  default theme
- **THEN** it is one line, as in the reference

#### Scenario: Every advance is Prawn's

- **WHEN** each character of each shipped Noto face is read from the font
- **THEN** its advance is exactly the width Prawn computes for it

#### Scenario: A font that does not fit the finer grid

- **WHEN** the font script meets a face whose outlines would overflow at
  16,000 units per em
- **THEN** it scales that face to 1,000 units per em and names it, and
  writes no value that overflows

#### Scenario: The fonts are made the same way twice

- **WHEN** the font scripts are run twice from the pinned inputs
- **THEN** they write byte-identical files
- **AND** an input whose checksum differs stops the script

### Requirement: The shipped fonts kern as the reference kerns, and more

A pair the reference kerns in a shipped font SHALL be kerned by Prawn's
amount, to within 1/32,000 em. A pair in a second kerning subtable, which
the reference does not read, SHALL be kerned by the font's own amount. A
stand-in SHALL kern each pair exactly as Adobe's metrics do.

#### Scenario: A pair the reference does not kern is kerned

- **WHEN** `it’s` is set in Noto Serif
- **THEN** `’` and `s` are kerned by the font's −102 units of 2,048

#### Scenario: A pair the reference kerns

- **WHEN** `AVATAR` is set in Noto Serif
- **THEN** each pair is kerned by Prawn's amount, to within 1/32,000 em
