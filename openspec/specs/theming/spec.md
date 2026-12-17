# theming Specification

## Purpose

Deciding which visual theme applies to which part of a document, so that
different sections can be rendered with different themes, and making the
page-break consequences of a theme change explicit rather than surprising.

## Requirements

### Requirement: A document has a default theme

Every document SHALL render under a theme. When no theme is specified, the
system SHALL apply a built-in default that produces a readable document
without any configuration.

A theme SHALL define page geometry (page size and margins) and typography as
separately identifiable groups of settings. Typography SHALL name a body family
and a monospace family, together with size and line spacing, so that verbatim
and monospaced text has a face to be set in that is distinct from body text.

A theme SHALL NOT name a font family for which no face is available. A theme
naming an unavailable family SHALL be rejected rather than silently falling
back to another face, because a silent fallback would make output depend on
which faces happen to be present.

#### Scenario: An unthemed document still renders

- **WHEN** a document is rendered with no theme specified
- **THEN** the render succeeds using the built-in default theme
- **AND** the output has a defined page size and readable body text

#### Scenario: A theme with invalid values is rejected

- **WHEN** a theme specifies a non-positive page dimension, a non-positive font
  size, or margins that leave no printable area
- **THEN** the theme is rejected before rendering begins
- **AND** the error identifies which setting is invalid and why
- **AND** no output file is produced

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
### Requirement: A page-geometry change forces a page break

When a theme transition changes page geometry, the system SHALL begin the
newly themed content on a new page. When a theme transition changes only
typography, the system SHALL NOT force a page break, and the newly themed
content SHALL continue on the current page.

The system SHALL be able to report, for any theme transition, whether it forces
a page break — so an author can predict the effect before rendering.

#### Scenario: Changing page size breaks the page

- **WHEN** a section declares a theme whose page geometry differs from the
  theme in effect immediately before it
- **THEN** that section's content starts on a new page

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
### Requirement: Text is laid out with optimal line breaking

The system SHALL break lines by optimising each paragraph as a whole, rather
than by filling each line greedily in turn. This SHALL hold whether or not the
text is justified.

A theme SHALL be able to specify whether text is justified, the language the
text is written in, and how strongly widowed and orphaned lines are to be
avoided. Justification and language SHALL be independent of the choice of line
breaker: a document set ragged-right SHALL still be broken optimally.

Every one of these settings SHALL be carried by the theme and SHALL NOT be read
from the environment, so that identical inputs continue to produce identical
output.

#### Scenario: A paragraph is broken as a whole

- **WHEN** a paragraph is long enough that greedy and optimal line breaking
  would differ
- **THEN** the resulting line breaks are those of the optimal breaker
- **AND** this holds for an unjustified document as well as a justified one

#### Scenario: A theme can justify text

- **WHEN** a theme specifies justified text
- **THEN** the rendered paragraphs are set flush to both margins
- **AND** a theme that does not specify it renders ragged-right

#### Scenario: Hyphenation follows the theme's language

- **WHEN** a theme specifies justified text and names a language
- **THEN** words are hyphenated according to that language
- **AND** a theme naming no language produces no hyphenation

#### Scenario: Widowed and orphaned lines are avoided

- **WHEN** a paragraph would otherwise leave a single line stranded at the foot
  or head of a page
- **THEN** the layout avoids stranding it, according to the theme's setting

#### Scenario: Layout settings do not come from the environment

- **WHEN** the same document is rendered twice under different host locales and
  environments
- **THEN** the two outputs are byte-identical

### Requirement: A theme carries settings for the whole document

A theme SHALL carry, beside its page geometry and its typography, settings that
belong to the document and not to a passage of it: its title page, the place
its page count starts, and its running footer. Each SHALL have a default, which
is what Asciidoctor PDF does by default.

Only the document's own theme SHALL decide them. Two themes that differ in
nothing else SHALL NOT be told apart where a section changes theme, so such a
change begins no page.

#### Scenario: The default theme sets a document as Asciidoctor PDF does

- **WHEN** a theme says nothing about the document's settings
- **THEN** a book has a title page with names alone, pages count from the body,
  and each page of the body carries its number at its foot

#### Scenario: A section's theme leaves them alone

- **WHEN** a section declares a theme whose settings would leave out the footer
- **THEN** the section's pages have the footer the document's theme gives them
