## ADDED Requirements

### Requirement: Middle dots side by side keep their width

The system SHALL give each middle dot (U+00B7) its full width, whatever is
next to it.

#### Scenario: Five dots

- **WHEN** a paragraph in Helvetica has `a·····b`
- **THEN** the five dots are as wide as five times one dot, as in Asciidoctor
  PDF

#### Scenario: Nothing else moves

- **WHEN** a paragraph has one middle dot between words
- **THEN** it is set exactly as before
