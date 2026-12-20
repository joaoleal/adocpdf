## ADDED Requirements

### Requirement: The attributes that choose a theme hold for the document

`pdf-theme`, `pdf-themesdir`, `pdf-fontsdir` and `media` SHALL be read from the
header and SHALL NOT be reported where they take effect. One in the body SHALL
change nothing and be reported. Where `--theme` chose the theme, a `pdf-theme`
that lost to it SHALL NOT be reported.

#### Scenario: In the header

- **WHEN** a header names a theme that exists
- **THEN** the skipped report does not name the attribute

#### Scenario: In the body

- **WHEN** `pdf-theme` is set after the first section
- **THEN** the document keeps its theme
- **AND** the attribute is named in the skipped report, with its location
