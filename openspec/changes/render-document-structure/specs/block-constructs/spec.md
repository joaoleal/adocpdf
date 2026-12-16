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
