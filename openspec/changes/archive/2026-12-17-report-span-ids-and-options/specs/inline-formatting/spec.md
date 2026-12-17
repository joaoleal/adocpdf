## MODIFIED Requirements

### Requirement: Inline roles with typographic meaning are honoured

The system SHALL honour the inline roles the AsciiDoc language defines with a
typographic meaning — underline, strikethrough, and the relative sizes larger
and smaller — however the author spells the role, composing them with the
styles already honoured.

A role the system cannot honour SHALL be reported as a skipped construct, named,
and the text it enclosed SHALL still be rendered. No role SHALL be dropped
without either being honoured or being reported.

#### Scenario: An underlined span is underlined

- **WHEN** a span carries the underline role
- **THEN** the text is underlined on the page
- **AND** nothing is reported as skipped

#### Scenario: A struck-through span is struck through

- **WHEN** a span carries the strikethrough role
- **THEN** the text is struck through on the page

#### Scenario: A relative size role changes the size

- **WHEN** a span carries the larger role and another carries the smaller role
- **THEN** the first is set larger than body text and the second smaller

#### Scenario: A role that cannot be honoured is reported, not guessed at

- **WHEN** a span carries a role this renderer has no meaning for
- **THEN** the text it enclosed still appears on the page
- **AND** the role is named in the skipped report
- **AND** the text is set no differently from the body text around it

#### Scenario: A role composes with a style

- **WHEN** a span is both underlined by a role and bold
- **THEN** both are visible on the page

#### Scenario: A role written without the leading dot is a role

- **WHEN** a span's attribute list names a role with no leading dot, as in
  `[underline]#text#` or `[warning]^text^`
- **THEN** it is treated exactly as the same role written `[.underline]` or
  `[.warning]`: a role with a meaning here is applied, and any other is named
  in the skipped report
- **AND** a value holding several space-separated words, as in
  `[underline big]#text#`, is that many roles

#### Scenario: Every spelling of a role on one span is read

- **WHEN** a span carries roles in more than one spelling at once, as in
  `[underline.big]#text#` or `[underline,role=big]#text#`
- **THEN** every role named is applied or reported, none lost

#### Scenario: A quoted attribute is reported as written

- **WHEN** a span's attribute list is a single quoted value, as in
  `["warning"]#text#`
- **THEN** the text still appears on the page
- **AND** the value, quotes included, is named as a role in the skipped report

#### Scenario: An attribute list naming no role reports none

- **WHEN** a span's attribute list carries only an id, an option or nothing,
  as in `[#anchor]#text#`, `[%option]#text#` or `[ ]#text#`
- **THEN** the text appears on the page
- **AND** no role is reported
- **AND** an id or option it carries is reported as what it is, as the
  requirement "Every part of a span's attribute list is honoured or reported"
  states

## ADDED Requirements

### Requirement: Every part of a span's attribute list is honoured or reported

The system SHALL treat every entry of a formatted span's attribute list —
including a passthrough with an attribute list in front of it — as either
honoured or reported. An id, an option, or any other attribute the system
does not honour SHALL be named in the skipped report, by kind and as written,
and the text the span enclosed SHALL still be rendered. None SHALL be dropped
without a report, and none SHALL become part of the document's text.

#### Scenario: An id on a span is reported

- **WHEN** a span carries an id, as in `[#here]#text#`, `[id=here]#text#` or
  `[#here.underline]#text#`
- **THEN** the text appears on the page, set as the span's other attributes
  say
- **AND** the id is named in the skipped report as an id
- **AND** the id does not appear in the rendered text

#### Scenario: An option on a span is reported

- **WHEN** a span carries an option, as in `[%step]#text#`,
  `[opts=step]#text#` or `[options="a,b"]#text#`
- **THEN** the text appears on the page
- **AND** each option is named in the skipped report as an option

#### Scenario: Any other attribute on a span is reported

- **WHEN** a span's attribute list carries an entry that is not a role, an id
  or an option, as in `[x,extra]#text#`, `[,extra]#text#`,
  `[name=value]#text#` or `["q",role=r]#text#`
- **THEN** the text appears on the page
- **AND** that entry is named in the skipped report as an attribute, as
  written

#### Scenario: A passthrough with an attribute list is held to the same rule

- **WHEN** a passthrough has an attribute list in front of it carrying an id,
  as in `[#here]++text++`
- **THEN** the passthrough's text appears on the page verbatim
- **AND** the id is named in the skipped report

#### Scenario: A once-reserved character in an id is reported with it

- **WHEN** a span's id is made of a character the parsing component once
  reserved, as in ``[#\u{fdd0}]`text` ``
- **THEN** the render succeeds and the span's text appears on the page
- **AND** the id, holding that character, is named in the skipped report
