## ADDED Requirements

### Requirement: A document is converted for PDF

The system SHALL define the attributes Asciidoctor PDF defines for its
backend, with the values it gives them, and SHALL let a document change those
it lets a document change, and no others.

#### Scenario: Text kept for print is printed

- **WHEN** a document has `ifdef::backend-pdf[]`, a line, and `endif::[]`
- **THEN** the line is printed

#### Scenario: Text kept for HTML is not

- **WHEN** a document has `ifdef::backend-html5[]`, a line, and `endif::[]`
- **THEN** the line is not printed

#### Scenario: The values read back as there

- **WHEN** a document prints `{backend}`, `{outfilesuffix}` and `{filetype}`
- **THEN** it prints `pdf`, `.pdf` and `pdf`

#### Scenario: A document cannot change the backend

- **WHEN** a document's header says `:backend: html5`
- **THEN** `ifdef::backend-pdf[]` content is printed and `ifdef::backend-html5[]`
  content is not

#### Scenario: A document can unset a flag

- **WHEN** a document says `:backend-pdf!:`
- **THEN** `ifdef::backend-pdf[]` content after it is not printed

#### Scenario: The doctype joins the flags

- **WHEN** a book has `ifdef::backend-pdf-doctype-book[]` and
  `ifdef::basebackend-html-doctype-book[]` content
- **THEN** both are printed
- **AND** `ifdef::backend-pdf-doctype-article[]` content is not

### Requirement: A footer stands where Asciidoctor PDF puts it

The system SHALL place a footer's text, at the top, the middle or the bottom
of the footer, where Asciidoctor PDF places it under the same theme.

#### Scenario: The base theme's footer

- **WHEN** a document is rendered with `pdf-theme: base`
- **THEN** its page number is where Asciidoctor PDF puts it, to half a point

#### Scenario: A centred footer of the default theme

- **WHEN** a theme extends `default` and sets `footer: vertical-align: middle`
- **THEN** the page number is where Asciidoctor PDF puts it, to half a point
