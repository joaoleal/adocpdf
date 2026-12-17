## ADDED Requirements

### Requirement: The titles of the preface and the contents keep their formatting

Formatting, replacements and attribute references in `preface-title` and
`toc-title` SHALL be honoured on the page and in the contents. The document
outline SHALL show their plain text. A reference to an attribute that is not
set where the title is written SHALL be reported, as elsewhere.

#### Scenario: A formatted preface title

- **WHEN** a book sets `product` to "thing" and then `preface-title` to
  `A *bold* {product} _start_`
- **THEN** its heading reads "A bold thing start" with "bold" set bold and
  "start" italic, in the body and in the contents
- **AND** the outline has "A bold thing start"

#### Scenario: A title that looks like an instruction

- **WHEN** a preface title holds text in the layout engine's own syntax
- **THEN** it appears as literal text

### Requirement: The document outline begins with the document's title

The outline SHALL begin with the document's title as plain text, or with
`outline-title` where the document gives one, as it is written. It SHALL lead
to the first page. Beside it SHALL be the contents, where the document has one
with a title, and then the sections. `outline` unset SHALL leave the whole
outline out.

#### Scenario: A book's outline

- **WHEN** a book titled "Doc *Bold* Title: Sub" has contents and two chapters
- **THEN** its outline reads "Doc Bold Title: Sub", "Table of Contents" and the
  two chapters, all at the same depth

#### Scenario: A title of its own

- **WHEN** a document sets `outline-title` to "Custom"
- **THEN** its outline begins with "Custom" and the page is unchanged

#### Scenario: No outline

- **WHEN** a document unsets `outline`
- **THEN** the PDF has no outline

### Requirement: The outline goes as deep as the document asks

The outline SHALL list sections to the depth `outlinelevels` gives, or else
`toclevels`. `outlinelevels` on a section SHALL hold for the sections in it. A
second number, as in `3:1`, SHALL say how many levels are open when the PDF is
opened; without it all SHALL be. A value that is not a depth SHALL be reported,
and `toclevels` used.

#### Scenario: The depth of the contents

- **WHEN** a document sets `toclevels` to 1 and has three levels of sections
- **THEN** its outline lists only the first of them

#### Scenario: Deeper than the contents

- **WHEN** it also sets `outlinelevels` to `2:1`
- **THEN** the outline lists two levels, with the sections of the first open

#### Scenario: A section's own depth

- **WHEN** a chapter is marked `[outlinelevels=1]` in that document
- **THEN** the chapter is listed and the sections in it are not

#### Scenario: A value that is not a depth

- **WHEN** a document sets `outlinelevels` to "deep"
- **THEN** the outline goes to `toclevels`
- **AND** the attribute is named in the skipped report, with its location

### Requirement: A PDF opens as its theme and document ask

A PDF SHALL open with its outline showing and its first page fitted to the
width of the window, as Asciidoctor PDF's do, unless the theme or the
document's `pdf-page-mode` says otherwise. A value nothing knows SHALL be
reported. Adding this to a PDF SHALL NOT change its pages.

#### Scenario: By default

- **WHEN** a document is rendered with the default theme
- **THEN** the PDF asks a viewer to show its outline and fit the page's width

#### Scenario: Pages alone

- **WHEN** a document sets `pdf-page-mode` to `none`
- **THEN** the PDF asks for no panel

#### Scenario: Rendered twice

- **WHEN** the same document is rendered twice
- **THEN** the two PDFs are byte-identical
