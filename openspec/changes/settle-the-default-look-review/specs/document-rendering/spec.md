## ADDED Requirements

### Requirement: Media is reported only for what is not done

The system SHALL NOT report `:media: print` or `:media: screen`. It SHALL
report `:media: prepress`, saying that the blank pages that start a chapter
on a right-hand page and the alternating inner and outer margins are not
done.

#### Scenario: Print

- **WHEN** a document sets `:media: print` and names no theme
- **THEN** it is set in `default-for-print`, and `media` is not reported

#### Scenario: Prepress

- **WHEN** a document sets `:media: prepress`
- **THEN** `media` is reported, with what of prepress is not done

### Requirement: A box divided by a page is marked without slowing layout

The system SHALL mark the edges where a page divides a box as before, and the
cost of laying out a box SHALL NOT grow with the number of boxes in the
document.

#### Scenario: A box over two pages

- **WHEN** an example block runs from one page onto the next
- **THEN** dashes are drawn along its edges at the foot of the first page and
  the head of the second, as before

#### Scenario: Many boxes

- **WHEN** a document has 3,000 example blocks
- **THEN** it renders in about half the time it took with a script in every
  box, or less

### Requirement: What a document stands for is bounded

The system SHALL refuse a document whose text, once its attribute references
are replaced, is longer than its source by more than 1 MiB, a document whose
references could stand for more than 16 MiB, and a document with more than
2,000 attribute entries, naming the limit passed.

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

- **WHEN** a document has 2,001 attribute entries
- **THEN** it is refused before it is parsed, naming the limit of 2,000

### Requirement: What is counted before parsing is what the parser takes

Before parsing, the system SHALL count a reference only by what its name
could be set to and only where the parser could replace it, and an entry
only where the parser could read one, and SHALL never count less than the
parser takes. A document that quotes code holding braces or entry lines
SHALL NOT be refused for them.

#### Scenario: Braces in code

- **WHEN** a document holds a listing of 4,200 lines of f-strings and URL
  templates, or a long `:description:` and 900 lines of `url /users/{id}`
- **THEN** it renders

#### Scenario: Entry lines that are not entries

- **WHEN** a document has 1,100 listings each holding an entry line, 500
  entry lines in a comment block and 500 under a conditional left out
- **THEN** it renders
