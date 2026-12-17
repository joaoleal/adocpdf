## ADDED Requirements

### Requirement: A glossary list is set as a description list

A description list declared as a glossary SHALL be set with each term and its
definition, as a description list is, and its glossary style SHALL NOT be
reported as unhonoured.

#### Scenario: A glossary list renders without a report

- **WHEN** a description list is declared a glossary
- **THEN** each term is set with its definition, as in a description list
- **AND** the glossary style is not named in the skipped report

#### Scenario: Other list styles are still reported

- **WHEN** a list declares a style this renderer does not honour, such as
  bibliography
- **THEN** every item still renders
- **AND** the style is named in the skipped report

### Requirement: A title or attributes after a blank line begin a list

Where a block title or an attribute list stands after a blank line and before a
list item, the item SHALL begin a new list, with that title, marker and
starting number, whatever the item before it ends with. What the attribute list
asks for that is not honoured SHALL be named in the skipped report.

#### Scenario: A numbered list after a page break

- **WHEN** an item of a numbered list ends with an attached page break, and
  after a blank line `.Steps` and `[start=4]` stand before the next item
- **THEN** the next item begins a list titled "Steps" and is numbered 4

#### Scenario: No blank line

- **WHEN** nothing but an attribute list, with no blank line before it, stands
  between an attached page break and the next item
- **THEN** the item belongs to the same list and takes the next number

### Requirement: An indented paragraph in a list item is read before items are

An indented paragraph in an item of a bulleted or numbered list SHALL go on to
the next blank line or `+` line. What stands after an attribute list in those
lines SHALL be set as blocks of that item, with the title and the attributes
they declare.

#### Scenario: Items after an attribute list

- **WHEN** an item has an indented paragraph attached, and `[square]` and two
  more items follow with no blank line
- **THEN** the two items are a list with square markers inside the first item

#### Scenario: A numbered list with a title

- **WHEN** an item of a numbered list has an indented paragraph attached, and
  `[start=4]`, `.Steps` and more items follow with no blank line
- **THEN** they are a list inside the item, titled "Steps" and numbered from 4

#### Scenario: Items with nothing before them

- **WHEN** items follow the indented paragraph with no attribute list and no
  blank line
- **THEN** their lines are part of the paragraph

### Requirement: A paragraph declared as code ends at the next item

A paragraph in a list item that is declared as source, listing or literal, and
is not indented, SHALL end at the next item of any list it is in, and that item
SHALL belong to its list. Attribute lists and titles before that item SHALL be
set as part of the code.

#### Scenario: Attributes before the next item

- **WHEN** an item has a `[source]` paragraph attached, and `[square]` and two
  more items follow with no blank line
- **THEN** `[square]` is the last line of the code, and the two items go on with
  the same list

### Requirement: A description list goes on after an indented paragraph

An indented paragraph in an item of a description list SHALL end at the next
term, and the term SHALL belong to the same list, also where an attribute list,
an anchor or a title stands before it.

#### Scenario: Attributes before the next term

- **WHEN** an item of a description list has an indented paragraph attached, and
  `[horizontal]` and another term follow
- **THEN** both terms are in one description list

#### Scenario: Attributes after code

- **WHEN** the attached paragraph is declared as source instead
- **THEN** the term after `[horizontal]` begins a list of its own

#### Scenario: A comment in code that looks like a term

- **WHEN** a paragraph declared as source in a description list holds the line
  `// std:: vector`
- **THEN** that line and those after it are part of the code

### Requirement: No text of a list is lost

Every word in the source of a list, and of what its items hold, SHALL be set
once or be in the skipped report. Comments, attribute entries, what declares a
block and what this renderer adds to the source SHALL NOT be set. A report SHALL
name the line of the source it is about, also after conditionals. Reading a
document SHALL always end.

#### Scenario: Blocks inside too many lists

- **WHEN** a block is inside more lists than it can be set in the right place in
- **THEN** its text is set
- **AND** the report names the block and its line

#### Scenario: Something declared about no block

- **WHEN** an item ends with an attribute list, a title or an attribute entry
  and no block follows it in the item
- **THEN** it has no effect
- **AND** the report names it and its line

#### Scenario: A verse inside a quotation

- **WHEN** a quotation holds a list item with an attached verse paragraph, and
  text after it
- **THEN** all of it is set, inside the quotation

#### Scenario: Lines of nothing but colons or semicolons

- **WHEN** a document has a line such as `:::`, `;;;` or `a::::: x`
- **THEN** the document is read to its end
- **AND** the line is text

#### Scenario: A report after conditionals

- **WHEN** something is reported that stands after an `ifdef` whose content is
  left out
- **THEN** the report names the line it has in the source

### Requirement: A comment ends where Asciidoctor ends it

A paragraph declared a comment SHALL end at a blank line, at an attribute list
and at the beginning of a delimited block, and what follows SHALL be set. A
comment line in a paragraph SHALL NOT be set, except in an indented paragraph
without a style that follows directly on the text of a description list's term
or on a block in its item, where it is text.

#### Scenario: A note directly under a comment

- **WHEN** a `[comment]` paragraph is followed on the next line by `[NOTE]` and
  its text
- **THEN** the note is set and the comment is not

#### Scenario: A comment line under the text of a term

- **WHEN** a term with text on its line is followed by an indented line and then
  by a line that begins with `// `
- **THEN** the comment line is set as text

#### Scenario: A comment line in any other paragraph

- **WHEN** a line that begins with `// ` stands in a paragraph of a bulleted
  item, or in one that is not indented
- **THEN** it is not set

### Requirement: What a document counts and defines holds in every list

Counters and footnote numbers SHALL go on, and attributes, those of the document
itself included, SHALL have their values, wherever in a list a block stands and
whatever block is attached before it.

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

### Requirement: A block style that nothing acts on is reported

A style on a paragraph or a block that this renderer does not act on SHALL be
named in the skipped report with its location, and the text of the block SHALL
be set. A section styled as an abstract SHALL NOT be reported for its style.

#### Scenario: An abstract paragraph

- **WHEN** a paragraph is declared an abstract
- **THEN** its text is set
- **AND** the report names `block style "abstract"` and its line

#### Scenario: A style that is not known

- **WHEN** a paragraph is declared with a style of the author's own
- **THEN** its text is set
- **AND** the report names the style
