## REMOVED Requirements

### Requirement: Text is laid out with optimal line breaking

**Reason**: The user decided on 2026-12-19 that lines are filled in turn, as
Asciidoctor PDF fills them, for speed and to match the reference.

**Migration**: Replaced by "Lines are filled in turn, as the reference fills
them", and "A theme decides how paragraphs are set", which keeps the theme's
settings for justification, language, and widowed and orphaned lines.

## ADDED Requirements

### Requirement: Lines are filled in turn, as the reference fills them

The system SHALL break a paragraph into lines by filling each line in turn
with as many words as fit, as Asciidoctor PDF does, whether or not the text
is justified. A line SHALL break only where Asciidoctor PDF can break one: at
a space, a tab or a zero-width space, after a hyphen-minus, or at a soft
hyphen. A word wider than the line SHALL be divided where the reference
divides it.

#### Scenario: A paragraph is filled line by line

- **WHEN** the paragraph "The quick brown fox jumps over the lazy dog while
  extraordinarily incomprehensible counterrevolutionaries deliberate
  unconstitutionally over institutionalization in a room with no windows and
  one door." is set under the default theme
- **THEN** its second line ends with `in a room with no`, as in the reference

#### Scenario: Ragged-right text is filled the same way

- **WHEN** the same paragraph is set under a theme that does not justify
- **THEN** its lines end where the reference's do

#### Scenario: No break where the reference has none

- **WHEN** a line would end inside `https://example.com/a/b/c` or beside an
  em dash
- **THEN** the line ends where the reference ends it

### Requirement: A theme decides how paragraphs are set

A theme SHALL be able to specify whether text is justified, the language the
text is written in, and how strongly widowed and orphaned lines are to be
avoided. Every one of these settings SHALL be carried by the theme and SHALL
NOT be read from the environment.

#### Scenario: A theme can justify text

- **WHEN** a theme specifies justified text
- **THEN** the rendered paragraphs are set flush to both margins
- **AND** a theme that does not specify it renders ragged-right

#### Scenario: Hyphenation follows the theme's language

- **WHEN** a theme specifies justified text and names a language
- **THEN** words are hyphenated according to that language
- **AND** a theme naming no language produces no hyphenation

#### Scenario: Widowed and orphaned lines are avoided

- **WHEN** a paragraph would otherwise leave a single line stranded at the foot
  or head of a page
- **THEN** the layout avoids stranding it, according to the theme's setting

#### Scenario: Layout settings do not come from the environment

- **WHEN** the same document is rendered twice under different host locales and
  environments
- **THEN** the two outputs are byte-identical

### Requirement: The first and last lines of a mixed paragraph are within a point

The first line's top and the last line's bottom of a paragraph that mixes
faces SHALL be placed by the shared lower edge, without a second pass of
layout, and SHALL differ from Asciidoctor PDF's by no more than the spread of
the paragraph's faces. Under the default theme that is at most 0.95 pt.

#### Scenario: A paragraph of nothing but code

- **WHEN** a paragraph of one line holds nothing but inline code, between two
  paragraphs of prose, under the default theme
- **THEN** its baseline is 0.95 pt further from the paragraph above than in
  the reference, within 0.02 pt
- **AND** the baseline of the paragraph after it is as far from it as in the
  reference

#### Scenario: Larger text away from the last line

- **WHEN** a paragraph's `big` text is on a line other than its last, under
  the default theme
- **THEN** the paragraph after it starts 0.61 pt further down than in the
  reference, within 0.02 pt

#### Scenario: Larger text on the last line

- **WHEN** a paragraph's `big` text is on its last line only, under the
  default theme
- **THEN** its first baseline is 0.61 pt nearer the paragraph above than in
  the reference, within 0.02 pt, and its lines are as far apart as in the
  reference

## MODIFIED Requirements

### Requirement: A line's height comes from its typeface and theme

A line SHALL be as tall as the tallest face in it, as Asciidoctor PDF makes
it. The distance from one baseline to the next SHALL be the height of the
lower line's tallest face at its size, which is ascent, descent and line gap,
plus the leading the paragraph's line height adds, which may take away. Every
run of a paragraph SHALL have the same lower edge, the deepest descent of any
face in the paragraph, so that the paragraph is set in one pass of layout.

#### Scenario: Body text

- **WHEN** a paragraph of three lines is set under the default theme
- **THEN** its baselines are 15.8 points apart

#### Scenario: Larger text in a line

- **WHEN** a middle line of a paragraph holds text of the `big` role
- **THEN** that line is further from the line above than the others are, by
  as much as in the reference, and the line below it is not moved

#### Scenario: Larger text on the first line

- **WHEN** the first line of a paragraph holds text of the `big` role
- **THEN** its baseline is as far from the paragraph above as in the
  reference

#### Scenario: Smaller and larger text in one line

- **WHEN** one line of a paragraph holds text of the `small` role and of the
  `big` role
- **THEN** its baseline is as far from the line above as in the reference

#### Scenario: Smaller text in a line

- **WHEN** one line of a paragraph holds text of the `small` role and nothing
  taller than the paragraph's own text
- **THEN** the lines are evenly apart, as in the reference

#### Scenario: Inline code in a line of prose

- **WHEN** inline code is on the first, a middle or the last line of a
  paragraph of prose, under the default theme
- **THEN** every baseline of that paragraph and of the next is where the
  reference has it

#### Scenario: A paragraph in one face is unchanged

- **WHEN** a document whose paragraphs each use one face is rendered
- **THEN** its PDF is byte-identical to the one rendered before this rule
