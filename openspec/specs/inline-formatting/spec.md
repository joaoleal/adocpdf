# inline-formatting Specification

## Purpose

Recognising the structure inside a run of AsciiDoc text — emphasis, strength,
monospace, typographic substitutions and the rest — and setting it on the page,
including what becomes of an inline construct the renderer cannot yet honour
and the guarantee that no inline content can turn into a rendering instruction.

## Requirements

### Requirement: Inline formatting is honoured

The system SHALL recognise the inline formatting the AsciiDoc language defines
for bold, italic, monospace, superscript, subscript and highlighted text, in
both their constrained and unconstrained forms, and SHALL set each in a manner
visually distinct from surrounding body text.

The delimiters themselves SHALL NOT appear in the output. Formatting SHALL
nest: a construct inside another SHALL carry both presentations.

This SHALL apply wherever inline text appears — in a paragraph, in a section
heading and in the document title alike.

#### Scenario: A bold word is set in bold

- **WHEN** a paragraph contains `A bold *word* here`
- **THEN** the rendered text reads `A bold word here`
- **AND** the asterisks do not appear in the output
- **AND** `word` is set in a heavier face than the text around it

#### Scenario: Formatting nests

- **WHEN** a paragraph contains text marked both bold and italic, one inside
  the other
- **THEN** the affected text carries both presentations

#### Scenario: Formatting inside a heading is honoured

- **WHEN** a section heading or the document title contains inline formatting
- **THEN** the heading renders with that formatting applied
- **AND** no markup of any kind appears in the heading text

#### Scenario: An unmatched delimiter stays literal

- **WHEN** a paragraph contains a formatting delimiter with no closing partner
- **THEN** the delimiter renders as an ordinary character
- **AND** the rest of the paragraph is unaffected

### Requirement: Typographic substitutions are applied

The system SHALL apply the character replacements the AsciiDoc language
defines: the copyright, registered and trademark signs; em dashes; ellipses;
single and double arrows; the typographic apostrophe; and curved quotation
marks.

An author SHALL be able to suppress any of them by escaping.

#### Scenario: Replacements reach the page as their typographic form

- **WHEN** a paragraph contains `(C) 2026 -- see p. 3 ... a -> b`
- **THEN** the rendered text contains `©`, an em dash, an ellipsis and `→`
- **AND** none of the source spellings remain

#### Scenario: Curved quotation marks are applied

- **WHEN** a paragraph quotes text using the curved-quote syntax
- **THEN** the rendered text carries opening and closing curved quotation marks

#### Scenario: An escaped replacement stays literal

- **WHEN** a paragraph contains a replacement sequence preceded by a backslash
- **THEN** the sequence renders exactly as written, without the backslash
- **AND** no substitution occurs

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

### Requirement: Hard line breaks are honoured

The system SHALL break a line where the author has asked for a break, both
through a trailing break marker on an individual line and through the
block-level option that makes every line in a block break.

A line ending without a break marker SHALL continue to be reflowed by the
layout engine. Where a paragraph's lines break SHALL be determined by the
measure the theme gives it, not by where the source file happened to wrap: two
documents whose paragraphs differ only in their source line endings SHALL
produce the same pages.

A paragraph SHALL be able to contain both kinds of line ending, and the two
SHALL be distinguishable on the page.

#### Scenario: A trailing break marker breaks the line

- **WHEN** a paragraph line ends with a hard line break marker
- **THEN** the following text starts on a new line
- **AND** the marker does not appear in the output

#### Scenario: An ordinary line wrap is unaffected

- **WHEN** a paragraph spans several source lines with no break markers
- **THEN** the text is set as one reflowed paragraph
- **AND** its lines end where the measure requires, not where the source wrapped

#### Scenario: Source wrapping does not reach the page

- **WHEN** the same paragraph is written once hard-wrapped over several source
  lines and once as a single long source line
- **THEN** both render identically

#### Scenario: A wider measure produces longer lines

- **WHEN** a paragraph written over several source lines is rendered under a
  theme whose page is wider
- **THEN** its lines grow to use the wider measure

#### Scenario: Both kinds of line ending in one paragraph

- **WHEN** a paragraph contains a hard line break and also wraps in the source
- **THEN** the text breaks at the hard break
- **AND** it does not break where the source merely wrapped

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

### Requirement: Inline content cannot alter rendering instructions

No inline content SHALL be able to introduce, terminate or alter a rendering
instruction, whatever channel it arrives through.

This SHALL hold for content that reaches the renderer without substitution —
passthrough content in particular — as well as for ordinary text. Content that
resembles the renderer's own internal encoding of inline structure SHALL be
treated as text, not as structure.

#### Scenario: Passthrough content cannot forge inline structure

- **WHEN** an inline passthrough contains text matching whatever encoding the
  renderer uses internally to represent inline structure
- **THEN** that text renders literally
- **AND** no formatting, page or typography change results from it

#### Scenario: Layout-control syntax inside formatting stays literal

- **WHEN** formatted inline text contains characters meaningful to the
  rendering layer's own markup syntax
- **THEN** those characters appear verbatim in the output
- **AND** the formatting is applied around them as it would be around ordinary
  letters

### Requirement: An unsupported inline construct is reported, and its text kept

Encountering an inline construct outside the supported set SHALL NOT abort the
render and SHALL NOT discard the text the construct carried.

The system SHALL render that text as ordinary inline text and SHALL report the
construct by name with its source location, in the same manner as an
unsupported block.

Where a construct's text is not carried inline — a footnote's body, for
instance, belongs to the document rather than to the point that references it —
the system SHALL render the marker the construct occupies in the text and SHALL
report it as skipped. The text SHALL NOT be silently discarded: it is
unreachable at this point, and the published support inventory SHALL record
which constructs this applies to and where they are scheduled to be honoured in
full.

#### Scenario: An inline macro renders its text and is reported

- **WHEN** a paragraph contains a link, a footnote, a cross-reference or an
  inline image
- **THEN** the render succeeds
- **AND** the text the construct carried appears on the page
- **AND** the report names the construct and its source location

#### Scenario: A construct whose text is not carried inline keeps its marker

- **WHEN** a paragraph contains a footnote
- **THEN** the render succeeds
- **AND** the point in the text where the footnote sits remains visible as a
  marker
- **AND** the report names the footnote and its source location
- **AND** the support inventory records that its body is not yet rendered, and
  when it will be

#### Scenario: No markup from an unsupported construct reaches the page

- **WHEN** a paragraph contains any inline macro the renderer does not support
- **THEN** no markup, tag or attribute from that construct appears in the
  rendered text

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

### Requirement: A passthrough naming its own substitutions keeps its text

A passthrough that names its own substitutions SHALL reach the page as the text
the author wrote inside it, and SHALL be reported as a skipped construct. Its
substitutions are not applied, and nothing they would produce SHALL reach the
page.

#### Scenario: A passthrough naming its own substitutions keeps its text

- **WHEN** a paragraph contains a passthrough macro carrying an explicit
  substitution list, as in `pass:q[*bold* <b>tag</b>]`
- **THEN** the text inside the brackets appears on the page exactly as written,
  delimiters included
- **AND** no markup, tag or attribute produced by applying that list appears
  on the page
- **AND** the report names the passthrough and its source location

#### Scenario: A plain passthrough is unaffected

- **WHEN** a paragraph contains a passthrough with no substitution list, as in
  `pass:[*x*]` or `+++*x*+++`
- **THEN** the text appears exactly as written
- **AND** nothing is reported as skipped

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

### Requirement: A character reference in an attribute's value is resolved

Where an attribute reference is replaced by a value holding a character
reference, the page SHALL show the character it names, exactly as if the
reference had been typed there. This SHALL hold for the attributes the language
predefines and for those a document defines, wherever body text is read.

The character SHALL be text. It SHALL NOT be read again as part of another
reference, and SHALL NOT create formatting, a construct or a rendering
instruction.

#### Scenario: A predefined attribute gives its character

- **WHEN** a paragraph contains `it{rsquo}s {cpp} at 20{deg}`
- **THEN** the page shows `it’s C++ at 20°`
- **AND** nothing is reported as skipped

#### Scenario: Every predefined character attribute

- **WHEN** a paragraph uses any of `blank`, `empty`, `sp`, `nbsp`, `zwsp`, `wj`,
  `apos`, `quot`, `lsquo`, `rsquo`, `ldquo`, `rdquo`, `deg`, `plus`, `brvbar`,
  `vbar`, `amp`, `lt`, `gt`, `startsb`, `endsb`, `caret`, `asterisk`, `tilde`,
  `backslash`, `backtick`, `two-colons`, `two-semicolons`, `cpp`, `cxx` and `pp`
- **THEN** the page shows the character or characters it stands for, and no
  reference

#### Scenario: An attribute the document defines

- **WHEN** a document sets `:co: &#167;` and uses `{co}`
- **THEN** the page shows `§`

#### Scenario: Everywhere body text is read

- **WHEN** `{co}` appears in the document title, a section heading, a block
  title, a list item, a description list's term or description, a quotation, an
  admonition, a link's text or a bold, italic or monospace span
- **THEN** the page shows `§` in each

#### Scenario: A value is resolved once

- **WHEN** a document sets `:x: &amp;#167;` and uses `{x}`
- **THEN** the page shows `&#167;`

#### Scenario: A resolved character creates no structure

- **WHEN** a document sets `:x: &#42;b&#42; &#60;i&#62; &#34;` and uses `{x}`
- **THEN** the page shows `*b* <i> "`
- **AND** no formatting, markup or rendering instruction results from it

#### Scenario: A value that names no character

- **WHEN** a document sets `:x: &hellip; &#xD800;` and uses `{x}`
- **THEN** the page shows `&hellip; &#xD800;`

### Requirement: A reference in an attribute's value can be kept literal

A character reference in the value of an attribute the document defines SHALL
stay as written where a backslash comes directly before it, and the backslash
SHALL NOT appear. It SHALL also stay as written in a block whose `subs` does not
apply the replacements substitution after attribute references. A predefined
attribute SHALL give its character in both cases, except in an indented
paragraph whose `subs` leaves replacements out.

#### Scenario: A backslash in the value

- **WHEN** a document sets `:x: \&#167;` and uses `{x}` in a paragraph
- **THEN** the page shows `&#167;`

#### Scenario: A block without replacements

- **WHEN** a listing with `subs=attributes` contains `{co}` and `{cpp}`, and the
  document sets `:co: &#167;`
- **THEN** the page shows `&#167;` and `C++`

#### Scenario: An indented paragraph without replacements

- **WHEN** a paragraph that is literal because it is indented has
  `subs=attributes` and contains `{co}` and `{cpp}`
- **THEN** both references appear as they are in the values

#### Scenario: A block that adds replacements

- **WHEN** a listing with `subs="attributes,replacements"` or `subs=normal`
  contains `{co}`
- **THEN** the page shows `§`

#### Scenario: Text in which attributes are not replaced

- **WHEN** `{nbsp}` or `&#167;` appears in an ordinary listing or literal block,
  or `{nbsp}` appears in an inline passthrough
- **THEN** the page shows it as written

### Requirement: Text a construct carries has its references resolved

Where an inline construct outside the supported set leaves its text on the page,
a character reference in that text SHALL appear as the character it names, and a
bare ampersand as an ampersand.

#### Scenario: An image's alternative text

- **WHEN** a paragraph contains `image:x.png[A & B &#167; {nbsp}C]`
- **THEN** the page shows `A & B §` followed by a no-break space and `C`

#### Scenario: Buttons, keys and menus

- **WHEN** a document with `:experimental:` contains `btn:[A & B]` or
  `kbd:[&#167;]`
- **THEN** the page shows `A & B` or `§`

### Requirement: A no-break space is kept

A no-break space, however it is written, SHALL keep the words beside it on one
line. It SHALL NOT be discarded or turned into an ordinary space where the
source wraps beside it or where the text ends.

#### Scenario: Words joined by a no-break space stay together

- **WHEN** two words joined by `{nbsp}` do not both fit at the end of a line
- **THEN** both are set on the next line
- **AND** the same two words joined by an ordinary space are divided there

#### Scenario: A no-break space beside a wrapped line

- **WHEN** a paragraph's source line ends in `{nbsp}` and the paragraph
  continues on the next line
- **THEN** the no-break space is still in the text

### Requirement: Middle dots side by side keep their width

The system SHALL give each middle dot (U+00B7) its full width, whatever is
next to it.

#### Scenario: Five dots

- **WHEN** a paragraph in Helvetica has `a·····b`
- **THEN** the five dots are as wide as five times one dot, as in Asciidoctor
  PDF

#### Scenario: Nothing else moves

- **WHEN** a paragraph has one middle dot between words
- **THEN** it is set exactly as before

### Requirement: Copied text of a highlight is the text

The system SHALL keep what holds a highlighted word to its neighbours out of
the text a reader copies, and keep the lines where they break.

#### Scenario: A highlighted word before a full stop

- **WHEN** a paragraph has `#word#.`
- **THEN** the copied text reads `word.`, with no U+2060

#### Scenario: Still held together

- **WHEN** a highlighted word is followed by a full stop at the end of a line
- **THEN** the full stop stays on the line of the word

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
