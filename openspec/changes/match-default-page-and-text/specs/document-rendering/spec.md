## ADDED Requirements

### Requirement: A title page is laid out by the theme

The place, alignment, typeface, size, colour and margins of the title, the
subtitle, the authors and the revision SHALL be the theme's, as SHALL the page's
colour. Under the default theme they SHALL stand at the right, with the title
55% of the way down the area inside the margins, in grey.

#### Scenario: A book under the default theme

- **WHEN** a book with a subtitle, an author and a revision is rendered
- **THEN** the title is 27 points, coloured `999999`, and set to the right
- **AND** each part is within half a point of its place in the reference

#### Scenario: A theme that centres it

- **WHEN** a theme sets `title-page: text-align: center` and the title's `top`
  to 10%
- **THEN** all four parts are centred, beginning near the top

### Requirement: The contents are set by the theme

The indent, line height, typeface, colour and dots of the contents SHALL be the
theme's, by level where the theme says so, and so SHALL the levels that have
dots. A long entry SHALL NOT run under its page number.

#### Scenario: Dots for some levels

- **WHEN** a theme sets `toc: dot-leader: levels: 2`
- **THEN** only entries of that level have dots
- **AND** every entry has its page number at the right

### Requirement: The footer is drawn by the theme

The footer's height, rule, colours and text style SHALL be the theme's. Under
the default theme a rule a quarter of a point thick, coloured `DDDDDD`, SHALL
stand above the page number, which is 9 points.

#### Scenario: By default

- **WHEN** an article of one page is rendered
- **THEN** its foot has that rule across the text's width, and "1" at the right

#### Scenario: No footer

- **WHEN** the document sets `nofooter`
- **THEN** neither the rule nor the number appears

### Requirement: A document sets its own page

`pdf-page-size`, `pdf-page-layout`, `pdf-page-margin` and `text-align` in the
header SHALL override the theme's. A size SHALL be a name Asciidoctor PDF
knows or two lengths. A value that means nothing SHALL be reported and the
theme's used. A section with a theme of its own SHALL keep that theme's page.

#### Scenario: A letter page on its side

- **WHEN** a document sets `pdf-page-size` to "Letter" and `pdf-page-layout` to
  "landscape"
- **THEN** its pages are 792 by 612 points and nothing is reported

#### Scenario: Two lengths

- **WHEN** a document sets `pdf-page-size` to `[8in, 10in]`
- **THEN** its pages have that size

#### Scenario: A size nobody knows

- **WHEN** a document sets `pdf-page-size` to "Folio9"
- **THEN** its theme's size is used
- **AND** the attribute is named in the skipped report, with its location

### Requirement: Attributes this system does not act on are reported

A document attribute that asks Asciidoctor PDF for something about the title
page, the outline, the page or the theme that this system does not do SHALL be
named in the skipped report, with its location.

#### Scenario: A cover is reported

- **WHEN** a document sets `front-cover-image`
- **THEN** it renders without a cover
- **AND** the attribute is named in the skipped report

## REMOVED Requirements

### Requirement: Presentation attributes nothing acts on are reported

**Reason**: A document now sets its own page size, so the scenario that
reported `pdf-page-size` no longer holds, and a MODIFIED block cannot drop it.
The requirement is set again, unchanged but for its example, as "Attributes
this system does not act on are reported".
**Migration**: None; the same attributes are reported, less the four a
document now sets.
