# block-constructs Specification

## Purpose

The block-level constructs this renderer honours beyond the section and the
paragraph — verbatim blocks, admonitions, quotations, the compound containers,
lists, breaks and block titles — and how each is presented on a typeset page.

## Requirements

### Requirement: Verbatim blocks preserve their content exactly

The system SHALL render literal, listing and source blocks with their content
preserved exactly as written: every space, line break and delimiter character
intact, no substitution applied, and no reflowing by the layout engine.

Verbatim content SHALL be set in a monospaced face, visually distinguished from
body text.

A source block SHALL render its content verbatim whether or not a language is
declared. The declared language SHALL NOT change the presentation.

#### Scenario: A listing block keeps its whitespace

- **WHEN** a listing block contains indented lines and blank lines
- **THEN** the output preserves the indentation and the blank lines
- **AND** the lines are not reflowed to fill the measure

#### Scenario: Verbatim content is not substituted

- **WHEN** a verbatim block contains text that would otherwise be formatting,
  an attribute reference or a character replacement
- **THEN** that text appears exactly as written
- **AND** no substitution has been applied

#### Scenario: An unterminated verbatim block does not abort the render

- **WHEN** a verbatim block's opening delimiter has no matching close
- **THEN** the render succeeds
- **AND** what the source could be understood to mean is rendered
- **AND** anything that could not be represented is reported
### Requirement: Admonitions are labelled and set apart

The system SHALL render the five admonition kinds the AsciiDoc language defines
— note, tip, important, caution and warning — in both the single-paragraph form
and the delimited-block form.

An admonition SHALL be visually set apart from the body text around it and
SHALL carry a label identifying which kind it is.

#### Scenario: A paragraph-form admonition is labelled

- **WHEN** a paragraph begins with an admonition marker
- **THEN** the paragraph renders set apart from surrounding body text
- **AND** the output carries a label naming the admonition kind

#### Scenario: A block-form admonition may hold several blocks

- **WHEN** a delimited admonition contains more than one paragraph
- **THEN** all of its content renders inside the same set-apart region
- **AND** the region carries one label
### Requirement: Quotations carry their attribution

The system SHALL render quote blocks and verse blocks, and SHALL render the
attribution and citation title where the source supplies them.

A verse SHALL preserve the line breaks of its content; a quote SHALL allow its
content to be reflowed.

#### Scenario: A quote renders with its attribution

- **WHEN** a quote block declares an attribution and a citation title
- **THEN** the quoted text renders set apart from body text
- **AND** the attribution and citation appear with it

#### Scenario: A verse keeps its line breaks

- **WHEN** a verse block contains several short lines
- **THEN** each line begins on a new line in the output

#### Scenario: A quote without attribution still renders

- **WHEN** a quote block declares neither attribution nor citation
- **THEN** the quoted text renders
- **AND** no empty attribution line appears
### Requirement: Compound blocks contain other blocks

The system SHALL render example blocks, sidebars and open blocks, and SHALL
render the blocks nested inside them.

An example block and a sidebar SHALL each be visually distinguishable from body
text and from one another. An open block SHALL group its content without
imposing a presentation of its own.

Nesting SHALL be honoured to the depth the source uses.

#### Scenario: A sidebar renders its nested content

- **WHEN** a sidebar contains a paragraph and a list
- **THEN** both render inside the sidebar's region

#### Scenario: Compound blocks nest

- **WHEN** an example block contains a sidebar containing a paragraph
- **THEN** the nesting is visible in the output
### Requirement: Lists render with their structure

The system SHALL render unordered lists, ordered lists and description lists,
including nesting to the depth the source uses.

An unordered list item SHALL carry a marker; an ordered list item SHALL carry a
number reflecting its position; a description list SHALL present each term with
its description. Nested levels SHALL be indented relative to their parent.

A marker SHALL be set on the same line as the beginning of the text it marks,
so that an item reads as one thing rather than as a mark above a paragraph.

An ordered item's number SHALL be the one the renderer determined. Where the
source declares a starting number, the renderer SHALL count from it rather than
from one. The number SHALL NOT be inferred by the layout engine from the text it
was given, because a number the renderer did not choose is a number it cannot
guarantee.

A list continuation SHALL attach the block that follows it to the preceding
list item rather than ending the list.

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
- **AND** this holds for unordered, ordered and description items alike

#### Scenario: An item's text does not start a line of its own

- **WHEN** a list item's text is short enough to fit beside its marker
- **THEN** no line of the output contains the marker and nothing else

#### Scenario: A description list pairs terms with descriptions

- **WHEN** a description list defines two terms
- **THEN** each term renders with its description

#### Scenario: A continuation keeps a block inside its item

- **WHEN** a list item is followed by a continuation and a further paragraph
- **THEN** that paragraph renders as part of the item
- **AND** the list continues afterwards rather than restarting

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

### Requirement: A block title is rendered with its block

Where the source gives a block a title, the system SHALL render that title with
the block it belongs to, visually distinguished from both the block's content
and from body text.

#### Scenario: A titled block shows its title

- **WHEN** a block is preceded by a block title
- **THEN** the title renders immediately with that block
- **AND** it is distinguishable from the block's content

#### Scenario: A block title is not a heading

- **WHEN** a document contains a block title and a section heading
- **THEN** the two are presented differently
- **AND** the block title does not affect section nesting
### Requirement: Comments never reach the page

The system SHALL render neither single-line comments nor comment blocks, and
SHALL NOT report them as skipped constructs: a comment is content the author
asked to omit, not content the renderer failed to handle.

#### Scenario: A comment is absent from the output

- **WHEN** a document contains a single-line comment and a comment block
- **THEN** neither appears in the rendered text
- **AND** neither is named in the report
### Requirement: Markdown-compatible syntax is honoured

Where the AsciiDoc language accepts a Markdown-compatible spelling of a
construct this renderer supports, the system SHALL render it identically to the
AsciiDoc spelling.

#### Scenario: A Markdown heading is a section heading

- **WHEN** a document uses Markdown-style heading markers
- **THEN** the headings render at the same levels as the AsciiDoc spelling
  would produce

#### Scenario: A fenced code block is a listing block

- **WHEN** a document contains a fenced code block
- **THEN** its content renders verbatim, as a listing block would

### Requirement: Lists honour the presentation the source declares

The system SHALL honour the presentation attributes the AsciiDoc language
defines for lists: an unordered list's marker shape, a description list set
horizontally or as questions and answers, and a checklist's checked and
unchecked items.

A checklist item's marker SHALL show whether it is checked, and the marker
syntax SHALL NOT appear as text on the page.

Where a presentation attribute is not honoured, the list SHALL still render with
its default presentation and the attribute SHALL be reported, so that the
content is never lost to a presentation choice.

#### Scenario: A declared marker shape is used

- **WHEN** an unordered list declares a marker shape
- **THEN** its items carry that shape rather than the default

#### Scenario: A horizontal description list sets terms beside descriptions

- **WHEN** a description list is declared horizontal
- **THEN** each term is set beside its description rather than in front of it
- **AND** the terms align with one another

#### Scenario: A checklist shows what is checked

- **WHEN** a list contains a checked item and an unchecked item
- **THEN** each item's marker shows its state
- **AND** no bracket from the checklist syntax appears as text

#### Scenario: An unhonoured list attribute costs no content

- **WHEN** a list declares a presentation attribute this renderer does not
  honour
- **THEN** every item still renders
- **AND** the attribute is named in the skipped report

### Requirement: Paragraphs honour the presentation the source declares

The system SHALL honour the alignment a paragraph declares — left, centre,
right or justified — and SHALL set a paragraph declared as a lead paragraph
distinctly from body text.

An alignment a paragraph declares SHALL override the theme's justification
setting for that paragraph only, and SHALL NOT change how any other paragraph is
set.

#### Scenario: A centred paragraph is centred

- **WHEN** a paragraph declares centre alignment
- **THEN** its lines are centred on the measure
- **AND** the paragraphs around it are unaffected

#### Scenario: A justified paragraph is justified under an unjustified theme

- **WHEN** a paragraph declares justified alignment under a theme that does not
  justify
- **THEN** that paragraph is set flush to both margins
- **AND** the rest of the document remains ragged-right

#### Scenario: A lead paragraph is set apart

- **WHEN** a paragraph is declared a lead paragraph
- **THEN** it is set distinctly from the body text around it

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

### Requirement: An admonition is labelled with its caption

The system SHALL label an admonition with its caption: the block's `caption`
attribute, else the document's `note-caption`, `tip-caption`,
`important-caption`, `caution-caption` or `warning-caption` where the block
stands, else `Note`, `Tip`, `Important`, `Caution` or `Warning`. The theme's
`admonition_label_text_transform` SHALL set its case. The caption SHALL be
printed as written.

#### Scenario: A theme that changes no case

- **WHEN** a theme that extends nothing labels a note
- **THEN** the label is `Note`

#### Scenario: The default theme

- **WHEN** the default theme labels a note
- **THEN** the label is `NOTE`

#### Scenario: A caption of the document's

- **WHEN** the document sets `:tip-caption: Hinweis` before a tip, under a
  theme that changes no case
- **THEN** the tip is labelled `Hinweis`

#### Scenario: A caption of the block's

- **WHEN** a note has `[NOTE,caption=Eigen]`
- **THEN** it is labelled `Eigen`

#### Scenario: A caption with markup characters

- **WHEN** a caption is `*Bold* & <x>`
- **THEN** the label is those characters, with nothing bold

#### Scenario: A caption capitalised

- **WHEN** a theme capitalises labels and a caption is `ǆungla`
- **THEN** the label is `ǅungla`, the title case of its first letter

#### Scenario: A Georgian capital capitalised

- **WHEN** a theme capitalises labels and a caption is `ᲐA`
- **THEN** the label is `აa`, as the reference prints it
