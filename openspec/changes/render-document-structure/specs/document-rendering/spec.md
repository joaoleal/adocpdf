## ADDED Requirements

### Requirement: The document header is set beneath the title

The system SHALL set the document header's subtitle, authors and revision with
the title: the subtitle set apart from the main title, each author's name and
any email as text, and the revision's number, date and remark as given.

Header text SHALL be content only, under the same rule as all other source
text. A header with none of these SHALL render exactly as it does today.

#### Scenario: A subtitle is set apart from the main title

- **WHEN** a document title contains the subtitle separator, as in
  `= Main Title: The Subtitle`
- **THEN** the main title and the subtitle both appear on the page
- **AND** the subtitle is set distinctly from the main title
- **AND** the separator itself does not appear between them

#### Scenario: Formatting in the main title survives a subtitle

- **WHEN** a title reads `= A *Bold* Title: Subtitle`
- **THEN** the word "Bold" in the main title is set bold

#### Scenario: Authors and revision appear beneath the title

- **WHEN** the header has an author line naming two authors with emails, and a
  revision line with a number, a date and a remark
- **THEN** both names, both emails, the number, the date and the remark appear
  beneath the title
- **AND** none of them is named in the skipped report

#### Scenario: Header text cannot become an instruction

- **WHEN** an author name or a revision remark contains text resembling a
  rendering directive
- **THEN** it appears as literal text
- **AND** the layout is unchanged by its presence

#### Scenario: A header without these lines is unchanged

- **WHEN** a document has a title and no subtitle, author or revision
- **THEN** it renders exactly as it did before this behaviour existed

### Requirement: Sections are numbered when the document asks

When a document enables section numbering, the system SHALL number each section
heading up to the depth the document sets, as Asciidoctor PDF numbers it, set
as part of the heading wherever the heading appears. A number SHALL be printed
with a trailing period, as in "1.2.".

A document that does not enable numbering SHALL have no numbers. Turning
numbering off part-way SHALL leave the sections after that point unnumbered.

#### Scenario: Nested sections carry hierarchical numbers

- **WHEN** a document enables section numbering and has two sections, the first
  with a subsection
- **THEN** the headings read "1.", "1.1." and "2." before their text, in the
  form the language defines

#### Scenario: Numbering stops at the declared depth

- **WHEN** a document enables numbering with a depth of one and contains a
  subsection
- **THEN** the top-level section is numbered
- **AND** the subsection is not

#### Scenario: Unnumbered by default

- **WHEN** a document does not enable section numbering
- **THEN** no heading carries a number

#### Scenario: A discrete heading is never numbered

- **WHEN** a numbered document contains a discrete heading between two sections
- **THEN** the discrete heading carries no number
- **AND** the second section's number is the one it would have had without it

### Requirement: Special sections are unnumbered unless every section is numbered

A special section — one styled as a preface, abstract, glossary, colophon,
dedication, acknowledgments, bibliography, index or another special style, or
the Name section a manual page opens with, or its Synopsis — SHALL NOT be
numbered and SHALL NOT consume a
number unless the document sets section numbering to `all`. A section nested
in a special section SHALL be numbered only if that special section is.

#### Scenario: A special section takes no number

- **WHEN** a document enables section numbering and has a section, then a
  section styled as a glossary, then another section
- **THEN** the glossary heading carries no number
- **AND** the headings of the other two read "1." and "2."

#### Scenario: A section inside an unnumbered special section is unnumbered

- **WHEN** a numbered document has a section styled as a preface containing a
  subsection
- **THEN** neither the preface nor its subsection carries a number

#### Scenario: Numbering every section includes special sections

- **WHEN** a document sets section numbering to `all` and has a section styled
  as a glossary between two sections
- **THEN** the three headings read "1.", "2." and "3."

#### Scenario: A manual page's name and synopsis are unnumbered

- **WHEN** a numbered manual page has Name, Synopsis and Options sections
- **THEN** the first two carry no number
- **AND** the third reads "1."

### Requirement: Appendices are lettered

A section styled as an appendix SHALL be lettered in sequence and its heading
SHALL carry the appendix caption and letter, as in "Appendix A: Title", whether
or not section numbering is enabled. A numbered appendix's subsections SHALL be
numbered from its letter.

A caption the document overrides SHALL be used as the document gives it, as
content.

#### Scenario: Two appendices are lettered in order

- **WHEN** a document has two sections styled as appendices
- **THEN** their headings begin "Appendix A:" and "Appendix B:"

#### Scenario: An appendix is lettered, not numbered

- **WHEN** a numbered document has two sections and then an appendix
- **THEN** the appendix heading begins "Appendix A:" and carries no number
- **AND** the two sections read "1." and "2."

#### Scenario: An appendix's subsections follow its letter

- **WHEN** a numbered document has an appendix with a subsection
- **THEN** the subsection's number begins with the appendix's letter

#### Scenario: A document-defined caption is used

- **WHEN** a document sets the appendix caption to "Annex"
- **THEN** its first appendix heading begins "Annex A:"

#### Scenario: An unset caption leaves the letter

- **WHEN** a document unsets the appendix caption
- **THEN** its first appendix heading begins "A." with no caption word

#### Scenario: An appendix stands beside a book's parts

- **WHEN** a book has a part and then a level-0 section styled as an appendix
- **THEN** the appendix is set as a chapter is, not as a part
- **AND** its heading carries the next appendix letter

### Requirement: Special sections render as sections

A section styled as a preface, abstract, glossary, colophon, dedication or
acknowledgments SHALL render as a section with its heading and content, and its
style SHALL NOT be reported.

A section whose content is generated from elsewhere in the document — an index
or a bibliography — SHALL be reported by name, and whatever content the author
wrote inside it SHALL still render. A section style this renderer does not
know SHALL be reported in the same way.

#### Scenario: A glossary section renders without a report

- **WHEN** a document has a section styled as a glossary containing a glossary
  list
- **THEN** the heading and every term with its definition appear
- **AND** nothing is named in the skipped report

#### Scenario: An index section is reported

- **WHEN** a document has a section styled as an index
- **THEN** the render succeeds
- **AND** the index section is named in the skipped report, with its location

### Requirement: A book is set as a book

When a document declares the book doctype, the system SHALL set its header on a
title page of its own, SHALL treat a level-0 heading as a part set above and
apart from the chapters in it, and SHALL begin every part and chapter on a new
page.

A part SHALL be distinguishable from a chapter on the page and in the document
outline.

#### Scenario: A part is not a chapter

- **WHEN** a book has a part containing a chapter
- **THEN** the part heading is set distinctly from the chapter heading
- **AND** in the document outline the chapter is nested beneath the part

#### Scenario: Chapters begin on new pages

- **WHEN** a book has two chapters
- **THEN** each begins on a new page
- **AND** the title page holds the header and nothing from the first chapter

#### Scenario: A chapter that changes page geometry breaks once

- **WHEN** a chapter in a book declares a theme with different page geometry
- **THEN** the chapter begins on exactly one new page
- **AND** no blank page is introduced

#### Scenario: An article is unchanged

- **WHEN** a document declares no doctype, or the article doctype
- **THEN** sections do not begin on new pages
- **AND** the title is set at the top of the first page as before

### Requirement: Chapters and parts carry their signifier in a book

In a book, a numbered chapter's heading SHALL begin with the chapter signifier
and its number ("Chapter 1. Title"), and a numbered part's with the part
signifier and its roman numeral ("Part I: Title"). Parts SHALL be numbered only
when the document asks. The document outline SHALL show the heading's text;
the table of contents SHALL omit the signifier. Articles, appendices and
unnumbered chapters or parts SHALL have no signifier.

#### Scenario: A numbered chapter carries the default signifier

- **WHEN** a book enables section numbering and has a chapter titled "Intro"
- **THEN** its heading and its document outline entry read "Chapter 1. Intro"

#### Scenario: The table of contents omits the signifier

- **WHEN** a numbered book with a chapter titled "Intro" asks for a table of
  contents
- **THEN** the entry for the chapter reads "1. Intro"

#### Scenario: A numbered part carries its signifier

- **WHEN** a book asks for part numbering and has two parts
- **THEN** their headings begin "Part I:" and "Part II:"
- **AND** their table-of-contents entries begin "I:" and "II:"

#### Scenario: Parts are unnumbered unless asked

- **WHEN** a numbered book has a part and does not ask for part numbering
- **THEN** the part heading is its title alone

#### Scenario: Chapters count across parts

- **WHEN** a numbered book has two parts of two chapters each
- **THEN** the chapters are numbered 1 to 4 in order

#### Scenario: An article has no signifier

- **WHEN** a numbered article has a section
- **THEN** its heading begins "1." with no signifier

### Requirement: The document chooses the signifier

The signifier SHALL be "Chapter" or "Part" when the document does not specify
one, the document's own word when it sets one, and absent when it unsets it.
A signifier SHALL be content only, under the same rule as all other source
text.

#### Scenario: A document-defined signifier is used

- **WHEN** a numbered book sets the chapter signifier to "Kapitel"
- **THEN** its first chapter heading begins "Kapitel 1."

#### Scenario: An unset signifier leaves the number

- **WHEN** a numbered book unsets the chapter signifier
- **THEN** its first chapter heading begins "1." with no word before it

#### Scenario: A signifier cannot become an instruction

- **WHEN** a book sets its chapter signifier to text resembling a rendering
  directive
- **THEN** it appears as literal text before the chapter number
- **AND** the layout is unchanged by its presence

### Requirement: An unhonoured doctype is reported

A doctype other than article or book SHALL be named in the skipped report, and
the document SHALL be laid out as an article. For a manual page, each of the
manual-page header attributes it sets — its name, purpose and volume — SHALL
also be named in the skipped report, since the section Asciidoctor PDF
generates from them is not set.

A level-0 heading in a document that is not a book SHALL render as a heading no
less prominent than a level-1 section, and SHALL NOT be reported as a part.

#### Scenario: A manual page renders as an article

- **WHEN** a document declares the manpage doctype and sets its name and
  purpose
- **THEN** the render succeeds and every section appears, laid out as in an
  article
- **AND** the doctype, the name and the purpose are each named in the skipped
  report

#### Scenario: An inline document renders as an article

- **WHEN** a document declares the inline doctype
- **THEN** the render succeeds and its content is laid out as in an article
- **AND** the doctype is named in the skipped report

### Requirement: A table of contents lists the sections

When a document asks for a table of contents, the system SHALL set one listing
each section heading to the depth the document sets, with its number or caption
if it has one and the page it begins on, under the title the document gives.

A discrete heading SHALL NOT appear in it. Text in it SHALL be content only.

#### Scenario: Sections appear with their pages

- **WHEN** a document asks for a table of contents and has three sections on
  different pages
- **THEN** the table of contents lists all three in order
- **AND** each entry shows the page its section begins on

#### Scenario: The declared depth is respected

- **WHEN** a document sets a table-of-contents depth of one and has subsections
- **THEN** only top-level sections are listed

#### Scenario: The title is the document's

- **WHEN** a document sets its table-of-contents title to "Contents"
- **THEN** the table of contents is headed "Contents"

#### Scenario: No table of contents unless asked

- **WHEN** a document does not ask for a table of contents
- **THEN** none is set

### Requirement: A table of contents is placed where the document asks

The system SHALL place an automatic table of contents after the document header,
one placed at the preamble after the preamble, and one placed by macro where the
macro appears. A placement that names a side column SHALL be treated as
automatic. In a book the table of contents SHALL have pages of its own.

#### Scenario: In a book it has its own page

- **WHEN** a book asks for a table of contents
- **THEN** it is set after the title page, on a page holding nothing else

#### Scenario: Placed by macro

- **WHEN** a document asks for macro placement and has the macro after its
  first section
- **THEN** the table of contents appears after the first section's content

### Requirement: A table of contents that cannot be placed is reported

A table-of-contents macro in a document that has not asked for macro placement,
every such macro after the first, a request for preamble placement in a
document without a preamble, a request for macro placement in a document
without the macro, and a request in a document with no sections SHALL each be
named in the skipped report and SHALL NOT produce a table of contents.

#### Scenario: Nothing to list

- **WHEN** a document with no sections asks for a table of contents
- **THEN** none is set, its title included
- **AND** the table of contents is named in the skipped report once

#### Scenario: A second macro is reported

- **WHEN** a document with macro placement has two table-of-contents macros
- **THEN** the table of contents is set at the first
- **AND** the second is named in the skipped report, with its location

#### Scenario: Preamble placement without a preamble

- **WHEN** a document asks for preamble placement and its first section
  follows the header directly
- **THEN** no table of contents is set
- **AND** the table of contents is named in the skipped report

#### Scenario: A stray macro is reported

- **WHEN** a document has a table-of-contents macro without asking for macro
  placement
- **THEN** no table of contents is set
- **AND** the macro is named in the skipped report, with its location

### Requirement: Unhonoured IDs, roles and options are reported

An explicit ID on a block or section, a role on a block or section that the
renderer does not honour, and an option that nothing in the renderer acts on
SHALL each be named in the skipped report with its location, and the content
carrying it SHALL render unchanged. Each explicit ID SHALL be reported in an
entry of its own.

An ID the parser generated rather than the author wrote SHALL NOT be reported.

#### Scenario: An explicit section ID is reported

- **WHEN** a section heading carries an explicit ID
- **THEN** the section renders as it would without one
- **AND** the ID is named in the skipped report

#### Scenario: Every explicit ID is reported

- **WHEN** a document has two blocks, each with its own explicit ID
- **THEN** the skipped report names each ID in a separate entry

#### Scenario: A generated ID is not reported

- **WHEN** a document has sections with no explicit IDs
- **THEN** nothing about IDs appears in the skipped report

#### Scenario: A role on a container is reported

- **WHEN** an example block carries a role the renderer does not honour
- **THEN** the block and its content render
- **AND** the role is named in the skipped report

#### Scenario: An option nothing acts on is reported

- **WHEN** a block carries an option the renderer does not act on
- **THEN** the block renders
- **AND** the option is named in the skipped report
