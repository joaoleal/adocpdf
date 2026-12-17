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
