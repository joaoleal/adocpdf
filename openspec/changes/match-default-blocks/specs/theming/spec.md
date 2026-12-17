## ADDED Requirements

### Requirement: A theme styles every block

A theme SHALL be able to set the text, background, border (colour, width, style
and radius, by side where the reference allows), padding and spacing of code
blocks, examples, sidebars, admonitions with their labels by kind, quotations
and verses with their attributions, lists, callout lists, description lists and
thematic breaks.

#### Scenario: One kind of admonition

- **WHEN** a theme sets `admonition: label: warning: font-color: FF0000`
- **THEN** the labels of warnings are red and those of notes are not

#### Scenario: A double rule beside a quotation

- **WHEN** a theme sets `quote: border-left-width: 2` and its border's style to
  `double`
- **THEN** a quotation has one line 2 points wide at its left, as with `solid`,
  and none elsewhere, as in the reference

#### Scenario: A double rule in an admonition

- **WHEN** a theme sets `admonition: column-rule-width: 3` and its
  `column-rule-style` to `double`
- **THEN** two lines 3 points wide stand between the label and the text, their
  middles 3 points to each side of the single line's, 6 points apart
- **AND** the text begins where it does beside the single line

#### Scenario: Something a border cannot be

- **WHEN** a theme sets `example: border-style: wavy`
- **THEN** the key is reported with its file and line
- **AND** examples keep the border they would have had

### Requirement: Blocks look like Asciidoctor PDF's by default

Under the default theme, each block this system renders SHALL have the box, the
rules, the colours, the typeface, the sizes and the spacing that Asciidoctor PDF
2.3 gives it, each within half a point.

#### Scenario: Code

- **WHEN** a listing is set under the default theme
- **THEN** it is in M+ 1mn at 11 points on `F5F5F5`, with a rounded border
  coloured `CCCCCC`, and its baselines as far apart as the reference's

#### Scenario: A quotation

- **WHEN** a quotation with an attribution is set under it
- **THEN** it has a rule 4 points wide coloured `EEEEEE` at its left and text of
  13 points
- **AND** "— Ann Author, A Work" is below in 9 points, coloured `999999`, upright

#### Scenario: A quotation from a work alone

- **WHEN** a quotation names a work and nobody, as `[quote, , A Work]`
- **THEN** no line is below it, as in the reference

#### Scenario: A callout list after its code

- **WHEN** a callout list follows a listing directly
- **THEN** it stands nearer to it than other blocks stand to each other

### Requirement: A box is open where a page divides it

A block with a border or background that goes over a page's end SHALL be closed
on neither page at the division as Asciidoctor PDF draws it, and no line of its
text SHALL lie outside it.

#### Scenario: A long listing

- **WHEN** a listing of eighty lines begins halfway down a page
- **THEN** its background reaches the foot of that page's text and continues at
  the top of the next
- **AND** the ends at the division are drawn as the reference draws them
