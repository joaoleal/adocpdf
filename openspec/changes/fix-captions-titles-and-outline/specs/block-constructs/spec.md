## ADDED Requirements

### Requirement: A titled example or listing carries its caption

The title of an example SHALL begin with the document's `example-caption`
("Example" by default) and a number that counts such examples. A listing's
SHALL do so only where `listing-caption` is set. A block that gives its own
`caption` SHALL have that before its title, and SHALL NOT be counted. Any other
titled block SHALL have its title alone.

#### Scenario: Two titled examples

- **WHEN** a document has an example titled "First" and one titled "Second"
- **THEN** they read "Example 1. First" and "Example 2. Second"

#### Scenario: A caption that is turned off and back on

- **WHEN** after one numbered example `example-caption` is unset, an example
  titled "Plain" follows, and then the caption is set to "Exhibit"
- **THEN** "Plain" stands alone
- **AND** the next reads "Exhibit 2. …"

#### Scenario: A caption of the block's own

- **WHEN** an example says `[caption="Special: "]` and is titled "Custom"
- **THEN** it reads "Special: Custom", and the next example's number is not
  affected

#### Scenario: Listings

- **WHEN** a document has a titled listing and does not set `listing-caption`
- **THEN** the listing's title stands alone

#### Scenario: An untitled example

- **WHEN** an example has no title
- **THEN** it has no caption and takes no number

### Requirement: Nested examples are numbered as Asciidoctor numbers them

Where a numbered example holds another, the inner SHALL take the lower number,
because Asciidoctor counts an example when it ends.

#### Scenario: An example in an example

- **WHEN** an example titled "Outer" holds one titled "Inner"
- **THEN** they read "Example 2. Outer" and "Example 1. Inner"

### Requirement: The first paragraph of a preamble leads

In a document with a title and sections, the first block of the preamble SHALL
be set as a lead paragraph where it is a paragraph without a role.

#### Scenario: A preamble's first paragraph

- **WHEN** an article has two paragraphs before its first section
- **THEN** the first is set as a lead paragraph and the second is not

#### Scenario: A first paragraph with a role

- **WHEN** the first paragraph of the preamble has the role `text-right`
- **THEN** it is set to the right and not as a lead paragraph

#### Scenario: No sections

- **WHEN** a document has no sections
- **THEN** no paragraph leads unless it says so
