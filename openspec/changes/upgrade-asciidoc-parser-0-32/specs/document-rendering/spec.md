## ADDED Requirements

### Requirement: What a document's references stand for is bounded

The system SHALL refuse a document whose text, once its attribute references
are replaced, is longer than its source by more than 1 MiB, and a document
whose references could stand for more than 16 MiB, naming the limit passed.
The number of attribute entries a document has SHALL NOT be limited.

#### Scenario: A long attribute referred to many times

- **WHEN** a 66 KB document refers 20,000 times to a 4 KB attribute
- **THEN** it is refused in under 2 seconds, before it is parsed, naming
  the limit of 16 MiB

#### Scenario: Fewer references to a long attribute

- **WHEN** a document refers 300 times to a 4 KB attribute
- **THEN** it is refused, naming the limit of 1 MiB

#### Scenario: A few references

- **WHEN** a document refers ten times to a 4 KB attribute
- **THEN** it renders

#### Scenario: Many attribute entries

- **WHEN** a document has 4,000 attribute entries, each after a paragraph
- **THEN** it renders

## MODIFIED Requirements

### Requirement: What is counted before parsing is what the parser takes

Before parsing, the system SHALL count a reference only by what its name
could be set to and only where the parser could replace it, and SHALL never
count less than the parser takes. A document that quotes code holding braces
or entry lines SHALL NOT be refused for them.

#### Scenario: Braces in code

- **WHEN** a document holds a listing of 4,200 lines of f-strings and URL
  templates, or a long `:description:` and 900 lines of `url /users/{id}`
- **THEN** it renders

#### Scenario: Entry lines that are not entries

- **WHEN** a document has 1,100 listings each holding an entry line, 500
  entry lines in a comment block and 500 under a conditional left out
- **THEN** it renders

## REMOVED Requirements

### Requirement: What a document stands for is bounded

**Reason**: It also refused a document with more than 2,000 attribute
entries, to guard the memory of asciidoc-parser 0.31.3 (asciidoc-parser#1463).
0.32.0 fixed that memory, and the user approved removing the limit on
2026-12-19.

**Migration**: The two limits on references are kept, unchanged, under "What
a document's references stand for is bounded". A document with more than
2,000 entries now renders.
