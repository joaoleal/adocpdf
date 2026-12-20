## ADDED Requirements

### Requirement: An admonition's label stands beside its text

An admonition's label SHALL stand at the left of its text, separated by the
theme's rule, and placed and cased as the theme says. The block's title SHALL be
inside, above the text. Where the text goes on to another page, so SHALL the
rule.

#### Scenario: A titled note

- **WHEN** a note with a title and two blocks is set under the default theme
- **THEN** "NOTE" is at the left, halfway down
- **AND** the title and both blocks are at the right of a thin rule

#### Scenario: An admonition over two pages

- **WHEN** an admonition is longer than what is left of the page
- **THEN** it goes on at the top of the next, behind the same rule
- **AND** the label appears once

### Requirement: A description keeps to its term

Where a page ends between a term and the first line of its description, the
term SHALL move to the next page with it.

#### Scenario: A term at the foot of a page

- **WHEN** a page has room for a term but not for a line below it
- **THEN** the term begins the next page

### Requirement: A verbatim block can be made to fit

Where a verbatim block has the `autofit` option, or the document sets
`autofit-option`, its text SHALL be made small enough for its longest line, but
no smaller than the theme's least size. Lines still too long SHALL wrap.

#### Scenario: A line slightly too long

- **WHEN** such a block's longest line is a tenth too wide
- **THEN** the block is set smaller, each line on one line
- **AND** the option is not reported

#### Scenario: A line far too long

- **WHEN** its longest line would need text smaller than the least size
- **THEN** the text has the least size, and that line wraps inside the box

#### Scenario: Lines that fit

- **WHEN** every line fits already
- **THEN** the option changes nothing

## MODIFIED Requirements

### Requirement: Lists render with their structure

The system SHALL render unordered, ordered and description lists, nested to the
depth the source uses, each level indented relative to its parent. An unordered
list item SHALL carry a marker and an ordered one a numeral reflecting its
position, unless the source asks for none. A description list SHALL set each
term above its description, unless the source asks for another arrangement.

#### Scenario: A nested unordered list is indented

- **WHEN** an unordered list contains a nested unordered list
- **THEN** both levels render as lists
- **AND** the nested level is indented relative to its parent

#### Scenario: An ordered list numbers its items

- **WHEN** an ordered list contains three items
- **THEN** the items are numbered in order

#### Scenario: An ordered list counts from a declared start

- **WHEN** an ordered list declares a starting number
- **THEN** its first item carries that number
- **AND** the items after it continue from there

#### Scenario: A marker sits beside the text it marks

- **WHEN** a list item holds a single short line of text
- **THEN** the marker and the first line of that text are set on one line
- **AND** this holds for unordered and ordered items alike

#### Scenario: An item's text does not start a line of its own

- **WHEN** a list item's text is short enough to fit beside its marker
- **THEN** no line of the output contains the marker and nothing else

#### Scenario: A description list pairs terms with descriptions

- **WHEN** a description list defines two terms
- **THEN** each term stands on a line of its own
- **AND** its description is below it, indented

#### Scenario: A continuation keeps a block inside its item

- **WHEN** a list item is followed by a continuation and a further paragraph
- **THEN** that paragraph renders as part of the item
- **AND** the list continues afterwards rather than restarting

#### Scenario: A list asks for no marker

- **WHEN** a numbered list is declared `unstyled`, or a bulleted one `none`
- **THEN** its items render with no numeral and no bullet
- **AND** nothing is named in the skipped report
