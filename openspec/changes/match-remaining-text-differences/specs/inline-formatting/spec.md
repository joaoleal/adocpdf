## MODIFIED Requirements

### Requirement: A character reference prints the character it names

A decimal or hexadecimal character reference, and each of `&amp;`, `&lt;`,
`&gt;`, `&quot;`, `&apos;` and `&nbsp;`, SHALL appear on the page as the
character it names: in body text, in a quote's attribution and citation title,
and in a document title set by an attribute. Any other name, and a reference that
names no character, SHALL appear as written. A resolved character SHALL be text,
and SHALL NOT be read again as part of another reference or of a construct.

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

#### Scenario: A no-break space by name

- **WHEN** `Ann&nbsp;B` stands in an attribution, a paragraph, a block title or
  an inline code span
- **THEN** the page shows `Ann` and `B` with a no-break space between them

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

### Requirement: A reference in an attribute's value can be kept literal

A character reference typed in the value of an attribute the document defines
SHALL stay as written where a backslash comes directly before it, and the
backslash SHALL NOT appear, whether or not the reference names a character. It
SHALL also stay as written in a block whose `subs` does not apply the
replacements substitution after attribute references. There, what the value took
from a predefined attribute or from `pass:[]` SHALL still give its character.

#### Scenario: A backslash in the value

- **WHEN** a document sets `:x: \&#167;` and uses `{x}` in a paragraph
- **THEN** the page shows `&#167;`

#### Scenario: A backslash before a name that is no character

- **WHEN** a document sets `:x: \&hellip;` and uses `{x}` in a paragraph
- **THEN** the page shows `&hellip;`

#### Scenario: A block without replacements

- **WHEN** a listing with `subs=attributes` contains `{co}` and `{cpp}`, and the
  document sets `:co: &#167;`
- **THEN** the page shows `&#167;` and `C++`

#### Scenario: An indented paragraph without replacements

- **WHEN** a paragraph that is literal because it is indented has
  `subs=attributes` and contains `{co}` and `{cpp}`
- **THEN** the page shows `&#167;` and `C++`, as in a listing

#### Scenario: A value made of other values

- **WHEN** a listing with `subs=attributes` contains `{d}`, `{s}` and `{m}`, and
  the document sets `:d: {deg}`, `:s: pass:[&#167;]` and `:m: {deg} &#167;`
- **THEN** the page shows `°`, `§` and `° &#167;`

#### Scenario: A block that adds replacements

- **WHEN** a listing with `subs="attributes,replacements"` or `subs=normal`
  contains `{co}`
- **THEN** the page shows `§`

#### Scenario: Text in which attributes are not replaced

- **WHEN** `{nbsp}` or `&#167;` appears in an ordinary listing or literal block,
  or `{nbsp}` appears in an inline passthrough
- **THEN** the page shows it as written

### Requirement: Escaped and passthrough content is literal

Text the author has escaped, and text inside an inline passthrough, SHALL reach
the page as written, with no substitution applied and the escape or passthrough
syntax removed, except that in a raw passthrough, `+++…+++` or `pass:[…]`, a
character reference SHALL give its character. Passthrough content SHALL NOT be
interpreted as markup of any kind: a tag in it is text. A character reference in
an attribution has its own requirement.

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

- **WHEN** a paragraph contains `\&#167;`, `+&#167;+` or `++&#167;++`
- **THEN** the page shows `&#167;`

#### Scenario: A reference in a raw passthrough gives its character

- **WHEN** a paragraph, a title, a heading, a caption, an item or a term contains
  `+++&#167;+++`, `pass:[&#xA7;]` or `pass:[&lt;b&gt;]`
- **THEN** the page shows `§`, `§` or `<b>`

#### Scenario: A raw passthrough is read once

- **WHEN** a paragraph contains `+++&amp;#167;+++`, `+++\&#167;+++` or
  `+++&hellip;+++`
- **THEN** the page shows `&#167;`, `\§` or `&hellip;`

#### Scenario: A passthrough block

- **WHEN** a `++++` block holds `Z &#167; &lt; x`
- **THEN** the page shows `Z § < x`

#### Scenario: A tag in a raw passthrough is text

- **WHEN** a paragraph contains `+++<strong>s</strong>+++`
- **THEN** the page shows the tags as typed, and nothing in bold

## REMOVED Requirements

### Requirement: A reference in an attribution cannot be escaped

**Reason**: An escaped reference and a real one can be told apart once our own
renderer writes a typed `&` as `&amp;`, so the limit no longer exists.

**Migration**: None. An author who wrote `\&#167;` in an attribution and got `§`
removes the backslash.

## ADDED Requirements

### Requirement: A reference in an attribution or an attribute can be escaped

In an attribution or a citation title on a `--` line, or in single quotes in a
block attribute, a character reference that is escaped SHALL appear as written,
without the backslash, and so SHALL one inside `+…+`. Where an attribute is
printed by itself, a reference typed in it SHALL give its character, and one with
a backslash before it SHALL appear as written, without the backslash.

#### Scenario: A line under a quotation

- **WHEN** an attribution line is `-- Ann \&#167; B` or `-- Ann +&#167;+ B`
- **THEN** the page shows `Ann &#167; B`

#### Scenario: A raw passthrough

- **WHEN** it is `-- Ann +++&#167;+++ B`
- **THEN** the page shows `Ann § B`

#### Scenario: A block attribute without substitutions

- **WHEN** a quotation is declared `[quote,Ann \&#167; B]`
- **THEN** the page shows `Ann \§ B`, since nothing reads the backslash there

#### Scenario: Attributes printed by themselves

- **WHEN** `C &#167; \&#167; D` is the value of `toc-title`, `note-caption`,
  `appendix-caption` or `revremark`, or stands in an author's name
- **THEN** the page shows `C § &#167; D` there

#### Scenario: A reference that is not escaped

- **WHEN** the attribution line is `-- Ann &#167; & B`
- **THEN** the page shows `Ann § & B`

### Requirement: A run of marks is text

Three or more underscores in a row that touch no letter, digit or other
underscore, and five or more anywhere, SHALL appear as they were typed, every one
of them, and SHALL begin or end no formatting. The same SHALL hold for `*`, `#`,
backticks, `^` and `~`. It SHALL hold wherever body text is read, whatever else
stands in the same paragraph.

#### Scenario: A blank to fill in

- **WHEN** a paragraph is `w1 ______ w2`, or has any other number of underscores
  from three up
- **THEN** the page shows the same number between the two words

#### Scenario: Several blanks on a line

- **WHEN** a paragraph is `Name: ______, date: ____` or `(______) and ___`
- **THEN** the page shows it as typed, with nothing in italics

#### Scenario: Formatting is still read

- **WHEN** a paragraph is `w ______ _a_ and __b__ and *______* t`
- **THEN** `a` and `b` are in italics, the second run is bold, and both runs are
  whole

#### Scenario: A run that touches a letter

- **WHEN** a paragraph is `Signature______ a______b ______c`
- **THEN** the page shows it as typed

#### Scenario: A short run that touches a letter

- **WHEN** a paragraph is `___a___`
- **THEN** it is read as markup, and the page shows `a` in italics with one
  underscore on each side

#### Scenario: Other marks

- **WHEN** six of `*`, `#`, backtick, `^` or `~` stand between two words
- **THEN** the page shows all six

#### Scenario: One or two underscores

- **WHEN** a paragraph is `__ a __` or `w1 __ w2`
- **THEN** the first is `a` in italics and the second is shown as typed

#### Scenario: A run with an attribute list

- **WHEN** a paragraph contains `[.red]______`
- **THEN** the page shows six underscores
- **AND** the report names the role, which has nothing to apply to

### Requirement: A cross-reference in an attribution shows its target

Where a cross-reference in an attribution or a citation title has no text of its
own, the page SHALL show its target in square brackets, whether or not the
document has such a place, without a leading `#`. For a target that is another
document it SHALL show that document's name with the extension `.pdf`.

#### Scenario: A target that does not exist

- **WHEN** an attribution line is `-- <<bio>>` and nothing has the id `bio`
- **THEN** the page shows `[bio]`

#### Scenario: Text of its own

- **WHEN** it is `-- xref:bio[Her life]`
- **THEN** the page shows `Her life`

#### Scenario: Another document

- **WHEN** it is `-- xref:other.adoc[]`
- **THEN** the page shows `other.pdf`

### Requirement: Text between plus signs is as typed

Text between single plus signs SHALL appear as typed, references and marks
included and the plus signs left out, in a title line, a title set by `doctitle`,
a section title, a caption, a paragraph, a list item, a term and its description,
a quotation and an admonition, and inside a formatted span.

#### Scenario: A code

- **WHEN** `Ann +&#167;+ Bob` stands in each of these places
- **THEN** the page shows `Ann &#167; Bob`

#### Scenario: A mark

- **WHEN** `Ann +*b*+ and *c* Bob` stands in each of them
- **THEN** the page shows `Ann *b* and c Bob` with `c` in bold and `*b*` as typed

#### Scenario: A plus sign on its own

- **WHEN** a paragraph is `1 + 2 and C++`
- **THEN** the page shows it as typed

### Requirement: An attribute's value keeps its passthrough marks

A value that a document gives an attribute SHALL keep the plus signs, dollar signs
and `pass:[]` typed in it, unless the value as a whole is a `pass:[]`. Where the
attribute is used, they SHALL be text and SHALL NOT protect what is between them.

#### Scenario: Plus signs in a value

- **WHEN** a document sets `:v: Ann +&#167;+ Bob` and uses `{v}` in a paragraph, a
  list item or a block title
- **THEN** the page shows `Ann +§+ Bob`

#### Scenario: In a listing

- **WHEN** `{v}` stands in a listing with `subs=attributes`
- **THEN** the page shows `Ann +&#167;+ Bob`

#### Scenario: Marks in a value

- **WHEN** it sets `:w: A +*b*+ *c*` and uses `{w}`
- **THEN** the page shows `A +*b*+ *c*`, with nothing in bold

#### Scenario: A value that is a passthrough as a whole

- **WHEN** it sets `:s: pass:[&#167;]` and uses `{s}`
- **THEN** the page shows `§`

### Requirement: The document's title in text is printed as the title is

Where `{doctitle}` stands in text and holds the document's title, the page SHALL
show the title as it is printed at the top, with its formatting and with text
between plus signs as typed. In a verbatim block that replaces attributes it SHALL
show the title as typed.

#### Scenario: Bold in the title

- **WHEN** the title line is `= Guide to *bold* text` and a paragraph is
  `The title is {doctitle}.`
- **THEN** the page shows "The title is Guide to bold text." with "bold" in bold

#### Scenario: Other formatting

- **WHEN** the title has italics, code or a link
- **THEN** the paragraph shows them as the title does

#### Scenario: A title set by an attribute

- **WHEN** the header sets `:doctitle: Guide to *bold* text` instead
- **THEN** the paragraph is the same

#### Scenario: Text between plus signs

- **WHEN** the title line is `= Ann +&#167;+ Bob`
- **THEN** the paragraph shows `Ann &#167; Bob`

#### Scenario: In a listing

- **WHEN** a listing with `subs=attributes` holds `{doctitle}`
- **THEN** it shows `Guide to *bold* text`

#### Scenario: A value set in the body

- **WHEN** the body sets `:doctitle: Other` above the paragraph
- **THEN** the paragraph shows `Other`

### Requirement: The attribute title is not replaced in the body

The attribute `title`, when set in the header, SHALL give the document its title
and SHALL NOT be replaced in the body, where `{title}` SHALL appear as typed and be
reported as a missing attribute, unless the body sets it again.

#### Scenario: Set in the header

- **WHEN** the header sets `:title: Ann &#167; Bob` and a paragraph is `T: {title}`
- **THEN** the document's title is `Ann § Bob`
- **AND** the paragraph shows `T: {title}`, and the attribute is reported

#### Scenario: Set in the body

- **WHEN** the body sets `:title: W` above the paragraph
- **THEN** the paragraph shows `T: W`
