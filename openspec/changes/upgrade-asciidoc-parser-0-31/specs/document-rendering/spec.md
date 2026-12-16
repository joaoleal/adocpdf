## REMOVED Requirements

### Requirement: Source content cannot alter rendering instructions

**Reason**: Its scenario "A marker the parser reserves cannot be typed by a
document" required refusing any document containing a character the parsing
component or the renderer reserved for an in-band marker. Inline structure no
longer travels in-band in either component, so the refusal protects nothing and
is withdrawn. Every other obligation of this requirement carries forward
unchanged, and is strengthened, in "Source text is content only".

**Migration**: Documents previously refused for containing U+FDD0–U+FDEF or
U+E000–U+E003 now render, with those characters set as text. No action is
needed.

### Requirement: Rendering terminates or refuses, on every input

**Reason**: Three of its scenarios required refusing specific inputs: a
vertical tab or form feed, a carriage return followed by non-newline
whitespace, and an image or icon macro with no target. Each worked around a
defect in the parsing component that the adopted version no longer has, so
each refusal is withdrawn. The general obligations are carried forward as three
narrower requirements: "Rendering returns on every input", "A refusal that
works around a component defect is bounded", and "An abrupt failure in a
component is contained".

**Migration**: Documents previously refused for those characters or that
construct now render. An image or icon macro with no target is not a macro, as
in Asciidoctor, so its text renders as written. No action is needed.

## ADDED Requirements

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
- **AND** each such character is carried into the document's text unchanged,
  as content; how it is drawn depends on whether the font in use has a glyph
  for it, as for any other character
- **AND** the text around it reaches the page
- **AND** no formatting, cross-reference, footnote, passthrough or other
  structure results from it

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
