## ADDED Requirements

### Requirement: A theme decides how callouts and bullets look

A theme SHALL carry the glyphs, colour and typeface of callouts, and the
character, or none, that stands for each kind of bullet, the marks of a
checklist included. The default theme SHALL use Asciidoctor PDF's: circled
numbers to 20 in its monospaced typeface, coloured `B12146`, and `•`, `◦`
and `▪`. A glyph no available typeface has SHALL be refused before rendering.

#### Scenario: A theme with filled circles

- **WHEN** the theme in effect names the filled circled numbers
- **THEN** callouts print as `❶`, in the code and in the list alike

#### Scenario: A section with its own theme

- **WHEN** a section's theme has another callout colour
- **THEN** callouts in that section have it, and those outside do not
- **AND** the section begins no new page for it

#### Scenario: A glyph nothing can draw

- **WHEN** a theme names a callout glyph that no available typeface has
- **THEN** the theme is rejected before rendering, naming the glyph
- **AND** no output file is produced
