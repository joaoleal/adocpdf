## ADDED Requirements

### Requirement: A quote's attribution and citation title keep their formatting

A quote's attribution and citation title, written on a `--` line or as a
single-quoted block attribute value, SHALL be read as inline content, as body
text is: formatting in them SHALL reach the page, and a construct that is not
honoured SHALL be reported and its text kept.

#### Scenario: Formatting on an attribution line

- **WHEN** a quoted paragraph ends with `-- *Abraham* Lincoln, _Gettysburg
  Address_`
- **THEN** the attribution reads `Abraham Lincoln`, with `Abraham` in bold
- **AND** the citation title reads `Gettysburg Address`, emphasised
- **AND** nothing is reported as skipped

#### Scenario: Formatting in a single-quoted attribute value

- **WHEN** a quote block declares `[quote, '*Abraham* Lincoln']`
- **THEN** the attribution reads `Abraham Lincoln`, with `Abraham` in bold

#### Scenario: An unhonoured construct in an attribution is reported

- **WHEN** an attribution line holds a link, a footnote or a role that has no
  typographic meaning
- **THEN** the render succeeds and the text a reader would see is kept
- **AND** the report names the construct, at the quote's location

### Requirement: An unquoted attribution is literal

An attribution or citation title written as an unquoted or double-quoted block
attribute value has no substitutions applied. Its text SHALL reach the page as
written, with its character references resolved.

#### Scenario: An unquoted attribute value is literal

- **WHEN** a quote block declares `[quote, *Abraham* Lincoln]`
- **THEN** the attribution reads `*Abraham* Lincoln`, asterisks included
- **AND** no formatting results from it

#### Scenario: A reference in an unquoted attribute value is resolved

- **WHEN** a quote block declares `[quote, Ann &#167; Bob]`
- **THEN** the attribution reads `Ann § Bob`

### Requirement: A reference in a title set by an attribute cannot be escaped

A character reference in a document title set by an attribute SHALL be
resolved even when it is escaped or inside a passthrough, because the two
cannot be told apart there. The support inventory SHALL record this limit.

#### Scenario: An escaped reference in a title set by an attribute is resolved

- **WHEN** a document sets `:doctitle: Ann \&#167; Bob`
- **THEN** the title does not show `&#167;`
- **AND** the support inventory records that a reference cannot be escaped
  there

## MODIFIED Requirements

### Requirement: Attribute references resolve

An attribute reference in inline text SHALL be replaced by the attribute's
value, whether the attribute is built in or defined by the document.

A reference to an attribute that is not set SHALL NOT fail the render. The
reference SHALL be left as the author wrote it and SHALL be reported, so that a
missing definition is visible rather than silently producing empty text.

#### Scenario: A defined attribute is substituted

- **WHEN** a document defines an attribute and a later paragraph references it
- **THEN** the attribute's value appears in the rendered text
- **AND** the reference syntax does not

#### Scenario: An undefined attribute is reported, not dropped

- **WHEN** a paragraph references an attribute that is never defined
- **THEN** the render succeeds
- **AND** the reference appears in the output as written
- **AND** the report names the unresolved attribute and its source location

#### Scenario: An undefined attribute after other scripts in a title

- **WHEN** a document title holds text outside ASCII before a reference to an
  attribute that is never defined, as in `= Café {version}`
- **THEN** the render succeeds in every build of the renderer
- **AND** the report names the attribute at the line and column of the
  reference

### Requirement: Escaped and passthrough content is literal

Text the author has escaped, and text inside an inline passthrough, SHALL reach
the page exactly as written, with no substitution applied and with the escape
or passthrough syntax itself removed.

Because the output is a typeset page rather than a markup document, passthrough
content SHALL NOT be interpreted as markup of any kind. It is literal text.

The one exception, a title set by an attribute, has its own requirement.

#### Scenario: An escaped delimiter is not formatting

- **WHEN** a paragraph contains a formatting delimiter preceded by a backslash
- **THEN** the delimiter appears in the output as an ordinary character
- **AND** the text around it is not formatted

#### Scenario: Passthrough content is set verbatim

- **WHEN** a paragraph contains an inline passthrough holding text that would
  otherwise be substituted
- **THEN** that text appears exactly as written
- **AND** no substitution has been applied to it

#### Scenario: An escaped reference in body text stays literal

- **WHEN** a paragraph contains `\&#167;`, `+&#167;+` or `+++&#167;+++`
- **THEN** the page shows `&#167;`

#### Scenario: An escaped reference in an attribution stays literal

- **WHEN** an attribution on a `--` line, or in a single-quoted attribute
  value, contains `\&#167;`
- **THEN** the page shows `&#167;`

### Requirement: An inline anchor adds nothing to the text

An inline anchor marks a place. Neither its id nor its reference text SHALL
appear at the point where the anchor is written, in body text or in a quote's
attribution or citation title.

Until anchors are honoured, an anchor SHALL be named in the skipped report
together with its id.

#### Scenario: An anchor in a paragraph

- **WHEN** a paragraph contains `[[ann]]Ann` or `anchor:ann[]Ann`
- **THEN** the page shows `Ann`
- **AND** the report names an anchor with the id `ann` and its source location

#### Scenario: An anchor with reference text

- **WHEN** a paragraph contains `anchor:ann[Ann Smith]Bob`
- **THEN** the page shows `Bob`
- **AND** the report names an anchor with the id `ann`

#### Scenario: An anchor in an attribution

- **WHEN** a quote's attribution line is `-- [[ann]]Ann`
- **THEN** the page shows `Ann` as the attribution
- **AND** the report names an anchor with the id `ann`

#### Scenario: A bibliography entry shows its label once

- **WHEN** a bibliography list item is written `[[[ann]]] Ann Smith`
- **THEN** the page shows `[ann] Ann Smith`
- **AND** the report names an anchor with the id `ann`

## REMOVED Requirements

### Requirement: A reference in an attribution cannot be escaped

**Reason**: The parser now exposes the inline tree of a quote's attribution and
citation title, in which an escaped reference and a real one differ. An escape
there works as in body text, which is what Asciidoctor PDF does.

**Migration**: The limit survives only for a title set with `:doctitle:`, under
the new requirement "A reference in a title set by an attribute cannot be
escaped". An author who escaped a reference in an attribution now sees it
literal, as they asked.
