## ADDED Requirements

### Requirement: Whitespace in prose is collapsed as the reference collapses it

Wherever Asciidoctor PDF normalizes prose, the system SHALL set every run of
spaces, tabs and line feeds as one space that a line may end at, inline code
included. Text in the places it does not normalize SHALL be kept as it is:
a quote's attribution and citation, the revision line, a contents entry, an
image's alt text, and the labels of audio and video. A no-break space SHALL
NOT be collapsed. Literal, listing and other verbatim blocks SHALL keep
every space.

#### Scenario: Runs of spaces

- **WHEN** the paragraph `a  b    c d` is set
- **THEN** it is set as `a b c d`, as wide as in the reference

#### Scenario: Tabs

- **WHEN** a paragraph has `alpha`, three tabs and `beta`
- **THEN** it is set as `alpha beta`
- **AND** a line may end at that space, as in the reference

#### Scenario: A no-break space is not whitespace

- **WHEN** `ten{nbsp}{nbsp}kilometres` is set
- **THEN** both no-break spaces are kept

#### Scenario: Verbatim text keeps its spaces

- **WHEN** a listing block holds `a  b` and a literal paragraph holds `c   d`
- **THEN** both are set with every space

### Requirement: A soft hyphen is copied only where a line ends at it

A soft hyphen SHALL remain a place where a line may end. Where no line ends
at it, the text a reader copies SHALL NOT contain it. Where a line ends at
it, the hyphen drawn SHALL be copied as one U+00AD, as in the reference.

#### Scenario: A soft hyphen inside a line

- **WHEN** `super&#173;cali&#173;fragilistic` is set on one line
- **THEN** the copied text is `supercalifragilistic`

#### Scenario: A line ending at a soft hyphen

- **WHEN** a line ends at a soft hyphen
- **THEN** a hyphen is drawn where the reference draws it
- **AND** the copied text has one U+00AD there, and no other

### Requirement: A word wider than its place is divided at that place's edge

A word wider than the place it is set in SHALL start a line and be divided
where the line is full, as the reference divides it. That place is the
page's text, a list item at any level, the inside of a box, an admonition's
text, or a description beside its term. A word continued across formatting
SHALL be measured whole.

#### Scenario: A word in a list item

- **WHEN** `* x x aaaa…aaaa end` holds a word wider than the item but not
  than the page
- **THEN** the word starts a line and is divided at the item's right edge,
  where the reference divides it

#### Scenario: A word continued across formatting

- **WHEN** a word is written as `**aaa**aaaa…` and, whole, is wider than its
  place
- **THEN** it is divided where the reference divides it

#### Scenario: A word that fits

- **WHEN** a word is narrower than its place
- **THEN** it is not divided

#### Scenario: A word of characters made of several code points in a paragraph

- **WHEN** a paragraph holds a word wider than the page, made of the
  Devanagari `कि` or of Thai with vowel signs above or below its letters
- **THEN** each line ends between two characters, never inside one

#### Scenario: A word of characters no typeface has

- **WHEN** a word wider than its place is made of characters no typeface of
  the theme has, such as family emoji or Devanagari under the default theme
- **THEN** each is counted as wide as the box drawn for it, and the word is
  divided inside the margin

#### Scenario: A first line in capitals

- **WHEN** a theme sets an abstract's first line in capitals, or
  capitalizes it, and the first word is too wide for the line in that case
- **THEN** the word is divided inside the margin, and a capitalized word has
  one capital, at its start
- **AND** where a later word is too wide in that case, the first line ends
  before it

#### Scenario: Characters measured as the engine draws them

- **WHEN** a word holds a character the engine never draws, such as a
  variation selector, a mark the font has only in a composed letter, or
  text in a style its family has no face for
- **THEN** it is counted as the engine draws it: no width, the composed
  letter, or the family's nearest face

#### Scenario: A word of characters only a fallback font has

- **WHEN** a word wider than its place is made of characters only a fallback
  font of the theme has
- **THEN** each is counted as wide as that font draws it, and the word is
  divided inside the margin

#### Scenario: A word of characters made of several code points

- **WHEN** a first line with a style of its own begins with a word wider than
  the line, made of `e` with a combining acute, a family emoji joined by
  zero-width joiners, a flag, or the Devanagari `कि`
- **THEN** the word is divided only between characters, never inside one, and
  each character is shaped and copied whole
