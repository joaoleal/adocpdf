## MODIFIED Requirements

### Requirement: Breaks are honoured

The system SHALL render a thematic break as a visible division in the flow of
the text, and SHALL start a new page where the source asks for a page break,
inside another block as well as between blocks.

A page break SHALL NOT make the render fail or lose content. A page SHALL be
left without text only where a block begins with a page break, which is made
both before the block and inside it.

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
- **AND** what the block draws reaches the foot of the first page

#### Scenario: A page break that opens a block is made twice

- **WHEN** a titled example or sidebar begins with a page break and then has a
  paragraph
- **THEN** its title and an empty box are on the next page
- **AND** the paragraph is on the page after that, still set as part of the
  block

#### Scenario: A block holding only a page break has a page to itself

- **WHEN** an example holding nothing but a page break stands between two
  paragraphs
- **THEN** the first paragraph, the empty box and the second paragraph are each
  on a page of their own
- **AND** the page with the empty box is numbered like any other

#### Scenario: An open block leaves nothing behind

- **WHEN** an open block without a title holds nothing but a page break
- **THEN** the document has the pages it would have with the page break alone

#### Scenario: A titled admonition stays where it is

- **WHEN** an admonition with a title begins with a page break
- **THEN** its title and its label are on the page they would be on without it
- **AND** its text is on the next page

#### Scenario: A titled abstract stays where it is

- **WHEN** an abstract block with a title begins with a page break
- **THEN** its title is on the page it would be on without it
- **AND** its text is on the next page

#### Scenario: A list item keeps its marker

- **WHEN** a list item begins with a page break
- **THEN** its marker is on the page it would be on without it
- **AND** its text is on the next page

#### Scenario: A page break that closes a block moves what follows

- **WHEN** a block ends with a page break and a paragraph follows it
- **THEN** the paragraph is on the next page and the block is not divided

#### Scenario: A quote's attribution follows the break that ends the quote

- **WHEN** a quote that says who it is from ends with a page break
- **THEN** the attribution is on the next page

#### Scenario: A break in nested blocks

- **WHEN** a page break is inside a list item inside an example inside a
  sidebar
- **THEN** the render succeeds and no content is lost
