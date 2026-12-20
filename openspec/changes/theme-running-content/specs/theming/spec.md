## ADDED Requirements

### Requirement: A theme arranges the header and the footer

A theme SHALL be able to set the height, margin, padding, background, rules,
text style and vertical place of each, and the width and alignment of its
columns, on right-hand and left-hand pages. The body SHALL NOT be moved by them.

#### Scenario: Columns

- **WHEN** a theme sets `footer: columns: <25% =50% >25%` and gives all three
  text
- **THEN** they are set left, centred and right in columns of those widths

#### Scenario: Columns that mean nothing

- **WHEN** a theme's `columns` cannot be read
- **THEN** the key is reported, and three equal columns are used

### Requirement: A theme can set the body in columns

A theme SHALL be able to set the body of a document that is not a book in
columns with a gap, below the document's title. A book SHALL keep one column, as
in Asciidoctor PDF. A section whose theme has another number of columns SHALL
begin a new page.

#### Scenario: Two columns

- **WHEN** a theme sets `page: columns: 2` and an article fills one column
- **THEN** its text goes on at the top of the second, on the same page
- **AND** its title is above both

#### Scenario: A book

- **WHEN** a book is rendered with that theme
- **THEN** it has one column

### Requirement: Margins can differ by side for print

Where `media` is `prepress`, the side margins SHALL be the theme's inner and
outer ones, the inner at the left of a right-hand page.

#### Scenario: Two facing pages

- **WHEN** such a document has an inner margin of 1 inch and an outer of 0.5
- **THEN** the text of its first page begins 1 inch from the left, and that of
  its second 0.5

#### Scenario: For the screen

- **WHEN** `media` is not set
- **THEN** the two keys change nothing

### Requirement: A theme decides what begins a page

A theme SHALL say whether a part and a chapter begin a new page, whether what
follows a part does, and how far sections below the chapter are indented.

#### Scenario: Chapters that run on

- **WHEN** a book's theme sets `heading: chapter-break-before: auto`
- **THEN** a chapter follows the one before it on the same page

#### Scenario: Indented sections

- **WHEN** a theme sets `section: indent: 36`
- **THEN** body text is 36 points in from both sides, and headings are not
