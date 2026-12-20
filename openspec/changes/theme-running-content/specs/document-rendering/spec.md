## ADDED Requirements

### Requirement: A theme writes the header and the footer

A theme SHALL be able to give the header and the footer text at the left, the
centre and the right, for right-hand and left-hand pages each, with inline
formatting. Such text SHALL be content only. Where the theme gives a header
nothing to say, there SHALL be none.

#### Scenario: A title and a page number

- **WHEN** a theme puts `{document-title}` at the left of the header and
  `Page {page-number} of {page-count}` at the right of the footer
- **THEN** each page of a body of three pages has the document's title above and
  "Page 1 of 3", "Page 2 of 3" and "Page 3 of 3" below

#### Scenario: Left-hand pages

- **WHEN** a theme gives left-hand pages another text
- **THEN** the second page has it and the first does not

#### Scenario: Text that looks like an instruction

- **WHEN** a header's text holds the layout engine's own syntax
- **THEN** it is printed as it is written

### Requirement: The header and the footer name where the reader is

In their text `{part-title}`, `{chapter-title}`, `{section-title}` and
`{section-or-chapter-title}` SHALL be those of the page, as Asciidoctor PDF
finds them, to the depth and in the form the theme asks for. One with nothing to
name SHALL be empty.

#### Scenario: A chapter over several pages

- **WHEN** a chapter runs over three pages and the header has `{chapter-title}`
- **THEN** all three have its title

#### Scenario: Two sections on a page

- **WHEN** a page has the end of one section and the beginning of another
- **THEN** `{section-title}` is the one that begins

#### Scenario: Pages before the first chapter

- **WHEN** a book has a preamble before its first chapter
- **THEN** `{chapter-title}` there is the preface's title, or "Preface"

### Requirement: The header and the footer may use the document's attributes

Any other `{name}` in their text SHALL be the document's attribute at its end.
A line of the text that names an attribute that is not set SHALL be left out of
the page, as in Asciidoctor PDF. It SHALL be reported once for each attribute
and place in the theme, with the theme's file and line, and not once a page.

#### Scenario: A revision

- **WHEN** the footer has `{revnumber}` and the document's revision is 1.2
- **THEN** the footer has "1.2"

#### Scenario: An attribute that is not set

- **WHEN** a theme's footer has the line `{department}` and the line
  `Page {page-number}`, and the document does not set `department`
- **THEN** every page has the second line and not the first
- **AND** the report says "`department` is not set", with the theme's file and
  line

#### Scenario: Many pages, one report

- **WHEN** that document has fifty pages
- **THEN** the report names `department` once

#### Scenario: Two places in the theme

- **WHEN** `{department}` is in the text for right-hand pages and, on another
  line of the theme, in that for left-hand ones
- **THEN** it is reported twice, each with its own line

#### Scenario: A value that looks like an instruction

- **WHEN** an attribute's value holds the layout engine's own syntax
- **THEN** it is printed as it is written

### Requirement: A document can leave the header out

`noheader` SHALL leave the header out as `nofooter` leaves the footer out, and
both SHALL start where the theme or the document says. `pdf-folio-placement`
SHALL say which pages are right-hand ones. A value nothing knows SHALL be
reported.

#### Scenario: No header

- **WHEN** a theme has a header and the document sets `noheader`
- **THEN** no page has it, and footers are unchanged

#### Scenario: Sides by the sheet

- **WHEN** a book with two pages before its body sets `pdf-folio-placement` to
  `physical-inverted`
- **THEN** the first page of its body is a left-hand page
