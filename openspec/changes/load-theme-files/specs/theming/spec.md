## ADDED Requirements

### Requirement: The themes of a section may be any theme

`wide` and `large-print` SHALL be themes like any other: an author's theme may
extend them, and one of the same name in the themes directory SHALL be used
instead. Keys of a section's theme that belong to the whole document SHALL have
no effect and SHALL NOT be reported, because the same file may be a document's
theme.

#### Scenario: The two keep their effect

- **WHEN** one section declares `wide` and another `large-print`
- **THEN** the first is on landscape pages of its own
- **AND** the second continues on the page in larger text

#### Scenario: An author's own `wide`

- **WHEN** the themes directory has `wide-theme.yml`
- **THEN** a section declaring `wide` is set under that file

#### Scenario: A themes directory without `wide`

- **WHEN** the themes directory has no `wide-theme.yml`
- **THEN** a section declaring `wide` is set under the `wide` that ships

#### Scenario: A theme no section names

- **WHEN** the themes directory has a `large-print-theme.yml` that cannot be
  read, and no section names `large-print`
- **THEN** the document renders, and the file is not read

### Requirement: Text a theme's typefaces lack is still printed

A character that neither the typeface in use nor the theme's fallback families
have SHALL be set in a last-resort typeface that ships with the system, where
that one has it, whatever the typeface in use. It SHALL be used for no other
character.

#### Scenario: Helvetica

- **WHEN** a theme's text is in Helvetica and the document has `→ ✓ ★`
- **THEN** all three are printed, and the words around them are in the stand-in
  for Helvetica

#### Scenario: A typeface of the author's

- **WHEN** a theme's own font has no `★` and the document does
- **THEN** it is printed

### Requirement: A character nothing can print is reported

A character that no typeface available to the render has SHALL be named in the
report, once however often it occurs, and SHALL NOT stop the render.

#### Scenario: Japanese text without a font for it

- **WHEN** a document has `日本` twice and no typeface has either character
- **THEN** the render succeeds, with a box for each
- **AND** the report names each of the two characters once

## MODIFIED Requirements

### Requirement: A document has a default theme

Every document SHALL render under a theme: the one it asks for, or else a
built-in default that needs no configuration. A theme SHALL define page geometry
and typography as separate groups, and typography SHALL name a monospaced family
beside the body's. A theme naming a family for which no face is available SHALL
be rejected, never set in another face. A theme whose margins leave no printable
area SHALL be rejected.

#### Scenario: An unthemed document still renders

- **WHEN** a document is rendered with no theme specified
- **THEN** the render succeeds using the built-in default theme
- **AND** the output has a defined page size and readable body text

#### Scenario: A theme with invalid values is rejected

- **WHEN** a theme's page size and margins leave no printable area
- **THEN** the theme is rejected before rendering begins
- **AND** the error identifies which setting is invalid and why
- **AND** no output file is produced

#### Scenario: A single value that means nothing

- **WHEN** a theme file sets a font size of `abc` or of zero
- **THEN** the key is reported with its file and line
- **AND** the document is set with the value the theme would otherwise have

#### Scenario: Monospaced text is set in the theme's monospace family

- **WHEN** a document contains monospaced inline text or a verbatim block
- **THEN** that text is set in the theme's monospace family
- **AND** it is visually distinguishable from body text

#### Scenario: A theme naming an unavailable family is rejected

- **WHEN** a theme names a font family for which no face is available
- **THEN** the theme is rejected before rendering begins
- **AND** the error names the family that could not be provided
- **AND** no output file is produced

### Requirement: A section can override the theme

A section SHALL be able to declare a theme that differs from the document
default. The declared theme SHALL apply to that section and to its nested
subsections, unless a subsection declares its own.

Content outside any section declaring an override SHALL keep the document
default.

#### Scenario: An override applies to a section and its children

- **WHEN** a section declares a theme and contains a subsection that declares
  none
- **THEN** both the section and the subsection render under the declared theme

#### Scenario: A nested override wins over its parent

- **WHEN** a subsection declares a theme different from the one its parent
  section declares
- **THEN** the subsection renders under its own theme
- **AND** the parent's remaining content renders under the parent's theme

#### Scenario: An unknown theme is rejected

- **WHEN** a section declares a theme that is not defined
- **THEN** rendering fails with an error naming the unknown theme and the
  section that referenced it
- **AND** no output file is produced

#### Scenario: A section names a theme file

- **WHEN** a section declares the theme `my` and the document's themes directory
  has `my-theme.yml`
- **THEN** the section is set under it, with its own fonts

#### Scenario: A section's theme file cannot be read

- **WHEN** a section's theme is found but is not a theme file
- **THEN** rendering fails with an error naming the file, the line and the
  section
- **AND** no output file is produced

### Requirement: A page-geometry change forces a page break

When a theme transition changes page geometry or the page's colour, the system
SHALL begin the newly themed content on a new page. When a theme transition
changes neither, the system SHALL NOT force a page break, and the newly themed
content SHALL continue on the current page.

The system SHALL be able to report, for any theme transition, whether it forces
a page break — so an author can predict the effect before rendering.

#### Scenario: Changing page size breaks the page

- **WHEN** a section declares a theme whose page geometry differs from the
  theme in effect immediately before it
- **THEN** that section's content starts on a new page

#### Scenario: Changing only the page's colour breaks the page

- **WHEN** a section declares a theme that differs from the theme in effect only
  in `page: background-color`
- **THEN** that section's content starts on a new page of that colour
- **AND** what follows the section starts on a new page of the colour before

#### Scenario: Changing only the font does not break the page

- **WHEN** a section declares a theme that differs from the previous theme only
  in typography
- **THEN** that section's content continues on the same page
- **AND** the new typography applies from that section onward

#### Scenario: A transition between identical themes changes nothing

- **WHEN** a section declares a theme whose settings all equal those of the
  theme already in effect
- **THEN** no page break occurs
- **AND** the rendered output is identical to the same document without the
  redundant declaration
