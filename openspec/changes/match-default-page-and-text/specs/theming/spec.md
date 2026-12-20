## ADDED Requirements

### Requirement: The default look is Asciidoctor PDF's

A document that names no theme SHALL be set as Asciidoctor PDF 2.3 sets it with
its default theme: the same page, typefaces, sizes, colours, spacing and
alignment, for everything this system renders. Where its lines break, and what
follows from that, SHALL be this system's own.

#### Scenario: Body text

- **WHEN** a document with no theme has a paragraph
- **THEN** it is set in Noto Serif at 10.5 points, coloured `333333`, justified,
  on A4 with margins of 0.5 inch above and 0.67 inch elsewhere

#### Scenario: Characters Noto Serif lacks

- **WHEN** a document with no theme has the text `★ שלום 😀`
- **THEN** every character of it is printed, from the last-resort typeface, and
  the words around it are in Noto Serif

#### Scenario: A page of short lines

- **WHEN** headings, paragraphs and titled blocks that fit on one line each are
  rendered by both programs
- **THEN** each is within half a point of its place in the reference's page

### Requirement: A theme styles text by category

A theme SHALL be able to set the typeface, size, style, colour, kerning, letter
case, decoration and, where the reference has the key, line height of body
text, headings by level, inline code, marked text, captions, the abstract, the
title page's parts, the contents and the footer. What it leaves out SHALL be
inherited as there.

#### Scenario: One heading level

- **WHEN** a theme sets `heading: h3-font-color` and nothing else of it
- **THEN** only headings of that level change, and only their colour

#### Scenario: Sizes relative to others

- **WHEN** a theme gives a role the size `1.2em`
- **THEN** text with it is 1.2 times the text around it

#### Scenario: Letter case

- **WHEN** a theme sets `heading: text-transform: uppercase`
- **THEN** headings are set in capitals, formatting in them kept
- **AND** the outline shows the title as the source wrote it

#### Scenario: A style the typeface has no face for

- **WHEN** a theme asks for a style its catalog does not give
- **THEN** the render fails, naming the family, the style and the key

### Requirement: A theme can define roles

A key `role: NAME` SHALL style inline text and paragraphs with that role, with
the properties the reference gives roles. A role that a theme styles SHALL NOT
be reported. One that no theme styles SHALL be reported as before.

#### Scenario: A role of the author's

- **WHEN** a theme sets `role: red: font-color: FF0000` and the text has
  `[.red]#stop#`
- **THEN** "stop" is red and nothing is reported

#### Scenario: A role nobody styles

- **WHEN** the text has `[.blue]#go#`
- **THEN** "go" is printed as plain text and the role is reported

### Requirement: Bold and italic replace a category's style

Inline formatting in text that a theme sets italic or bold SHALL give the style
the source asks for rather than add to it, as Asciidoctor PDF does.

#### Scenario: A bold word in a caption

- **WHEN** an example titled "First *bold*" is set under the default theme,
  whose captions are italic
- **THEN** "First" is italic and "bold" is bold and upright

### Requirement: A line's height comes from its typeface and theme

A line SHALL be as tall as its typeface's own ascent and descent at its size,
plus the share the theme's line height adds, which may take away. Text of
another typeface or size within a line SHALL NOT move the lines below it.

#### Scenario: Body text

- **WHEN** a paragraph of three lines is set under the default theme
- **THEN** its baselines are 15.8 points apart

#### Scenario: Inline code in a paragraph

- **WHEN** one of those lines holds inline code
- **THEN** the distances are unchanged

### Requirement: The abstract's first line may have a style of its own

A theme SHALL be able to give the first line of the abstract another colour and
style. The line SHALL break where the text in that style fills the measure.

#### Scenario: The default abstract

- **WHEN** an abstract of three lines is set under the default theme
- **THEN** its first line is bold italic, the rest italic, all at 13 points and
  coloured `5C6266`

#### Scenario: One short line

- **WHEN** an abstract fits on one line
- **THEN** that line is bold italic, and nothing follows it

### Requirement: A heading keeps what follows on its page

A theme SHALL be able to say how much room must remain below a heading. Where
there is less, the heading SHALL begin the next page.

#### Scenario: A heading near the foot

- **WHEN** a heading would leave less room below it than the theme asks for
- **THEN** it is the first thing on the next page
