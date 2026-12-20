## ADDED Requirements

### Requirement: Helvetica, Times and Courier are set in whole fonts

When a theme names Helvetica, Times-Roman or Courier without a catalog, the
system SHALL set the text in whole fonts that ship with it, in four styles.
Each SHALL give every character of Windows-1252 the width Adobe's metrics
give it, SHALL kern each pair as those metrics kern it and no other, and SHALL
make a line as tall as Prawn makes one of Adobe's fonts. A character the font
has SHALL be set in it. A character it lacks SHALL fall back as for any other
typeface.

#### Scenario: Widths are Adobe's

- **WHEN** each character of Windows-1252 is set in each style of each of the
  three fonts
- **THEN** it is as wide as Adobe's metrics say, to within half a thousandth
  of an em

#### Scenario: Only Adobe's kerning

- **WHEN** a pair that Liberation kerns and Adobe's metrics do not is set
- **THEN** it is not kerned

#### Scenario: Greek and Cyrillic in Helvetica

- **WHEN** `αβγ ΑΒΓ Жж` is set under a theme whose base font is Helvetica
- **THEN** the letters are set in the Helvetica stand-in, not in DejaVu Sans,
  and nothing is reported

#### Scenario: Lines stand where they stood

- **WHEN** the `stand-ins` document of the reference corpus is rendered
- **THEN** every line is where the reference has it

#### Scenario: The fonts are built the same way twice

- **WHEN** the build script is run twice from the same Liberation and AFM
  files
- **THEN** it writes byte-identical font files

### Requirement: A build without the stand-ins says so

A build without the stand-in fonts SHALL report a theme's Helvetica,
Times-Roman or Courier, naming the family. It SHALL set that text in the
default theme's family for the same text, and SHALL NOT stop the render.

#### Scenario: The base theme in a build without the stand-ins

- **WHEN** a document whose theme is `base` is rendered by a build without
  the stand-in fonts
- **THEN** Helvetica is reported once, and the text is set in the default
  theme's families

### Requirement: A build without the stand-ins takes them from its host

A build without the stand-in fonts SHALL accept stand-in faces handed in with
the request, by name, and SHALL set a theme's Helvetica, Times-Roman or
Courier in them, after the same font limits and checks as a theme's own
fonts. A face missing, refused by a limit, or not a font SHALL be reported,
and its text set as if none had been handed in. The render SHALL NOT stop.

#### Scenario: The faces are handed in

- **WHEN** a document whose theme is `base` is rendered by a build without
  the stand-in fonts, with the published stand-in faces handed in
- **THEN** the text is set in them and nothing is reported
- **AND** the PDF is byte-identical to the one a build with the stand-ins
  renders

#### Scenario: No faces handed in

- **WHEN** the same document is rendered by that build with nothing handed in
- **THEN** Helvetica is reported once, and the text is set in the default
  theme's families

#### Scenario: A file that is not a font

- **WHEN** the bytes handed in for the Helvetica stand-in's regular face are
  not a font
- **THEN** that face is reported as unreadable, the text it would set is set
  in the default theme's family, and the render does not stop

#### Scenario: A face past the font limits

- **WHEN** a face handed in is larger than `font-file-size`, or takes the
  fonts of the render past `font-total-size`
- **THEN** it is reported naming the face and the limit, the text it would
  set is set in the default theme's family, and the render does not stop

#### Scenario: The same faces in another order

- **WHEN** the same faces are handed in twice, in different orders
- **THEN** the two PDFs are byte-identical

#### Scenario: A build with the stand-ins

- **WHEN** faces are handed in to a build with the stand-in fonts
- **THEN** they are ignored, and the shipped faces are used
