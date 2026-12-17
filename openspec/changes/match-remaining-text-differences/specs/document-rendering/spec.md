## ADDED Requirements

### Requirement: A title set by an attribute is a title like any other

Where the header sets `doctitle`, the title SHALL be read as the same text on a
title line is: formatting, replacements, links, passthroughs and references, with
the attributes it names replaced first. It SHALL take the place of a title line.

#### Scenario: Formatting

- **WHEN** a header sets `:doctitle: Ann +*b*+ and *c* Bob`
- **THEN** the title is `Ann *b* and c Bob`, with `c` in bold

#### Scenario: A code

- **WHEN** it sets `:doctitle: Ann \&#167; Bob` or `:doctitle: Ann +&#167;+ Bob`
- **THEN** the title is `Ann &#167; Bob`

#### Scenario: A code that is not escaped

- **WHEN** it sets `:doctitle: Ann &#167; Bob`
- **THEN** the title is `Ann § Bob`

#### Scenario: An attribute in the title

- **WHEN** it sets `:v: *x*` and then `:doctitle: A {v} {deg}`
- **THEN** the title is `A x °`, with `x` in bold

#### Scenario: A title line as well

- **WHEN** the document begins with `= T`, an author line and `:doctitle: U`
- **THEN** the title is `U`, and the author is the one on the line

#### Scenario: An entry below the header

- **WHEN** `:doctitle: Late` stands below the header
- **THEN** the title is that of the header, and `{doctitle}` below the entry is
  `Late`

#### Scenario: Text that looks like an instruction

- **WHEN** the value holds quotation marks, brackets and `#`
- **THEN** they are text, and no rendering instruction results

### Requirement: The PDF's properties have the document's title

The PDF's title property SHALL be the document's title as plain text. What was a
character reference typed between plus signs or after a backslash on a title line
SHALL be its character there. A document without a title SHALL have `Untitled`, or
the value of `untitled-label`.

#### Scenario: A title with formatting

- **WHEN** a document begins with `= Ann +*b*+ and *c* Bob`
- **THEN** the property is `Ann *b* and c Bob`

#### Scenario: A code on a title line

- **WHEN** it begins with `= Ann +&#167;+ Bob`
- **THEN** the page shows `Ann &#167; Bob` and the property is `Ann § Bob`

#### Scenario: A code in an attribute

- **WHEN** it sets `:doctitle: Ann +&#167;+ Bob`
- **THEN** page and property are both `Ann &#167; Bob`

#### Scenario: A subtitle

- **WHEN** it begins with `= T: Sub *b*`
- **THEN** the property is `T: Sub b`

#### Scenario: No title

- **WHEN** it has none
- **THEN** the property is `Untitled`

### Requirement: A two-line heading is reported

Where Asciidoctor would read a line and the underline below it as a section
heading, the lines SHALL be shown as today and the heading SHALL be reported, with
its text and location, and the one-line heading to write instead: one `=` for an
underline of `=`, two for `-`, three for `~`, four for `^`, five for `+`.

#### Scenario: An underline of dashes

- **WHEN** line 3 is `Section One` and line 4 is 10, 11 or 12 `-`
- **THEN** the report reads `adocpdf: skipped two-line heading "Section One" at line 3, column 1, which is not supported; write it as "== Section One"`

#### Scenario: Other levels

- **WHEN** `Head` stands over `~~~~`, `^^^^` or `++++`
- **THEN** the report proposes `=== Head`, `==== Head` or `===== Head`

#### Scenario: Lengths that differ too much

- **WHEN** `Section One` stands over 9 `-`
- **THEN** nothing is reported

#### Scenario: A listing after a blank line

- **WHEN** a blank line stands between a paragraph and `----`
- **THEN** nothing is reported

#### Scenario: Lines that are no heading there

- **WHEN** the first line is `.Head`, `// Head`, `[source]`, `!!!!`, the second
  line of a paragraph or the line after `* item`, or the underline mixes
  characters
- **THEN** nothing is reported
