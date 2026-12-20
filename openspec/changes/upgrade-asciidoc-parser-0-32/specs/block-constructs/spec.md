## MODIFIED Requirements

### Requirement: What a document counts and defines holds in every list

Counters and footnote numbers SHALL go on, and attributes, those of the document
itself included, SHALL have their values, wherever in a list a block stands and
whatever block is attached before it. Each counter SHALL advance once for each
place it is written, and each footnote SHALL be numbered once, wherever it
stands: in a description list's term, or in a block title inside a list or
right after one.

#### Scenario: Counters after an attached paragraph

- **WHEN** a counter is used in an item, in an item after an attached literal or
  code paragraph, and in a paragraph after the list
- **THEN** the three print 1, 2 and 3

#### Scenario: Footnotes after an attached paragraph

- **WHEN** a footnote stands in an item after an attached code paragraph, and
  another after the list
- **THEN** they are numbered 1 and 2

#### Scenario: The author

- **WHEN** `{author}` stands in an item after an attached paragraph
- **THEN** the author's name is printed
- **AND** nothing is reported

#### Scenario: Counters in the terms of a description list

- **WHEN** a description list has the terms `a {counter:n}` and
  `b {counter:n}`
- **THEN** the terms print `a 1` and `b 2`

#### Scenario: A counter in the title of an attached block

- **WHEN** an item has an attached block titled `.T {counter:n}`, and the
  paragraph after the list holds `b {counter:n}`
- **THEN** they print `T 1` and `b 2`

#### Scenario: A footnote in the title of an attached block

- **WHEN** an item has an attached block titled `.T footnote:[one]` whose
  text holds `b footnote:[two]`
- **THEN** the footnotes are numbered 1 and 2
