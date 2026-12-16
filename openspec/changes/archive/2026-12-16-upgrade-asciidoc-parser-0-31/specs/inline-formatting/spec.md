## ADDED Requirements

### Requirement: A passthrough naming its own substitutions keeps its text

A passthrough that names its own substitutions SHALL reach the page as the text
the author wrote inside it, and SHALL be reported as a skipped construct. Its
substitutions are not applied, and nothing they would produce SHALL reach the
page.

#### Scenario: A passthrough naming its own substitutions keeps its text

- **WHEN** a paragraph contains a passthrough macro carrying an explicit
  substitution list, as in `pass:q[*bold* <b>tag</b>]`
- **THEN** the text inside the brackets appears on the page exactly as written,
  delimiters included
- **AND** no markup, tag or attribute produced by applying that list appears
  on the page
- **AND** the report names the passthrough and its source location

#### Scenario: A plain passthrough is unaffected

- **WHEN** a paragraph contains a passthrough with no substitution list, as in
  `pass:[*x*]` or `+++*x*+++`
- **THEN** the text appears exactly as written
- **AND** nothing is reported as skipped
