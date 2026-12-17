## ADDED Requirements

### Requirement: A glossary list is set as a description list

A description list declared as a glossary SHALL be set with each term and its
definition, as a description list is, and its glossary style SHALL NOT be
reported as unhonoured.

#### Scenario: A glossary list renders without a report

- **WHEN** a description list is declared a glossary
- **THEN** each term is set with its definition, as in a description list
- **AND** the glossary style is not named in the skipped report

#### Scenario: Other list styles are still reported

- **WHEN** a list declares a style this renderer does not honour, such as
  bibliography
- **THEN** every item still renders
- **AND** the style is named in the skipped report

### Requirement: A title or attributes after a blank line begin a list

Where a block title or an attribute list stands after a blank line and before a
list item, the item SHALL begin a new list, with that title, marker and
starting number, whatever the item before it ends with. What the attribute list
asks for that is not honoured SHALL be named in the skipped report.

#### Scenario: A numbered list after a page break

- **WHEN** an item of a numbered list ends with an attached page break, and
  after a blank line `.Steps` and `[start=4]` stand before the next item
- **THEN** the next item begins a list titled "Steps" and is numbered 4

#### Scenario: No blank line

- **WHEN** nothing but an attribute list, with no blank line before it, stands
  between an attached page break and the next item
- **THEN** the item belongs to the same list and takes the next number
