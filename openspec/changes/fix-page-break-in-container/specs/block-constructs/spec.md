## MODIFIED Requirements

### Requirement: Breaks are honoured

The system SHALL render a thematic break as a visible division in the flow of
the text, and SHALL start a new page where the source asks for a page break,
inside another block as well as between blocks.

A page break SHALL NOT make the render fail, lose content, or leave a page
blank.

#### Scenario: A page break starts a new page

- **WHEN** a document contains a page break between two paragraphs
- **THEN** the second paragraph begins on a later page than the first

#### Scenario: A thematic break divides the text

- **WHEN** a document contains a thematic break between two paragraphs
- **THEN** a visible division appears between them
- **AND** no page break results

#### Scenario: A page break inside a block divides it

- **WHEN** an example, a sidebar, an open block, a quote, an admonition or a
  list item contains a page break between two paragraphs
- **THEN** the render succeeds
- **AND** the second paragraph is on the page after the first, still set as
  part of the block

#### Scenario: A page break that opens a block moves the block

- **WHEN** a titled block begins with a page break
- **THEN** its title and its content are both on the next page
- **AND** no empty piece of the block is left before it

#### Scenario: A page break that closes a block moves what follows

- **WHEN** a block ends with a page break and a paragraph follows it
- **THEN** the paragraph is on the next page and the block is not divided

#### Scenario: A break in nested blocks

- **WHEN** a page break is inside a list item inside an example inside a
  sidebar
- **THEN** the render succeeds and no content is lost
