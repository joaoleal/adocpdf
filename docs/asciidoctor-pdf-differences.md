# Differences from Asciidoctor PDF

This renderer follows Asciidoctor PDF: the same source should give the same
pages. This file is the **only** list of where it does not, for constructs it
renders. What it does not render yet is in
[`asciidoc-support.md`](asciidoc-support.md).

Compared with **Asciidoctor PDF 2.3.24** and its default theme. Every example
was rendered in both programs. The comparison is of pages, not of messages:
ours reports each construct it does not honour, and Asciidoctor PDF is silent
about most of what it ignores.

| Section | What is in it |
|---|---|
| [Kept on purpose](#kept-on-purpose) | Differences the user has approved, and nothing else. Each names the test that pins it, or says that there is none. |
| [Open problems](#open-problems) | Defects and missing work. **None of these is accepted.** |
| [Not decided yet](#not-decided-yet) | Differences the user has not been asked about. None at present. |

A change that adds, removes or alters a difference updates this file. Only the
user can move one to the first section.

## Kept on purpose

### A number under an unnumbered section has no empty half

```asciidoc
= T

== Plain

:sectnums:

=== Inner

a
```

- **Asciidoctor PDF:** `.1. Inner`
- **Ours:** `1. Inner`
- **Why:** a number whose first half is missing looks like a mistake. The same
  holds directly under a part that has no number.
- **Approved:** 2026-12-17. **Test:**
  `a_number_under_an_unnumbered_section_begins_at_itself`

### A subsection of a nested appendix begins with the appendix's letter

```asciidoc
= T
:sectnums:

== One

[appendix]
=== Extra

==== Detail

a
```

- **Asciidoctor PDF:** `1.A.1. Detail`
- **Ours:** `A.1. Detail`
- **Why:** the appendix is called "Appendix A". Letters run through the whole
  document, so no other section has that number.
- **Approved:** 2026-12-17. **Test:**
  `an_appendix_may_sit_deeper_than_the_first_level`

### A book's `[sect1]` chapter counts with the other chapters

```asciidoc
= T
:doctype: book
:sectnums:

== One

a

[sect1]
== Two

b
```

- **Asciidoctor PDF:** `Chapter 1. One`, `Chapter 1. Two`
- **Ours:** `Chapter 1. One`, `Chapter 2. Two`
- **Why:** two chapters with one number cannot be told apart.
- **Approved:** 2026-12-17. **Test:**
  `a_chapter_declared_by_its_level_counts_with_the_others`

### Appendices inside one another are lettered in reading order

```asciidoc
= T

[appendix]
== Outer

a

[appendix]
=== Inner

b
```

- **Asciidoctor PDF:** `Appendix B: Outer` over `Appendix A: Inner`
- **Ours:** `Appendix A: Outer` over `Appendix B: Inner`
- **Why:** B before A looks like a mistake.
- **Approved:** 2026-12-17. **Test:**
  `an_appendix_inside_another_is_lettered_after_it`

### A list divided after a page break keeps its levels

```asciidoc
* a
** b
+
<<<

.Title
** c
* d
```

- **Asciidoctor PDF:** `c` begins a list at the top, and `d` is inside `c`
- **Ours:** `c` is inside `a`, under the title, and `d` is beside `a`
- **Why:** the reference reverses the levels the author wrote.
- **Approved:** 2026-12-17. **Test:**
  `a_list_divided_after_a_page_break_keeps_the_levels_it_was_written_with`

### A title divided inside bold text prints no tags

```asciidoc
= A *B: C* D
:title-page:

a
```

- **Asciidoctor PDF:** `A <strong>B` over `C</strong> D`
- **Ours:** "A **B**" over "**C** D"
- **Why:** the reference prints raw tags.
- **Approved:** 2026-12-17. **Test:**
  `a_title_divided_inside_bold_text_prints_no_tags`

### Contents inside a block of a book are drawn in the block

```asciidoc
= Title
:doctype: book
:toc: macro

== One

====
Above.

toc::[]

Below.
====
```

- **Asciidoctor PDF:** the contents have no box, and there is a page with only
  an empty box. The document has 6 pages
- **Ours:** the contents stand in the block's box, between its two texts. The
  document has 4 pages
- **Why:** the reference loses the box and adds an empty page.
- **Approved:** 2026-12-17. **Test:**
  `the_contents_inside_a_block_is_in_its_box_and_leaves_no_empty_one`

### The title of a callout list is printed

```asciidoc
----
a # <1>
b # <2>
----
.Notes
<1> first
<2> second
```

- **Asciidoctor PDF:** only the two explanations
- **Ours:** `Notes`, then the two explanations
- **Why:** the reference loses a title the author wrote. (That the numbers look
  different is an [open problem](#open-problems).)
- **Approved:** 2026-12-17. **Test:** `a_callout_list_keeps_its_title`

### A comment after an empty term takes no text with it

```asciidoc
a::


////
Aside.
////
* b

c
```

- **Asciidoctor PDF:** only `a`
- **Ours:** `a`, a list with `b`, and `c`
- **Why:** the reference loses the rest of the document.
- **Approved:** 2026-12-17. **Test:**
  `a_comment_after_a_term_and_two_blank_lines_takes_no_text_with_it`

### A comment after an empty term and a `+` is left out whole

```asciidoc
* Tools
Hammer::

+
////
Check the price.

Ask Ann.
////

End.
```

- **Asciidoctor PDF:** `Tools`, `Hammer`, `Ask Ann.` and `End.`
- **Ours:** `Tools`, `Hammer` and `End.`
- **Why:** the reference prints text from inside the comment, from its first
  blank line on. A comment is not meant to be read.
- **Approved:** 2026-12-17. **Test:** none yet.

### A heading underlined on a second line is no heading

```asciidoc
Section One
-----------

Text.
```

- **Asciidoctor PDF:** the heading `Section One`, then `Text.`
- **Ours:** `Section One` as plain text, then `Text.` as code
- **Why:** the parser does not know this older way to write a heading. The
  first line is text, and the underline begins a code block, which goes on to
  the next line of the same dashes or to the end of the document. **Nothing is
  reported.** An underline of `=` or `+` begins another kind of block in the same
  way, and one of `~` or `^` is printed as text.
- **What to write:** `== Section One`, which is a heading in both.
- **Approved:** 2026-12-17. **Test:** none yet.

### A title above a section heading is left out

```asciidoc
.Title
== Section

Text.
```

- **Asciidoctor PDF:** the heading `Section`, then `Title` above `Text.`
- **Ours:** the heading `Section`, then `Text.`, and the report says `title
  "Title"`, with its line
- **Why:** a section has no title of this kind, and the reference gives it to a
  block that the author did not write it above.
- **To do:** a report that says what is wrong and what to write.
- **Approved:** 2026-12-17. **Test:**
  `a_report_names_the_line_that_asks_for_it`

### At most eight lists are held in place inside one another

```asciidoc
* w1
+
 lit1
[square]
* w2
+
 lit2
[square]
...
* w9
+
 lit9
[square]
* w10
```

- **Asciidoctor PDF:** `w10` is in a list inside `w9`
- **Ours:** `w10` is beside `w9`, and the report says `block inside too many
  lists to be set where it belongs`, with its line
- **Why:** each such list needs two or three blocks of the parser, which allows
  32 inside one another. No text is lost.
- **Approved:** 2026-12-17. **Test:**
  `a_tenth_list_held_in_place_is_set_beside_the_ninth_and_reported`

The dots stand for items 3 to 8, written the same way. The limit is only for
lists that Asciidoctor puts somewhere other than the parser does, as after an
indented paragraph. Plain nested lists go to the limit of 32 blocks, which is
approved too: a list beyond it is set at the deepest place there is and
reported (`what_is_too_deep_to_be_set_in_place_is_set_and_reported`). No PDF
comes of it today, because the engine stops first: see [open
problems](#open-problems).

### The date of the document is the day of the render

```asciidoc
{docdate}, {docyear}
```

- **Asciidoctor PDF:** `2020-05-05, 2020` for a file last changed on that day
- **Ours:** `2026-12-17, 2026`, the day of the render, or the one given with
  `--date`
- **Why:** the same input must always give the same PDF, and when a file was
  changed is not part of its text. The same holds for `{doctime}` and
  `{docdatetime}`, whose time is always `00:00:00 UTC`.
- **Approved:** 2026-12-17. **Test:**
  `the_date_of_the_document_is_the_one_given_for_the_render`

### Lines are broken by looking at the whole paragraph

```asciidoc
The quick brown fox jumps over the lazy dog while extraordinarily incomprehensible counterrevolutionaries deliberate unconstitutionally over institutionalization in a room with no windows and one door.
```

- **Asciidoctor PDF:** the second line ends with `in a room with no`
- **Ours:** the second line ends with `in a room`
- **Why:** the reference fills each line in turn. Choosing all breaks of a
  paragraph together gives more even text. Lines, and so pages, can end
  elsewhere.
- **Approved:** 2026-12-17. **Test:**
  `optimal_breaking_actually_changes_where_the_lines_break`,
  `the_emitter_asks_for_optimal_line_breaking`

### `:title-page: false` in a book

```asciidoc
= Title
:doctype: book
:title-page: false

== One

a
```

- **Asciidoctor PDF:** a title page
- **Ours:** none, and no title
- **Why:** there is no other way yet to leave the title page out, which
  Asciidoctor PDF does with a key of its theme.
- **Approved:** 2026-12-17. **Test:**
  `a_book_told_to_have_no_title_page_shows_no_header`,
  `each_attribute_makes_its_setting`

### `:title-page!:` in a book is reported

```asciidoc
= Title
:doctype: book
:title-page!:

== One

a
```

- **Asciidoctor PDF:** a title page, and no message
- **Ours:** the same page, and a report that the entry did nothing
- **Why:** the pages are the same, and the author learns that the entry has no
  effect.
- **Approved:** 2026-12-17. **Test:**
  `a_book_that_unsets_its_title_page_is_told_it_still_has_one`

### Settings of the theme can be attributes

```asciidoc
= Title
Ann Author; Bob Writer
:title-page:
:title-page-authors-delimiter: &#32;and&#32;

a
```

- **Asciidoctor PDF:** `Ann Author, Bob Writer`: these are only keys of a theme
  file
- **Ours:** `Ann Author and Bob Writer`
- **Why:** a document can be set up without a theme file. It holds for all the
  [settings of the
  document](asciidoc-support.md#settings-of-the-whole-document) but
  `title-page`, `nofooter`, `pagenums` and `notitle`. Two spellings are ours:
  `\{author}` in a template, and `&#32;` for a space at an end.
- **Approved:** 2026-12-17. **Test:**
  `a_document_chooses_what_its_title_page_says`,
  `each_attribute_makes_its_setting`

### An attribute in an attribution

```asciidoc
:co: &#167;

[quote, Ann {co}]
a
```

- **Asciidoctor PDF:** `Ann &#167;`
- **Ours:** `Ann §`
- **Why:** the author asked for the character, not for its code.
- **Approved:** 2026-12-17. **Test:**
  `an_attribute_in_an_attribution_prints_the_character_it_names`

### `{cxx}` is known

```asciidoc
{cxx}
```

- **Asciidoctor PDF:** `{cxx}`
- **Ours:** `C++`
- **Why:** the documentation of the language defines it, and the released
  Asciidoctor does not know it yet.
- **Approved:** 2026-12-17. **Test:**
  `a_predefined_attribute_gives_the_character_it_stands_for`

### An entry that escapes a reference inside `pass:[]`

```asciidoc
:x: pass:[\&#167;]

{x}
```

- **Asciidoctor PDF:** `\§`
- **Ours:** `&#167;`
- **Why:** the reference prints the backslash, which is only there to escape.
- **Approved:** 2026-12-17. **Test:**
  `an_escape_inside_a_passthrough_in_an_entry_is_not_printed`

### `:doctype: inline`

```asciidoc
= T
:doctype: inline

a

b
```

- **Asciidoctor PDF:** no PDF: it ends with an error
- **Ours:** an article, and a report
- **Why:** a PDF and a report are of more use than an error.
- **Approved:** 2026-12-17. **Test:**
  `any_other_doctype_is_an_article_and_reported`

### A block's title at the foot of a page goes with its block

```asciidoc
.The title
----
first row
----
```

placed so that the title is the last line a page has room for.

- **Asciidoctor PDF:** the title at the foot of one page, the block at the top
  of the next
- **Ours:** the title at the top of the next page, above its block
- **Why:** a title is read with what it names; alone at a page's foot it names
  nothing.
- **Approved:** 2026-12-17. **Test:**
  `a_block_title_at_the_foot_of_a_page_goes_to_the_next_with_its_block`

### No single line of a paragraph is alone on a page

A paragraph of several lines that a page divides after its first line, or
before its last.

- **Asciidoctor PDF:** the one line alone, at the foot of one page or the top
  of the next
- **Ours:** at least two lines on each side, or the paragraph moved whole
- **Why:** a line alone at the edge of a page is hard to read on from, and the
  layout engine avoids it at no other cost.
- **Approved:** 2026-12-17. **Test:** `widow_and_orphan_avoidance_is_emitted`

### Larger or smaller text in a line leaves the lines evenly apart

```asciidoc
Words and words [.big]#bigger words# and more words, over several lines.
```

- **Asciidoctor PDF:** the line with the larger text is further from the one
  above it
- **Ours:** every line as far from the next as in plain text
- **Why:** even lines are what the text around has, and the larger words still
  fit between them.
- **Approved:** 2026-12-17. **Test:**
  `larger_text_in_a_line_leaves_the_lines_evenly_apart`

### The dots of a contents entry

```asciidoc
= T
:toc:

== A section
```

- **Asciidoctor PDF:** the dots between the title and the page number begin
  where it puts them
- **Ours:** they can begin up to a point away, and be one fewer
- **Why:** the layout engine places a row of dots by its own measure; the page
  number and the title are where the reference puts them.
- **Approved:** 2026-12-17. **Test:** none

### A box in a box, divided by a page

```asciidoc
====
****
Inside, over a page's end.
****
====
```

- **Asciidoctor PDF:** at the page's end, the inner box's dashed edge is drawn
  over the outer one's
- **Ours:** the outer box's dashes are drawn over the inner one's
- **Why:** both mark that the boxes go on; which is above the other shows only
  where the two edges meet.
- **Approved:** 2026-12-17. **Test:** none

## Open problems

None of these is an accepted difference. Each is to be fixed, here or in the
parser.

### Counted too often by the parser

Tracked in [#55](https://github.com/joaoleal/adocpdf/issues/55), and upstream
in
[asciidoc-parser#1497](https://github.com/asciidoc-rs/asciidoc-parser/issues/1497).
The parser evaluates some text of a list more than once.

| Source | Asciidoctor PDF | Ours |
|---|---|---|
| `a {counter:n}:: b {counter:n}` | `a 1`, `b 2` | `a 2`, `b 3` |
| `* a`, `+`, `.T {counter:n}`, `b {counter:n}` | `T 1`, `b 2` | `T 2`, `b 3` |
| `* a`, blank line, `[#id-{counter:n}]`, `b {counter:n}` | `b 1` | `b 3` |
| `* a`, `+`, `.T footnote:[one]`, `b footnote:[two]` | `T [1]`, `b [2]` | `T [2]`, `b [3]` |

A counter in the term of a description list is always affected. In a block
title or a block's attribute list, a counter or a footnote is affected only if
the block is inside a list or right after one. Footnotes in terms are right.

### Memory with many attributes

Tracked upstream in
[asciidoc-parser#1463](https://github.com/asciidoc-rs/asciidoc-parser/issues/1463);
there is no issue of ours. The memory grows with the number of attributes times
the number of attribute entries in the body that follow a paragraph. 2000 such
entries take about 400 MB. Entries in the header, or one after another, cost
little. A document with conditionals is parsed more than once, one after
another, and can need more for the first.

### Deeply nested documents

No issue yet. A document with 32 blocks or lists inside one another gives no
PDF but an error, `maximum show rule depth exceeded`, which is a limit of the
typesetting engine. Checklists reach it by 16, and horizontal lists with a
block in each item by 12. The content of a *delimited* block beyond 32 is left
out and reported. Asciidoctor PDF fails as well, from 24 nested examples and
from 28 nested bulleted lists.

### Styles of paragraphs

No issue yet. `[example]` and `[sidebar]` over a paragraph give a box in
Asciidoctor PDF, and `[pass]` keeps its lines. Here the text is set as an
ordinary paragraph and the style is reported.

### The look of the page

Planned in six OpenSpec changes on the branch
`feat/themes-and-asciidoctor-styling`. They bring the default look, theme files
and the missing content of lists and captions.

| Change | What it corrects |
|---|---|
| `fix-callouts-and-list-markers` | callouts print as plain digits, and their list has bullets; numerals and bullets do not change with depth; numeral styles, negative and reversed counts; `[ordered]` and `[unordered]` description lists; text that runs off the page; a verse line that begins with formatting is joined to the one before, and indents and tabs of a verse are lost |
| `fix-captions-titles-and-outline` | captions and their numbers; the lead paragraph of a preamble; formatting in the titles of the preface and the contents; the outline's title, depth and open entries; how the PDF opens |
| `load-theme-files` | theme files, an author's fonts, the attributes that choose a theme |
| `match-default-page-and-text` | typeface, colours and spacing; the title page; the footer's rule; the abstract, the lead paragraph, captions, contents and inline code; four page attributes |
| `match-default-blocks` | admonitions, description lists, quotations, verses, code, examples, sidebars, lists and thematic breaks; `%autofit` |
| `theme-running-content` | what headers and footers say; `noheader`, `pdf-folio-placement`; columns, side margins, indented sections, breaks before parts and chapters |

### The local time is always midnight

```asciidoc
{localdate} {localtime}
```

- **Asciidoctor PDF:** the day and the time of the clock, as in `2026-12-17
  18:28:32 UTC`
- **Ours:** the date of the render or of `--date`, and `00:00:00 UTC`
- **To do:** print the real time of the render, with options to give another
  date and time. Planned in the change `render-date-and-time`.

### Text that is to be matched

Planned in the change `match-remaining-text-differences`, which follows this one.

#### A reference an entry takes from another attribute or from `pass:[]`, in code

```asciidoc
:d: {deg}
:s: pass:[&#167;]

[subs=attributes]
----
{d} {s}
----
```

- **Asciidoctor PDF:** `° §`
- **Ours:** `&#176; &#167;`
- **To do:** match Asciidoctor PDF. The parser does not say how a value was
  made, so it needs a change there first.

#### A predefined character in an indented paragraph with `subs=attributes`

```asciidoc
[subs=attributes]
 20{deg}
```

- **Asciidoctor PDF:** `20°`
- **Ours:** `20&#176;`
- **To do:** match Asciidoctor PDF. Between `----` both print `20°`.

#### An escaped named reference in an entry

```asciidoc
:x: \&hellip;

{x}
```

- **Asciidoctor PDF:** `&hellip;`
- **Ours:** `\&hellip;`
- **To do:** match Asciidoctor PDF.

#### An escaped reference in the attribution of a quoted paragraph

```asciidoc
"a"
-- Ann \&#167; B
```

- **Asciidoctor PDF:** `Ann &#167; B`
- **Ours:** `Ann § B`
- **To do:** match Asciidoctor PDF.

#### `&nbsp;` in an attribution

```asciidoc
[quote, Ann&nbsp;B]
a
```

- **Asciidoctor PDF:** `Ann B`, with a space that does not break
- **Ours:** `Ann&nbsp;B`
- **To do:** match Asciidoctor PDF.

#### A comma or a link in the attribution of a quoted paragraph

```asciidoc
"a"
-- https://e.com[Ann, PhD], Book
```

- **Asciidoctor PDF:** `Ann, PhD, Book`. And `-- Acme,Inc` is one name,
  `Acme,Inc`
- **Ours:** `https://e.com[Ann, PhD], Book`, and `Acme, Inc`
- **To do:** match Asciidoctor PDF. The parser divides the line too early.

#### A cross-reference to nothing in an attribution

```asciidoc
"a"
-- <<bio>>
```

- **Asciidoctor PDF:** `[bio]`
- **Ours:** `bio`
- **To do:** match Asciidoctor PDF.

#### `subs` on an admonition paragraph

```asciidoc
[subs=none]
NOTE: {cpp}
```

- **Asciidoctor PDF:** `{cpp}`
- **Ours:** `C++`
- **To do:** match Asciidoctor PDF. The parser ignores `subs` there.

#### An escaped directive right after a declaration that ends a description list

```asciidoc
a:: b
[[id]]
\ifdef::x[]
```

- **Asciidoctor PDF:** `\ifdef::x[]`, with the backslash
- **Ours:** `ifdef::x[]`
- **To do:** match Asciidoctor PDF, and print the backslash. After `[comment]`
  it prints `comment] \ifdef::x[]`, where ours leaves the comment out.

#### Six underscores in text

```asciidoc
w1 ______ w2
```

- **Asciidoctor PDF:** `w1 w2`
- **Ours:** `w1 __ w2`
- **To do:** print all six, `w1 ______ w2`. Both programs are wrong here.

#### An escaped reference in a title set with `:doctitle:`

```asciidoc
:doctitle: Ann \&#167; Bob

a
```

- **Asciidoctor PDF:** `Ann &amp;#167; Bob`
- **Ours:** `Ann \§ Bob`
- **To do:** print `Ann &#167; Bob`. Both programs are wrong here.

## Not decided yet

Nothing is waiting for a decision.
