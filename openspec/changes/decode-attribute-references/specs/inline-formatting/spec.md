# Spec Delta

## ADDED Requirements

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
