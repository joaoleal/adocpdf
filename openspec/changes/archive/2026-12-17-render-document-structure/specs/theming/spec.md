## ADDED Requirements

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
