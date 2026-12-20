## ADDED Requirements

### Requirement: A theme says how a PDF opens

A document's theme SHALL carry what a viewer shows beside the page (the outline,
small pages, nothing, or the whole screen) and how the first page is fitted to
the window. A section's theme SHALL have no say in either.

#### Scenario: A theme that asks for no panel

- **WHEN** the document's theme asks for nothing beside the page
- **THEN** the PDF asks for no panel, unless the document's attribute does

#### Scenario: A section's theme

- **WHEN** a section's theme asks for another way to open
- **THEN** the PDF opens as the document's theme says
- **AND** the section begins no page for it
