## MODIFIED Requirements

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
