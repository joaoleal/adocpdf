# document-rendering Specification

## Purpose

Turning an AsciiDoc source document into a PDF file: what is read, what is
produced, which document constructs are honoured, how failures are reported,
and the guarantee that the same input always yields the same bytes.

## Requirements

### Requirement: Render an AsciiDoc file to a PDF file

The system SHALL accept a path to an AsciiDoc source file and a path for a PDF
output file, and SHALL produce a readable PDF document at the output path whose
content derives from the source.

The output SHALL be a well-formed PDF that a conforming reader can open. The
system SHALL NOT create or modify the output file when rendering fails; a failed
render leaves any pre-existing file at that path untouched.

#### Scenario: A minimal document renders

- **WHEN** the source contains a document title and one paragraph
- **THEN** a PDF file is created at the output path
- **AND** it contains at least one page
- **AND** the title and the paragraph text are both present in the rendered text

#### Scenario: The source file does not exist

- **WHEN** the input path names a file that is not present
- **THEN** rendering fails with an error identifying the missing input path
- **AND** no file is created at the output path

#### Scenario: Malformed source still produces a document

- **WHEN** the source contains malformed AsciiDoc — an unterminated block, a
  stray delimiter, or text matching no construct at all
- **THEN** rendering does not fail on that account
- **AND** a PDF is created containing whatever the source could be understood to
  mean
- **AND** anything that could not be represented is reported as skipped

#### Scenario: The output path cannot be written

- **WHEN** the output path is not writable
- **THEN** rendering fails with an error identifying the output path
- **AND** the failure is distinguishable from a failure to read the input and
  from a failure to lay the document out
### Requirement: Supported document constructs

The system SHALL publish an inventory of the AsciiDoc language's constructs
recording, for each, whether this renderer honours it. The inventory SHALL
distinguish constructs that are honoured, constructs scheduled for later work,
and constructs that will never be honoured because they have no meaning on a
typeset page.

The system SHALL honour at least the constructs the inventory records as
honoured, and the inventory SHALL NOT record as honoured any construct the
system does not render.

Encountering a construct outside the honoured set SHALL NOT abort the render.
The system SHALL render the document without the unsupported construct and
SHALL report that the construct was skipped, naming it and its source location,
so the omission is never silent.

Where an unsupported *inline* construct carried text, that text SHALL still be
rendered: it is prose the author wrote inside a sentence, and dropping it would
leave a hole in a line. An unsupported *block* construct SHALL be reported by
name and location; whether its text is kept is decided per construct when that
construct is honoured, because the answer differs by construct — a footnote's
body is prose, while a table's cells re-flowed into the paragraph stream would
read as text the author never wrote, in an order they never chose.

Section headings SHALL be visually distinguishable from one another at every
level the renderer honours, not only at the first two. A reader who cannot tell
one level from another cannot recover the document's structure from the page,
which is the whole purpose of setting headings differently from body text.

A heading the author marks as discrete SHALL be set as a heading but SHALL take
no part in the section hierarchy: it SHALL NOT change the level of any heading
after it, and it SHALL NOT introduce a section that could contain the blocks
that follow.

#### Scenario: Nested sections keep their level

- **WHEN** the source contains a section and a subsection beneath it
- **THEN** both headings appear in the output
- **AND** they are visually distinguished from each other and from body text

#### Scenario: Deeper heading levels are told apart

- **WHEN** a document contains headings at every level the renderer honours
- **THEN** no two levels are set identically
- **AND** each level is distinguishable from body text

#### Scenario: A discrete heading is set but does not nest

- **WHEN** a section contains a discrete heading followed by a paragraph
- **THEN** the discrete heading is set as a heading
- **AND** the paragraph after it still belongs to the enclosing section
- **AND** a section heading following it keeps the level it would have had

#### Scenario: An unsupported construct is skipped, not fatal

- **WHEN** the source contains a construct the system does not yet support
- **THEN** the render succeeds and produces a PDF
- **AND** the report names the skipped construct and its location in the source

#### Scenario: An unsupported inline construct keeps its text

- **WHEN** a sentence contains an inline construct the system does not yet
  support
- **THEN** the text that construct carried still appears in that sentence
- **AND** the construct is named in the skipped report

#### Scenario: An unsupported block construct is reported rather than re-flowed

- **WHEN** a document contains a block construct the system does not yet
  support
- **THEN** the rest of the document renders unchanged
- **AND** the construct is named in the skipped report, with its location
- **AND** its content is not re-flowed into the surrounding paragraphs

#### Scenario: The inventory matches what the renderer does

- **WHEN** the inventory records a construct as honoured
- **THEN** a document using that construct renders it
- **AND** the construct is not named in the skipped report

#### Scenario: A permanently unsupported construct is not reported as pending

- **WHEN** the source contains a construct that has no meaning on a typeset
  page
- **THEN** the render succeeds and the construct is reported as skipped
- **AND** the inventory records it as never to be supported, rather than as
  scheduled work

### Requirement: Rendering is deterministic

Rendering the same source with the same configuration SHALL produce
byte-identical PDF output, regardless of when it runs, on which machine, under
which locale, or in which order internal collections happen to be traversed.

Any date embedded in the output SHALL come from a caller-supplied value rather
than from the host clock.

#### Scenario: Repeated renders match byte for byte

- **WHEN** the same source is rendered twice with the same configuration
- **THEN** the two output files are byte-identical

#### Scenario: The embedded date is supplied, not observed

- **WHEN** a document that displays the current date is rendered twice with the
  same supplied date but at different wall-clock times
- **THEN** both outputs show the supplied date
- **AND** the two output files are byte-identical

### Requirement: Source text is content only

Text drawn from the source document SHALL be treated as content only, through
every channel by which it reaches the renderer — including content that arrives
without substitution, and content resembling any internal encoding of
structure. No sequence of source characters SHALL introduce, terminate or alter
a rendering instruction, change page geometry or typography, or cause anything
outside the source to be read.

#### Scenario: Layout-control syntax in body text stays literal

- **WHEN** a paragraph contains characters that are meaningful to the rendering
  layer's own markup syntax
- **THEN** those characters appear verbatim in the rendered text
- **AND** the document's layout is identical to the same document with those
  characters replaced by ordinary letters

#### Scenario: A crafted heading cannot escape into instructions

- **WHEN** a section heading contains text resembling a rendering directive
- **THEN** the heading renders as literal text
- **AND** no page geometry or typography change occurs as a result

#### Scenario: Unsubstituted content cannot escape into instructions

- **WHEN** source text reaches the renderer with no substitution applied to it,
  and that text resembles a rendering directive or the renderer's internal
  encoding of structure
- **THEN** it renders as literal text
- **AND** the document's layout is unchanged by its presence

#### Scenario: A character a component once reserved renders as text

- **WHEN** a document contains a Unicode noncharacter (U+FDD0–U+FDEF) or a
  private-use character the parsing component formerly used as an internal
  marker (U+E000–U+E003), alone or in sequences shaped like that component's
  former placeholders
- **THEN** the document renders without error
- **AND** each such character standing in text is carried into the document's
  text unchanged, as content; how it is drawn depends on whether the font in
  use has a glyph for it, as for any other character
- **AND** the text around it reaches the page
- **AND** no formatting, cross-reference, footnote, passthrough or other
  structure results from it

#### Scenario: A once-reserved character in an attribute is treated as any other

- **WHEN** such a character stands where the language reads an attribute
  rather than text, as in a role name like `[x\u{fdd0}]#text#`
- **THEN** it is handled exactly as an ordinary symbol in the same place would
  be: it does not reach the document's text, and the attribute it belongs to
  is honoured or named in the skipped report
- **AND** it is never dropped without the construct holding it being reported

### Requirement: Rendering returns on every input

The system SHALL return a result for every input it is given: a rendered
document or an error. No input SHALL cause rendering to continue indefinitely,
and no input SHALL cause the process to abort.

#### Scenario: Control characters the parser once could not finish now render

- **WHEN** a document contains a vertical tab or a form feed, anywhere in it,
  or a carriage return immediately followed by whitespace that is not a line
  feed
- **THEN** rendering returns a result promptly
- **AND** the document is not refused for containing those characters

#### Scenario: Every short document over the troublesome characters returns

- **WHEN** a document is any string of up to four characters drawn from
  carriage return, line feed, tab, space, vertical tab, form feed and a letter
- **THEN** rendering returns a result promptly, whether a rendered document or
  an error

#### Scenario: An inline image or icon macro with no target renders

- **WHEN** a document contains an inline image or icon macro written without a
  target, as in `image:[alt]`, whether written directly or assembled by
  attribute substitution
- **THEN** the render succeeds
- **AND** the text renders exactly as written, since a macro needs a target
  and nothing was recognised to report

#### Scenario: An ordinary empty document is unaffected

- **WHEN** a document is empty, or contains only spaces and newlines
- **THEN** it is accepted and renders as it did before

### Requirement: A refusal that works around a component defect is bounded

Where a component cannot be relied on to process an input, the system SHALL
refuse that input with an error naming what was found and where, saying that a
component cannot handle it rather than that the document is invalid. A refusal
MAY be wider than the defect, but SHALL be bounded and recorded, SHALL NOT
extend to input ordinary authoring tools produce, and SHALL be withdrawn once
the component handles the input.

#### Scenario: Ordinary Windows line endings are unaffected

- **WHEN** a document uses carriage-return-and-line-feed line endings
  throughout
- **THEN** it renders exactly as the same document with line-feed endings does
- **AND** no error is reported

#### Scenario: A refusal is withdrawn with the defect

- **WHEN** a document was refused only because of a component defect, and the
  component in use no longer has that defect
- **THEN** the document renders
- **AND** no error or warning refers to the withdrawn refusal

### Requirement: An abrupt failure in a component is contained

Where a component fails abruptly on an input, rather than returning, the system
SHALL contain that failure and report it as a refusal naming the document,
distinguishable from a syntax error, rather than letting it end the process.
A rule that reads the source is preferred where one can be written; where the
source cannot decide the question, a rule known to be incomplete SHALL NOT be
shipped in its place.

#### Scenario: An abrupt failure in the parsing component is contained

- **WHEN** the parsing component fails abruptly while reading a document
- **THEN** rendering fails with an error naming the document
- **AND** the process ends through that error rather than aborting
- **AND** the message distinguishes this from a syntax error in the document

### Requirement: The document header is set as Asciidoctor PDF sets it

In an article the system SHALL set the document's title alone at the top of the
first page, as the source wrote it, with any subtitle and separator in it. Its
authors and revision SHALL NOT be set.

A document that says its title is not to be shown SHALL have no header. Header
text SHALL be content only, under the same rule as all other source text.

#### Scenario: An article prints its title alone

- **WHEN** an article's header has a title, two authors with emails and a
  revision
- **THEN** the title is set at the top of the first page
- **AND** no author, email or revision appears on the page
- **AND** none of them is named in the skipped report

#### Scenario: An article's title keeps its subtitle

- **WHEN** an article's title reads `= Main Title: The Subtitle`
- **THEN** "Main Title: The Subtitle" is set as one title

#### Scenario: A title that is not to be shown

- **WHEN** a document sets `notitle`
- **THEN** neither a title nor a title page is set
- **AND** the body is unchanged

#### Scenario: Header text cannot become an instruction

- **WHEN** an author name, a revision remark or an author template contains
  text resembling a rendering directive
- **THEN** it appears as literal text
- **AND** the layout is unchanged by its presence

### Requirement: A title page carries the whole header

On a title page the system SHALL set the main title, the subtitle apart from
it without the separator, the authors and the revision. A book SHALL have a
title page, and an article SHALL have one when the document or its theme asks.
No text of the title SHALL be lost: where there is nothing before the
separator, what follows it SHALL be set.

#### Scenario: A book's title page

- **WHEN** a book's header has a title with a subtitle, two authors with
  emails, and a revision with a number, a date and a remark
- **THEN** its first page shows the main title, the subtitle set apart from it
  without the separator, "Ann Author, Bob Builder", and
  "Version 1.2, 2026-01-02: First draft"
- **AND** no email appears

#### Scenario: An article asks for a title page

- **WHEN** an article sets the `title-page` attribute
- **THEN** its header is set on a page of its own, as a book's is
- **AND** its sections do not begin on new pages

#### Scenario: Formatting in the title survives

- **WHEN** a title reads `= A *Bold* Title: Subtitle`
- **THEN** the word "Bold" is set bold, in an article and on a title page

#### Scenario: A separator inside formatted text

- **WHEN** a book's title reads `= A *b: c* d`
- **THEN** its title page has "A b" with "c d" beneath it
- **AND** "b" and "c" are both set bold

### Requirement: A theme and a document configure the title page

The theme SHALL say whether a document has a title page, whether it shows the
authors and the revision, what is set for each author, and what stands between
two authors and between the parts of the revision. What is set for an author
SHALL be a template naming the author's name, email and URL, one template each
for an author with a name only, with an email and with a URL. Every template
SHALL default to the name.

#### Scenario: Names alone by default

- **WHEN** neither the theme nor the document says what is set for an author
- **THEN** a title page shows each author's name and no email or URL

#### Scenario: A document asks for emails

- **WHEN** a book sets the template for an author with an email to the name
  and the email, and has one author with an email and one without
- **THEN** the first is set with the email and the second by name alone

#### Scenario: A document hides the authors

- **WHEN** a book sets the display of its title page's authors to `none`
- **THEN** its title page has the title and the revision and no author

### Requirement: A document overrides its theme

A document attribute SHALL override the setting of the document's theme that it
names. A value that is not valid SHALL be named in the skipped report, and the
theme's used.

#### Scenario: An invalid template is reported

- **WHEN** a document's author template names something an author does not have
- **THEN** the attribute is named in the skipped report, with its location
- **AND** the authors are set as the theme sets them

#### Scenario: A document asks for what its theme leaves out

- **WHEN** the document's theme turns the title page off and an article asks
  for one
- **THEN** it has one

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

#### Scenario: The depth changes part-way

- **WHEN** a document numbered to a depth of one raises it to two after the
  first of two subsections
- **THEN** the first subsection shows no number
- **AND** the second reads "1.2."

#### Scenario: Unnumbered by default

- **WHEN** a document does not enable section numbering
- **THEN** no heading carries a number

#### Scenario: A discrete heading is never numbered

- **WHEN** a numbered document contains a discrete heading between two sections
- **THEN** the discrete heading carries no number
- **AND** the second section's number is the one it would have had without it

### Requirement: A section directly under a numbered part takes its numeral

In a book, the number of a section below the chapter level whose parent is a
numbered part SHALL begin with the part's numeral, in the heading, the table of
contents and the document outline. Where the part is not numbered, the number
SHALL begin with the section's own.

#### Scenario: A section with no chapter above it

- **WHEN** a numbered book with part numbering has a level-2 section directly
  under each of its two parts, the first with a subsection
- **THEN** their headings read "I.1.", "I.1.1." and "II.1."

#### Scenario: The part is not numbered

- **WHEN** the same book does not ask for part numbering
- **THEN** the first section's heading reads "1."

### Requirement: A skipped section level is reported

A section more than one level deeper than what holds it SHALL be named in the
skipped report as out of sequence, with the level expected, the level found and
the heading's location. The section SHALL render. Asciidoctor decides which
sections those are. A discrete heading SHALL NOT be reported.

#### Scenario: An article skips to level 2

- **WHEN** an article's title is followed by a level-2 section
- **THEN** the section renders
- **AND** the skipped report names "section title out of sequence: expected
  level 1, got level 2" at the heading's line

#### Scenario: Each section out of sequence is reported

- **WHEN** a part of a book holds two level-2 sections and no chapter
- **THEN** both are reported

#### Scenario: An appendix beside the parts

- **WHEN** a level-0 appendix holds a level-2 section
- **THEN** nothing is reported, since the appendix is at level 1

### Requirement: A heading is numbered by what holds where it stands

Whether parts are numbered, and the words set before a chapter's, a part's and
an appendix's number, SHALL be what the document says at that heading, with
two exceptions. For a heading the table of contents lists, the words before a
chapter's and a part's number, and the depth numbers are shown to, SHALL be
what the document says where the table of contents is placed. The word before
an appendix's letter SHALL be what it says where the appendix ends.

#### Scenario: Part numbering stops part-way

- **WHEN** a numbered book turns part numbering off between its two parts
- **THEN** the first part is numbered and the second is not

#### Scenario: The table of contents settles the signifier

- **WHEN** a numbered book with a table of contents after its header changes
  the chapter signifier between its two chapters
- **THEN** both headings begin "Chapter"
- **AND** without the table of contents the second begins with the new word

#### Scenario: An appendix caption changed inside the appendix

- **WHEN** a document sets the appendix caption to "Annex" at the end of its
  first appendix
- **THEN** that appendix's heading begins "Annex A:"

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

#### Scenario: An article's abstract section is not listed

- **WHEN** a numbered article with a table of contents has a section styled as
  an abstract and then another section
- **THEN** the abstract's heading carries no number and the table of contents
  does not list it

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

#### Scenario: Letters never repeat

- **WHEN** a document says its appendices start after C, and has three of them,
  one written beside a book's parts
- **THEN** they are lettered D, E and F in order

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

### Requirement: A level-0 heading in an article heads the sections under it

A level-0 heading in a document that is not a book SHALL render as a heading no
less prominent than a level-1 section, and SHALL NOT be reported as a part. The
sections under it SHALL be nested under it in the document outline and the
table of contents.

#### Scenario: Sections nest under a level-0 heading

- **WHEN** an article has a level-0 heading with a level-1 section under it
- **THEN** the document outline and the table of contents show the section
  beneath the heading

### Requirement: A table of contents lists the sections

When a document asks for a table of contents, the system SHALL set one listing
each section heading to the depth the document sets, with its number or caption
if it has one and the page it begins on, under the title the document gives.

A discrete heading SHALL NOT appear in it. Text in it SHALL be content only.

#### Scenario: A heading that skips a level is not swallowed

- **WHEN** a document with a table of contents opens with a level-2 section
- **THEN** that section is beside the table's title in the document outline,
  not inside it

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

### Requirement: What the header settles holds for the whole document

What the header says about the doctype, the table of contents, the title and
the page settings SHALL hold for the whole document. An attribute entry in the
body SHALL NOT change it, and SHALL be named in the skipped report. The title
of the table of contents, and whether there is a running footer, alone SHALL be
what the document says last.

#### Scenario: The body cannot take the contents away

- **WHEN** a document asks for a table of contents and turns `toc` off after
  its first section
- **THEN** the table of contents is set and lists every section
- **AND** the entry in the body is named in the skipped report

#### Scenario: The body has the last word on the footer

- **WHEN** a document's header leaves the footer out and an entry between two
  of its paragraphs asks for it
- **THEN** every page of the body has a footer
- **AND** nothing is named in the skipped report

### Requirement: A table of contents is placed where the document asks

The system SHALL place an automatic table of contents after the document header,
one placed at the preamble after the preamble, and one placed by macro where the
macro appears. A placement that names a side column SHALL be treated as
automatic. In a book, and after a title page, the table of contents SHALL have
pages of its own.

#### Scenario: In a book it has its own page

- **WHEN** a book asks for a table of contents
- **THEN** it is set after the title page, on a page holding nothing else

#### Scenario: Placed by macro

- **WHEN** a document asks for macro placement and has the macro after its
  first section
- **THEN** the table of contents appears after the first section's content

### Requirement: The preamble is what comes before the first section

The preamble SHALL be everything before the first section, discrete headings
included, in a document with a title, and in a book without one unless it opens
with an abstract.

#### Scenario: A discrete heading in the preamble

- **WHEN** a document asks for preamble placement and has a paragraph, a
  discrete heading, another paragraph and a section
- **THEN** the table of contents is between the second paragraph and the section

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
carrying it SHALL render unchanged. Each explicit ID SHALL have its own entry.

An ID the parser generated rather than the author wrote SHALL NOT be reported.

#### Scenario: A list item's attributes are reported

- **WHEN** an item of a list carries an ID, a role and an option
- **THEN** each is named in the skipped report and the item renders

#### Scenario: An ID at the end of a title is reported

- **WHEN** a section's title ends in an anchor, as in `== Title [[here]]`
- **THEN** the title is set without it
- **AND** the ID is named in the skipped report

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

### Requirement: Pages are numbered as the document asks

The system SHALL number pages from 1 at the first page of the body, after a
title page and a table of contents with pages of their own, and SHALL number
the pages before it in lowercase roman numerals. The table of contents, the
running footer and the page labels a PDF viewer shows SHALL give the same
number for the same page.

#### Scenario: A book counts from its body

- **WHEN** a book has a title page, one page of contents and a chapter
- **THEN** its pages are labelled i, ii and 1
- **AND** the contents lists the chapter on page 1

### Requirement: A document chooses where its page count starts

The theme, or the document over it, SHALL be able to start the page count at
the cover, the title page, the table of contents, the page after it, the body,
or a given page of the body. The cover, and the title page of a document
without one, SHALL be its first page. Where a document has no table of
contents, or no page after it before the body, the count SHALL start at the
body. A table of contents placed by macro is in the body.

#### Scenario: A document counts from its title page

- **WHEN** a book with a title page, one page of contents and a chapter sets
  `page-numbering-start-at` to `title`
- **THEN** its pages are labelled 1, 2 and 3
- **AND** the contents lists the chapter on page 3

#### Scenario: A title page that is not there

- **WHEN** a book without a title, with a table of contents placed by macro
  after its first page, sets `page-numbering-start-at` to `title`
- **THEN** its first page is page 1

#### Scenario: Contents that open the body

- **WHEN** a book with a title page places its table of contents by macro as
  the first thing in its body
- **THEN** the title page is labelled i and the table of contents 1

#### Scenario: A document counts from a later page of its body

- **WHEN** an article of three pages sets `page-numbering-start-at` to 2
- **THEN** its pages are labelled i, 1 and 2

#### Scenario: An unknown place is reported

- **WHEN** a document sets `page-numbering-start-at` to a word that names no
  place
- **THEN** the attribute is named in the skipped report, with its location
- **AND** the pages are numbered as the theme numbers them

### Requirement: A running footer shows the page number

The system SHALL set each page's number at the foot of the page, on the right
of an odd page and on the left of an even one, from the first page of the body.
The theme, or the document over it, SHALL be able to start it at any place the
count can start at, and to leave it out. `nofooter`, and unsetting `pagenums`,
SHALL leave it out. One asked for from the cover SHALL start at the body.

#### Scenario: The number alternates sides

- **WHEN** an article has two pages
- **THEN** the first has "1" at the foot of the page on the right
- **AND** the second has "2" at the foot of the page on the left

#### Scenario: Front matter carries no footer

- **WHEN** a book has a title page and a table of contents
- **THEN** neither has a footer, and the first page of its body has "1"

#### Scenario: A document leaves the footer out

- **WHEN** a document sets `nofooter`
- **THEN** no page has a footer
- **AND** the table of contents still shows page numbers

### Requirement: A book's preamble may have a heading

In a book, where the document names a preface title, the preamble SHALL be set
as a chapter under that title, unnumbered and listed in the table of contents.
A preface title nothing is headed by SHALL be named in the skipped report.

#### Scenario: A preamble becomes a preface

- **WHEN** a book sets `preface-title` to "Foreword" and has a preamble
- **THEN** the preamble begins a page under the heading "Foreword"
- **AND** the table of contents lists it

#### Scenario: A preface before a part

- **WHEN** what follows such a preamble is a part
- **THEN** the preface is beside the parts in the document outline, not a
  chapter of one

#### Scenario: An article's preface title is reported

- **WHEN** an article sets `preface-title`
- **THEN** its preamble is unchanged
- **AND** the attribute is named in the skipped report

### Requirement: A section title may hold a subtitle

Where the document or a section names a title separator, the part of a section's
title after the last one SHALL be set apart beneath the rest, without the
separator. The table of contents and the document outline SHALL show the whole
title. Without one named, or with an empty one, a section title SHALL be set
whole. What is set before a title, such as an appendix's caption, SHALL be
divided with it.

#### Scenario: A named separator divides a section title

- **WHEN** a document sets `title-separator` to `:` and has a section titled
  "Storms: A history"
- **THEN** "A history" is set beneath "Storms", smaller than it
- **AND** the document outline shows "Storms: A history"

#### Scenario: An appendix caption is divided from its title

- **WHEN** a document sets `title-separator` to `:` and has an appendix titled
  "Extra"
- **THEN** "Extra" is set beneath "Appendix A"

### Requirement: Presentation attributes nothing acts on are reported

A document attribute that asks Asciidoctor PDF for something about the title
page, the outline, the page or the theme that this system does not do SHALL be
named in the skipped report, with its location.

#### Scenario: A page size is reported

- **WHEN** a document sets `pdf-page-size`
- **THEN** it renders under its theme's page size
- **AND** the attribute is named in the skipped report

### Requirement: Long inline content always renders

The number of authors a document has, and the number of formatted spans in a
paragraph, SHALL NOT limit what the system can render.

#### Scenario: Thousands of spans in one paragraph

- **WHEN** a paragraph holds 20,000 formatted words
- **THEN** it renders

### Requirement: A document is converted for PDF

The system SHALL define the attributes Asciidoctor PDF defines for its
backend, with the values it gives them, and SHALL let a document change those
it lets a document change, and no others.

#### Scenario: Text kept for print is printed

- **WHEN** a document has `ifdef::backend-pdf[]`, a line, and `endif::[]`
- **THEN** the line is printed

#### Scenario: Text kept for HTML is not

- **WHEN** a document has `ifdef::backend-html5[]`, a line, and `endif::[]`
- **THEN** the line is not printed

#### Scenario: The values read back as there

- **WHEN** a document prints `{backend}`, `{outfilesuffix}` and `{filetype}`
- **THEN** it prints `pdf`, `.pdf` and `pdf`

#### Scenario: A document cannot change the backend

- **WHEN** a document's header says `:backend: html5`
- **THEN** `ifdef::backend-pdf[]` content is printed and `ifdef::backend-html5[]`
  content is not

#### Scenario: A document can unset a flag

- **WHEN** a document says `:backend-pdf!:`
- **THEN** `ifdef::backend-pdf[]` content after it is not printed

#### Scenario: The doctype joins the flags

- **WHEN** a book has `ifdef::backend-pdf-doctype-book[]` and
  `ifdef::basebackend-html-doctype-book[]` content
- **THEN** both are printed
- **AND** `ifdef::backend-pdf-doctype-article[]` content is not

### Requirement: A footer stands where Asciidoctor PDF puts it

The system SHALL place a footer's text, at the top, the middle or the bottom
of the footer, where Asciidoctor PDF places it under the same theme.

#### Scenario: The base theme's footer

- **WHEN** a document is rendered with `pdf-theme: base`
- **THEN** its page number is where Asciidoctor PDF puts it, to half a point

#### Scenario: A centred footer of the default theme

- **WHEN** a theme extends `default` and sets `footer: vertical-align: middle`
- **THEN** the page number is where Asciidoctor PDF puts it, to half a point

### Requirement: Media is reported only for what is not done

The system SHALL NOT report `:media: print` or `:media: screen`. It SHALL
report `:media: prepress`, saying that the blank pages that start a chapter
on a right-hand page and the alternating inner and outer margins are not
done.

#### Scenario: Print

- **WHEN** a document sets `:media: print` and names no theme
- **THEN** it is set in `default-for-print`, and `media` is not reported

#### Scenario: Prepress

- **WHEN** a document sets `:media: prepress`
- **THEN** `media` is reported, with what of prepress is not done

### Requirement: A box divided by a page is marked without slowing layout

The system SHALL mark the edges where a page divides a box as before, and the
cost of laying out a box SHALL NOT grow with the number of boxes in the
document.

#### Scenario: A box over two pages

- **WHEN** an example block runs from one page onto the next
- **THEN** dashes are drawn along its edges at the foot of the first page and
  the head of the second, as before

#### Scenario: Many boxes

- **WHEN** a document has 3,000 example blocks
- **THEN** it renders in about half the time it took with a script in every
  box, or less

### Requirement: What a document stands for is bounded

The system SHALL refuse a document whose text, once its attribute references
are replaced, is longer than its source by more than the render's
`reference-growth` limit, and one whose references could stand for more than
its `reference-estimate` limit. These limits default to 1 MiB and 16 MiB. It
SHALL refuse a document with more than 2,000 attribute entries, a fixed limit
that cannot be set. Each refusal SHALL name the limit passed, its value and,
if the limit can be set, how to raise it.

#### Scenario: A long attribute referred to many times

- **WHEN** a 66 KB document refers 20,000 times to a 4 KB attribute, with no
  limit given
- **THEN** it is refused in under 2 seconds, before it is parsed, naming
  the limit of 16 MiB

#### Scenario: Fewer references to a long attribute

- **WHEN** a document refers 300 times to a 4 KB attribute, with no limit
  given
- **THEN** it is refused, naming the limit of 1 MiB

#### Scenario: A few references

- **WHEN** a document refers ten times to a 4 KB attribute
- **THEN** it renders

#### Scenario: Many attribute entries

- **WHEN** a document has 2,001 attribute entries, with no limit given
- **THEN** it is refused before it is parsed, naming the limit of 2,000

#### Scenario: A limit raised from the command line

- **WHEN** a document whose references could stand for 20 MiB is rendered
  with `--limit reference-estimate=32MiB --limit reference-growth=32MiB`
- **THEN** it is not refused for either limit

#### Scenario: The entry limit cannot be set

- **WHEN** the command line has `--limit attribute-entries=3000`
- **THEN** the program exits with the usage code, naming the unknown limit

#### Scenario: A limit lowered from the command line

- **WHEN** a document of ten references to a 4 KB attribute is rendered with
  `--limit reference-growth=1024`
- **THEN** it is refused, naming the limit of 1024 bytes

### Requirement: What is counted before parsing is what the parser takes

Before parsing, the system SHALL count a reference only by what its name
could be set to and only where the parser could replace it, and an entry
only where the parser could read one, and SHALL never count less than the
parser takes. A document that quotes code holding braces or entry lines
SHALL NOT be refused for them.

#### Scenario: Braces in code

- **WHEN** a document holds a listing of 4,200 lines of f-strings and URL
  templates, or a long `:description:` and 900 lines of `url /users/{id}`
- **THEN** it renders

#### Scenario: Entry lines that are not entries

- **WHEN** a document has 1,100 listings each holding an entry line, 500
  entry lines in a comment block and 500 under a conditional left out
- **THEN** it renders

### Requirement: Settling conditionals is bounded by a limit that can be set

The system SHALL settle a document's conditionals at most as many times as
the render's `conditional-rounds` limit, 16 by default, as it does today
with a fixed 16. The limit SHALL be set as any other.

#### Scenario: More rounds allowed

- **WHEN** a document is rendered with `--limit conditional-rounds=32`
- **THEN** its conditionals are settled up to 32 times

#### Scenario: No rounds given

- **WHEN** a document is rendered without that limit
- **THEN** its PDF is byte-identical to the one rendered before this change

### Requirement: A render's limits are set from outside it

The system SHALL take each configurable limit of a render from the request,
with today's value as its default. It SHALL NOT let a document or a theme
change one. It SHALL refuse a request that names an unknown limit, gives a
value that is not a whole number of the limit's unit, or names a limit twice,
before reading any file. Identical inputs with identical limits SHALL produce
identical output.

#### Scenario: No limit given

- **WHEN** a document is rendered without any `--limit`
- **THEN** every limit has the value it had before this change, and the PDF is
  byte-identical to the one rendered before this change

#### Scenario: An unknown limit

- **WHEN** the command line has `--limit reference-grwoth=10`
- **THEN** the program exits with the usage code, naming the unknown limit and
  listing the known ones, and reads no file

#### Scenario: A value that is not a number

- **WHEN** the command line has `--limit font-files=many` or
  `--limit font-files=-1`
- **THEN** the program exits with the usage code, naming the limit and the
  value

#### Scenario: A limit given twice

- **WHEN** the command line has `--limit font-files=10 --limit font-files=20`
- **THEN** the program exits with the usage code, naming the limit

#### Scenario: A document cannot raise a limit

- **WHEN** a document whose text outgrows its source by 2 MiB also sets
  `:reference-growth: 4MiB`, `:limit-reference-growth: 4MiB` and
  `:adocpdf-limits: reference-growth=4MiB`
- **THEN** it is refused, naming the limit of 1 MiB

#### Scenario: Sizes with a unit

- **WHEN** the command line has `--limit reference-growth=2MiB`
- **THEN** the limit is 2,097,152 bytes, and `2KiB` and a bare `2048` are read
  as 2,048 bytes
