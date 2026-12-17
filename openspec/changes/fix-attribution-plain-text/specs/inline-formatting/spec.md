# Spec Delta

## ADDED Requirements

### Requirement: A character reference prints the character it names

A decimal or hexadecimal character reference, and each of `&amp;`, `&lt;`,
`&gt;`, `&quot;` and `&apos;`, SHALL appear on the page as the character it
names. This SHALL hold in body text, in a quote's attribution and citation
title, and in a document title set by an attribute.

A reference that names no character, or a name outside those five, SHALL
appear as the author wrote it. A resolved character SHALL be text, and SHALL
NOT be read again as part of another reference or of a construct.

#### Scenario: A numeric reference in an attribution

- **WHEN** a quote's attribution is `Ann &#167; Bob` or `Ann &#xA7; Bob`
- **THEN** the page shows `Ann § Bob`
- **AND** nothing is reported as skipped

#### Scenario: Every way of writing an attribution is covered

- **WHEN** a reference appears in an attribution or a citation title written as
  a `--` line, as a quoted block attribute or as an unquoted block attribute
- **THEN** the page shows the character it names

#### Scenario: A document title set by an attribute

- **WHEN** a document sets its title with `:doctitle: Ann &#167; Bob`
- **THEN** the title on the page reads `Ann § Bob`

#### Scenario: The five named references

- **WHEN** an attribution contains `&amp; &lt; &gt; &quot; &apos;`
- **THEN** the page shows `& < > " '` in their place

#### Scenario: Any other name is left as written

- **WHEN** an attribution or a paragraph contains `&hellip;`
- **THEN** the page shows `&hellip;`

#### Scenario: A reference that names no character is left as written

- **WHEN** an attribution contains a reference to a surrogate such as
  `&#xD800;`, one beyond the last code point such as `&#1114112;`, or something
  that only resembles a reference, such as `&#+167;`, `&#;` or `&#167` with no
  semicolon
- **THEN** the render succeeds
- **AND** the page shows what the author wrote

#### Scenario: A reference is resolved once

- **WHEN** an attribution contains `&amp;#167;` or `&#38;#167;`
- **THEN** the page shows `&#167;`

#### Scenario: A resolved character creates no structure

- **WHEN** an attribution contains `&#60;b&#62; &#42;x&#42; &#34;`
- **THEN** the page shows `<b> *x* "`
- **AND** no formatting, markup or rendering instruction results from it

#### Scenario: A bare ampersand is unaffected

- **WHEN** an attribution contains `Tom & Jerry; Bob`
- **THEN** the page shows `Tom & Jerry; Bob`

### Requirement: An inline anchor adds nothing to the text

An inline anchor marks a place. Neither its id nor its reference text SHALL
appear at the point where the anchor is written, in body text or in a quote's
attribution or citation title.

Until anchors are honoured, an anchor in body text SHALL be named in the
skipped report together with its id. The support inventory SHALL record that
an anchor in an attribution or citation title is not reported.

#### Scenario: An anchor in a paragraph

- **WHEN** a paragraph contains `[[ann]]Ann` or `anchor:ann[]Ann`
- **THEN** the page shows `Ann`
- **AND** the report names an anchor with the id `ann` and its source location

#### Scenario: An anchor with reference text

- **WHEN** a paragraph contains `anchor:ann[Ann Smith]Bob`
- **THEN** the page shows `Bob`
- **AND** the report names an anchor with the id `ann`

#### Scenario: An anchor in an attribution

- **WHEN** a quote's attribution is `[[ann]]Ann`
- **THEN** the page shows `Ann` as the attribution

#### Scenario: A bibliography entry shows its label once

- **WHEN** a bibliography list item is written `[[[ann]]] Ann Smith`
- **THEN** the page shows `[ann] Ann Smith`
- **AND** the report names an anchor with the id `ann`

### Requirement: A reference in an attribution cannot be escaped

A character reference in a quote's attribution or citation title, or in a
document title set by an attribute, SHALL be resolved even when it is escaped
or inside a passthrough, because the two cannot be told apart there. The
support inventory SHALL record this limit.

#### Scenario: An escaped reference in an attribution is resolved

- **WHEN** an attribution on a `--` line contains `\&#167;`, `+&#167;+` or
  `+++&#167;+++`
- **THEN** the page shows `§`
- **AND** the support inventory records that a reference cannot be escaped
  there

## MODIFIED Requirements

### Requirement: Escaped and passthrough content is literal

Text the author has escaped, and text inside an inline passthrough, SHALL reach
the page exactly as written, with no substitution applied and with the escape
or passthrough syntax itself removed.

Because the output is a typeset page rather than a markup document, passthrough
content SHALL NOT be interpreted as markup of any kind. It is literal text.

The one exception is a character reference in an attribution, which has its own
requirement.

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
