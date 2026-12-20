## ADDED Requirements

### Requirement: A callout is marked by its number

In a verbatim block the system SHALL print each callout as its number drawn in
the theme's callout glyphs, set apart from the code by the theme's callout
colour. The marker's source, with the comment mark that hides it, SHALL NOT
appear. Several callouts on a line SHALL all print, in order.

#### Scenario: A callout behind a comment mark

- **WHEN** a Ruby listing has the line `puts 1 # <1>`
- **THEN** the line prints as `puts 1 ①`
- **AND** neither `#` nor `<1>` appears on it

#### Scenario: Several callouts and an automatic one

- **WHEN** one line ends with `<2> <3>` and another with `<.>`
- **THEN** the first ends with `② ③`
- **AND** the second ends with the next automatic number

#### Scenario: A space after a callout

- **WHEN** a line ends with `<1>` and a space
- **THEN** the callout is printed as one

#### Scenario: An escaped callout is code

- **WHEN** a line ends with `\<5>`
- **THEN** it ends with `<5>` as text

#### Scenario: A marker in the middle of a line is code

- **WHEN** a line reads `a <1> b`
- **THEN** it prints `a <1> b`

#### Scenario: Callouts are not honoured where they are turned off

- **WHEN** a listing's substitutions leave callouts out
- **THEN** `<1>` prints as text

### Requirement: A callout list carries the glyphs of its callouts

The items of a callout list SHALL be marked with the same glyphs as the
callouts in the code, counted from one in the order of the items, whatever
numbers the source writes. Blocks attached to an item SHALL stay in it.

#### Scenario: The list matches the code

- **WHEN** a listing with two callouts is followed by `<1> One` and `<2> Two`
- **THEN** the list reads `① One` and `② Two`
- **AND** no bullet appears

#### Scenario: A callout list keeps its title

- **WHEN** a callout list has a block title
- **THEN** the title is printed above it

#### Scenario: Numbers out of order

- **WHEN** a callout list is written `<2>` and then `<1>`
- **THEN** its items are marked `①` and `②`
- **AND** the list is named in the skipped report as out of sequence

### Requirement: A callout number without a glyph is reported

A callout, or an item of a callout list, whose number the theme's glyphs do
not reach SHALL print without a marker, its text kept, and SHALL be named in
the skipped report with its location.

#### Scenario: The twenty-first callout

- **WHEN** a listing has the callout `<21>` under the default theme, whose
  glyphs end at 20
- **THEN** its line prints without a marker and the render succeeds
- **AND** the callout is named in the skipped report

### Requirement: A numbered list's numerals follow its depth and style

A numbered list SHALL use the numerals its style names, or else those of the
depth its markers give: arabic, lower-case letters, lower-case roman,
upper-case letters and upper-case roman. The styles SHALL be `arabic`,
`decimal`, `loweralpha`, `upperalpha`, `lowerroman`, `upperroman` and
`lowergreek`. A style it does not know SHALL be reported, and arabic used.

#### Scenario: Five depths

- **WHEN** numbered lists are nested from `.` to `.....`
- **THEN** their first items are marked `1.`, `a.`, `i.`, `A.` and `I.`

#### Scenario: A declared style

- **WHEN** lists of two items are declared `upperroman`, `lowergreek` and
  `decimal`
- **THEN** they are marked `I.` `II.`, `α.` `β.` and `01.` `02.`

#### Scenario: Letters run past z

- **WHEN** a list is declared `[loweralpha,start=26]`
- **THEN** its items are marked `z.` and `aa.`

#### Scenario: An unknown style

- **WHEN** a list is declared `[bogus]`
- **THEN** it is marked `1.`, `2.`
- **AND** the style is named in the skipped report with its location

### Requirement: A numbered list counts as the source says

A numbered list SHALL count from its declared start, which may be negative for
arabic and roman numerals, and SHALL count down where it is declared reversed,
from the number of its items unless a start is given. A start no numeral of the
style can show SHALL be reported, and the style's first numeral used.

#### Scenario: A reversed list

- **WHEN** a list of three items is declared `%reversed`
- **THEN** its items are marked `3.`, `2.` and `1.`

#### Scenario: A negative start

- **WHEN** a list of two items is declared `[start=-2]`
- **THEN** its items are marked `-2.` and `-1.`

#### Scenario: A start letters cannot show

- **WHEN** a list is declared `[upperalpha,start=0]`
- **THEN** its first item is marked `A.`
- **AND** the start is named in the skipped report

### Requirement: A bullet follows its list's depth

A bulleted list that declares no shape SHALL be marked with a disc at the first
depth of lists, a circle at the second and a square at every depth after, where
bulleted and numbered lists around it both count. A shape the source declares
SHALL hold for that list alone.

#### Scenario: Four depths

- **WHEN** bulleted lists are nested four deep
- **THEN** they are marked with a disc, a circle, a square and a square

#### Scenario: A bulleted list in a numbered one

- **WHEN** a bulleted list is inside an item of a numbered list
- **THEN** it is marked with a circle

#### Scenario: A declared shape is not inherited

- **WHEN** a list declared `square` holds a list that declares nothing
- **THEN** the inner list is marked with a circle

#### Scenario: An unknown shape

- **WHEN** a bulleted list is declared `[bogus]`
- **THEN** it is marked with a disc
- **AND** the style is named in the skipped report

### Requirement: A description list may be set as a list of items

A description list declared `ordered` or `unordered` SHALL be set as a numbered
or a bulleted list whose items begin with the term in bold and a colon. The
colon SHALL be left out where the term ends in punctuation, replaced by the
`subject-stop` the source gives, and, where the list has the role `stack`, left
out with the text set below the term.

#### Scenario: Terms as bullets

- **WHEN** a list declared `[unordered]` has the term `a` described as `b`
- **THEN** it reads `• a: b`, with `a:` in bold

#### Scenario: A stacked list

- **WHEN** a list declared `[unordered.stack]` has that term
- **THEN** `b` is on the line below `a`, and there is no colon

#### Scenario: A term without a description

- **WHEN** such a list has a term and no text
- **THEN** the item is the term in bold, with no colon

### Requirement: A marker is set beside the text it marks

A marker SHALL be set on the same line as the beginning of the text it marks,
so that an item reads as one thing rather than as a mark above a paragraph.

#### Scenario: A short item

- **WHEN** a bulleted, a numbered and a callout list each hold one short item
- **THEN** each marker is on the line of its item's text

### Requirement: An ordered item's number is the renderer's own

An ordered item's number SHALL be the one the renderer determined, counting
from the start the source declares. It SHALL NOT be inferred by the layout
engine from the text it was given, because a number the renderer did not choose
is a number it cannot guarantee.

#### Scenario: Text that looks like numbering

- **WHEN** an ordered list's only item has the text `5. five`
- **THEN** it prints `1.` followed by `5. five`

### Requirement: A continuation attaches a block to its item

A list continuation SHALL attach the block that follows it to the preceding
list item rather than ending the list.

#### Scenario: The list goes on after it

- **WHEN** a numbered list's first item has a paragraph attached
- **THEN** the paragraph is inside the item, and the next item is the second

### Requirement: Every line of a verse begins a line

Each line of a verse SHALL begin a new line on the page whatever it begins with:
text, formatting, a link, code, a passthrough, an attribute reference, or a
construct that is reported and not honoured. Blank lines SHALL stay. No line
SHALL be added that the source does not have.

#### Scenario: Lines that begin with formatting

- **WHEN** a verse has the lines `Roses are red`, `*Violets* are blue` and
  `_Sugar_ is sweet`
- **THEN** it prints as three lines

#### Scenario: Lines that begin with something else

- **WHEN** lines of a verse begin with a link, a bare address, code, marked
  text, a role, a passthrough, an attribute reference, a character reference or
  a cross-reference
- **THEN** each begins a line of its own

#### Scenario: Formatting over a line's end

- **WHEN** formatted text begins in one line of a verse and ends in the next
- **THEN** both lines stand, formatted

#### Scenario: A break that is written out

- **WHEN** a line ends in ` +` and the next begins with formatting
- **THEN** there is one break between them and no blank line

### Requirement: A verse keeps the spaces its lines begin with

The spaces a verse's line begins with SHALL be kept, in number, before text and
formatting alike. A tab SHALL reach to the next fourth column, counted
in the characters printed. A line too long
for the page SHALL go on at the left edge, without the indent.

#### Scenario: Indented lines

- **WHEN** lines of a verse begin with two spaces, four spaces and a tab
- **THEN** they are set in by the width of two, four and four spaces

#### Scenario: An indent before formatting

- **WHEN** a line reads two spaces and then `*bold*`
- **THEN** "bold" is set in by two spaces

#### Scenario: A tab between words

- **WHEN** a line reads `ab`, a tab, `cd`
- **THEN** the two words are two spaces apart, not joined

#### Scenario: A tab behind formatting

- **WHEN** a line reads `*ab*`, a tab, `cd`
- **THEN** the two words are two spaces apart, as they are without the bold

### Requirement: A plain item in a checklist has no bullet

In a bulleted list where any item begins with a checkbox, an item without one
SHALL have no marker, and its text SHALL begin where the text of a checked item
begins.

#### Scenario: A plain item beside checked ones

- **WHEN** a list is `* Plain`, `* [x] Done`, `* [ ] Todo`
- **THEN** `Plain` has no bullet, and `Done` and `Todo` have their boxes
- **AND** the three texts begin at the same place

#### Scenario: A list without checkboxes

- **WHEN** a list is `* Plain` and `* Other`
- **THEN** both have their bullet

## MODIFIED Requirements

### Requirement: Lists render with their structure

The system SHALL render unordered, ordered and description lists, nested to the
depth the source uses, each level indented relative to its parent. An unordered
list item SHALL carry a marker and an ordered one a numeral reflecting its
position, unless the source asks for none. A description list SHALL present
each term with its description.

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

#### Scenario: A list asks for no marker

- **WHEN** a numbered list is declared `unstyled`, or a bulleted one `none`
- **THEN** its items render with no numeral and no bullet
- **AND** nothing is named in the skipped report
