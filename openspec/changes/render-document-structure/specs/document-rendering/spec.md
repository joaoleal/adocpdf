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
heading up to the depth the document sets, with the number the language
assigns, set as part of the heading wherever the heading appears.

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

#### Scenario: An appendix's subsections follow its letter

- **WHEN** a numbered document has an appendix with a subsection
- **THEN** the subsection's number begins with the appendix's letter

#### Scenario: A document-defined caption is used

- **WHEN** a document sets the appendix caption to "Annex"
- **THEN** its first appendix heading begins "Annex A:"

### Requirement: Special sections render as sections

A section styled as a preface, abstract, glossary, colophon, dedication or
acknowledgments SHALL render as a section with its heading and content, and its
style SHALL NOT be reported.

A section whose content is generated from elsewhere in the document — an index
or a bibliography — SHALL be reported by name, and whatever content the author
wrote inside it SHALL still render.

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

### Requirement: An unhonoured doctype is reported

A doctype other than article or book SHALL be named in the skipped report, and
the document SHALL render as an article.

A level-0 heading in a document that is not a book SHALL render as a heading no
less prominent than a level-1 section, and SHALL NOT be reported as a part.

#### Scenario: A manual page renders as an article

- **WHEN** a document declares the manpage doctype
- **THEN** the render succeeds and every section appears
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
automatic.

A table-of-contents macro in a document that has not asked for macro placement
SHALL be reported, and SHALL NOT produce a table of contents.

#### Scenario: Placed by macro

- **WHEN** a document asks for macro placement and has the macro after its
  first section
- **THEN** the table of contents appears after the first section's content

#### Scenario: A stray macro is reported

- **WHEN** a document has a table-of-contents macro without asking for macro
  placement
- **THEN** no table of contents is set
- **AND** the macro is named in the skipped report, with its location

### Requirement: Unhonoured IDs, roles and options are reported

An explicit ID on a block, section or inline span, a role on a block or section
that the renderer does not honour, and an option that nothing in the renderer
acts on SHALL each be named in the skipped report with its location, and the
content carrying it SHALL render unchanged.

An ID the parser generated rather than the author wrote SHALL NOT be reported.

#### Scenario: An explicit section ID is reported

- **WHEN** a section heading carries an explicit ID
- **THEN** the section renders as it would without one
- **AND** the ID is named in the skipped report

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
