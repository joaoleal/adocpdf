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

### Requirement: Loading the themes of a render is bounded

The system SHALL read and parse each theme file at most once per render,
however many themes and section themes name it. Per render, the themes of
sections included, it SHALL apply theme files at most as many times as the
render's `theme-applications` limit, and no more bytes of theme text than its
`theme-text` limit. These limits default to 256 and 8 MiB. A theme past either
SHALL be treated as "A theme past a limit is replaced" says. A problem several
themes share SHALL be reported once.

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

Per render, section themes included, the system SHALL count the values it
applies, the terms of expressions it works out, and the bytes of keys and
values it stores. A theme that passes the render's `theme-values`,
`theme-terms` or `theme-stored` limit, by default 200,000, 200,000 and 16 MiB,
SHALL be treated as "A theme past a limit is replaced" says, the report naming
the file, the line and what passed. It SHALL work out an expression at most
once per theme while its result cannot differ.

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
