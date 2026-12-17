## ADDED Requirements

### Requirement: An attribution line divides at a comma and a space

The line under a quotation SHALL be divided into attribution and citation title at
its first comma that a space follows. A comma without a space SHALL be part of
the text, and SHALL be shown as typed.

#### Scenario: A comma inside a name

- **WHEN** the line is `-- Acme,Inc`
- **THEN** the page shows `— Acme,Inc`

#### Scenario: Both kinds of comma

- **WHEN** the line is `-- Acme,Inc, Annual Report`
- **THEN** the attribution is `Acme,Inc` and the citation title `Annual Report`

#### Scenario: A comma inside a cross-reference

- **WHEN** the line is `-- <<bio,Her life>>`
- **THEN** the page shows `Her life` and no angle bracket

### Requirement: An admonition's paragraph honours its substitutions

Where a paragraph beginning with an admonition's label declares `subs`, its text
SHALL have those substitutions and no others, as any other paragraph's has.

#### Scenario: No substitutions

- **WHEN** `[subs=none]` stands above `NOTE: Written in {cpp} *b*`
- **THEN** the note reads `Written in {cpp} *b*`

#### Scenario: Attributes only

- **WHEN** `[subs=attributes]` stands above it
- **THEN** the note reads `Written in C++ *b*`

#### Scenario: A name that is no substitution

- **WHEN** `[subs=nope]` stands above it
- **THEN** the render succeeds, and the note's text is on the page

### Requirement: An escaped directive after a description's attributes is shown whole

Where a description list's item is followed by one or more lines of block
attributes or ids, and those by an escaped `ifdef`, `ifndef`, `ifeval`, `endif`
or `include` directive, the page SHALL show that directive with its backslash.
Anywhere else the backslash SHALL NOT be shown.

#### Scenario: After an id

- **WHEN** the lines are `a:: b`, `[[id]]` and `\ifdef::x[]`
- **THEN** the list is followed by a paragraph reading `\ifdef::x[]`

#### Scenario: After a blank line and an id

- **WHEN** a blank line stands between the first two
- **THEN** the paragraph reads the same

#### Scenario: Elsewhere

- **WHEN** the directive follows `* b` and `[[id]]`, a paragraph, or `a:: b` and a
  blank line
- **THEN** it is shown as `ifdef::x[]`

### Requirement: An escaped conditional in a conditional left out is shown

Inside an `ifdef`, `ifndef` or `ifeval` that does not hold, a line holding an
escaped `ifdef`, `ifndef`, `ifeval` or `endif` directive SHALL be shown as text,
without its backslash, where it stands. Any other line there, an escaped `include`
included, SHALL NOT be shown.

#### Scenario: Escaped directives in a conditional left out

- **WHEN** the lines are `ifdef::nope[]`, `\ifdef::x[]`, `\endif::[]`, `endif::[]`
- **THEN** the page shows `ifdef::x[]` and `endif::[]`, as one paragraph

#### Scenario: Other lines are still left out

- **WHEN** the conditional holds `\include::a.adoc[]` and `text`
- **THEN** neither is shown

#### Scenario: A conditional that holds

- **WHEN** the attribute is set
- **THEN** the escaped lines are shown as they are today

### Requirement: Text after an attribution line belongs to the paragraph

A paragraph whose first line begins with a quotation mark SHALL be a quotation
with an attribution only where its last line is the `-- ` line. Where text follows
that line, the whole paragraph SHALL be shown as one paragraph, as typed, with no
line lost.

#### Scenario: Text after the attribution

- **WHEN** the lines are `"Be brief."`, `-- Ann` and `more text`
- **THEN** one paragraph shows `"Be brief." — Ann more text`

#### Scenario: In a list item or with a role

- **WHEN** the same lines stand in a list item, or below `[.r]` or `[normal]`
- **THEN** nothing is lost there either

#### Scenario: A paragraph that names its substitutions

- **WHEN** the same lines stand below `[subs=none]`
- **THEN** the text that is not shown is reported

#### Scenario: A quoted paragraph

- **WHEN** the lines are `"Be brief."` and `-- Ann`
- **THEN** the page shows a quotation by Ann, as today

### Requirement: A block after a term's text is attached to the item

In a description list, where the term's text stands on its line and the line
directly below begins an admonition paragraph or a Markdown quotation, possibly
under a block title, that block SHALL belong to the item, below its text. A plain
line SHALL join the text.

#### Scenario: A note after a term

- **WHEN** the lines are `x:: a` and `NOTE: b`
- **THEN** the item shows `a` and below it a note box with `b`

#### Scenario: A titled note, and a quotation

- **WHEN** the second line is `> q`, or `.T` and then `NOTE: b`
- **THEN** the item holds the quotation, or a note titled `T`

#### Scenario: A plain line

- **WHEN** the second line is `b`
- **THEN** the item's text is `a b`

#### Scenario: A term without text

- **WHEN** the lines are `x::` and `NOTE: b`
- **THEN** the item reads as it does today

### Requirement: A block title that is not shown is reported with the reason

A block title SHALL be shown only with a block that takes one. One that is not
shown SHALL be reported with its text and location, why it is not shown, and
what to do, and so SHALL block attributes and an attribute entry with no block
to apply to.

#### Scenario: A title above a section heading

- **WHEN** line 3 is `.Cap` and line 4 is `== Head`
- **THEN** the report reads `adocpdf: skipped block title "Cap" at line 3, column 1, because a section heading follows it; move it below the heading, directly above the block it names`

#### Scenario: A title above a break

- **WHEN** `.Cap` stands above `'''` or `<<<`
- **THEN** the report says that a thematic break, or a page break, follows it,
  which takes no title

#### Scenario: Two titles

- **WHEN** `.One` and `.Two` stand above a paragraph
- **THEN** `Two` is shown, and the report says of `One` that another block title
  follows it

#### Scenario: Nothing after the title

- **WHEN** `.Cap` or `[source]` is the last line of the document
- **THEN** the report says that no block follows it

#### Scenario: A title that is shown

- **WHEN** `.Cap` stands above a paragraph
- **THEN** nothing is reported
