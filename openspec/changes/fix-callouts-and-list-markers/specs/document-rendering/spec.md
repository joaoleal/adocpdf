## ADDED Requirements

### Requirement: Text with no place to break stays inside its line's width

A run of characters that offers no place to break and is wider than the line it
stands in SHALL be broken between two characters, as often as it needs, and
SHALL begin on a line of its own. No character SHALL be lost or added, on the
page or in text copied from it, and no hyphen set. This SHALL hold for all text,
code included, inside any block.

#### Scenario: A key in a listing

- **WHEN** a listing's line is 143 characters without a space, wider than the
  page
- **THEN** all 143 are inside the margins, on as many lines as they need

#### Scenario: A literal block, and code inside other blocks

- **WHEN** such a line is in a literal block, or in a listing attached to a list
  item or inside an example
- **THEN** it stays inside that block's width

#### Scenario: A word in a paragraph

- **WHEN** a paragraph reads "Start", that run, "end."
- **THEN** "Start" ends its line, the run follows on lines of its own, and "end."
  comes after it

#### Scenario: Everywhere else

- **WHEN** the run is in a heading, the document's title, a block's title, an
  entry of the contents, a list item, a term, a quotation, a verse, an
  admonition, a sidebar, or formatted text
- **THEN** it stays inside the width of each, with nothing lost

#### Scenario: Copied text

- **WHEN** the text of such a page is extracted
- **THEN** the run's characters are the source's, in order, with nothing between
  them but the ends of lines

### Requirement: Text that can break is not changed

A line that has places to break SHALL break there and not between two other
characters, whether at spaces, at the hyphens of a compound or in an address. A
run that fits its line's width SHALL NOT be broken.

#### Scenario: Long code with spaces

- **WHEN** a listing has an indented line of thirty words, wider than the page
- **THEN** it wraps between words, as it does today

#### Scenario: A long address

- **WHEN** a paragraph holds an address of fifteen segments, wider than the page
- **THEN** it breaks after a slash

#### Scenario: A word that just fits

- **WHEN** a word is as wide as its line
- **THEN** it is set whole
