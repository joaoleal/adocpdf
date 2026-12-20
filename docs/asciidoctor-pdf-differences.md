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
| [Not decided yet](#not-decided-yet) | Differences waiting for the user's decision. None at present. |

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

### The first and last lines of a paragraph that mixes faces

```asciidoc
A plain line before.

`only code here`

Words and words [.big]#bigger words# and more words, over several lines.
```

- **Asciidoctor PDF:** the first baseline is below the paragraph's top by
  the tallest ascender on the first line, and the paragraph ends at the
  deepest descender on its last line
- **Ours:** every line after the first is where the reference puts it, but
  the first line's top and the last line's bottom follow the deepest
  descent anywhere in the paragraph, and the first line's top takes the
  line gap of its tallest face as well. Under the default theme a paragraph
  of nothing but code is 0.95 points further from the one above, and `big`
  text moves the paragraph's top or the next paragraph by 0.61 points, up
  or down. Under the base theme a paragraph of nothing but code is 0.45
  points further from the one above, `big` text moves the top or the next
  paragraph by about 0.5 points, and a first line with bold Helvetica on it
  is 0.40 points lower, bold reaching higher with its line gap; its second
  and later lines are not moved (approved separately on 2026-12-19). A
  paragraph in the face of the text around it, and inline code within a
  line of prose under the default theme, are not moved.
- **Why:** placing those two edges exactly needs a second pass of layout.
  The user chose one pass: "We don't need to follow prawn". The
  measurements are in design D3 of `fill-and-space-lines-as-the-reference-does`.
- **Approved:** 2026-12-19. **Test:**
  `a_paragraph_of_nothing_but_code_is_a_little_further_from_the_one_above_than_the_reference_puts_it`,
  `the_paragraph_after_larger_text_starts_a_little_lower_than_the_reference_puts_it`,
  `a_paragraph_with_larger_text_on_its_last_line_starts_a_little_higher_than_the_reference_puts_it`
  `base_theme_first_lines_are_as_far_down_as_the_specification_puts_them`,
  and the `stand-ins` document of
  `everything_on_the_page_is_where_the_reference_has_it`, which asserts the
  0.40 points exactly

### A word too wide for its line is divided between whole characters

```asciidoc
किकिकिकि…किकि and more.
```

- **Asciidoctor PDF:** divides a word wider than its line, here two
  hundred `कि`, between code points, in a paragraph and on the first line
  of an abstract alike. So it can cut a character made of several in two:
  a Devanagari `कि`, Thai with a vowel sign, a family emoji joined by
  zero-width joiners, or a flag. An accent written as a separate code
  point is not cut in practice, because it has no width.
- **Ours:** divides it only between characters, so each one is drawn and
  copied whole. Typst alone would not divide the word at all and would
  let it run past the margin.
- **Why:** a character cut in two prints as two broken pieces. The user
  chose to keep each one whole after seeing the three side by side, and
  then chose the same rule for paragraphs as the most correct.
- **Approved:** 2026-12-20. **Test:**
  `a_wide_word_is_divided_into_whole_characters_and_never_inside_one`,
  `a_word_wider_than_the_page_is_divided_only_between_whole_characters`,
  `a_word_in_a_paragraph_is_divided_only_between_whole_characters`

### A family emoji no font has is five boxes

```asciidoc
👨‍👩‍👧
```

- **Asciidoctor PDF:** under the default theme, which has no emoji, draws
  three empty boxes, one for each person. The font has the zero-width
  joiners between them and draws them at no width.
- **Ours:** draws five boxes, the joiners as boxes too, 10.5 points wider
  at the size of body text. The layout engine draws a box for every code
  point of a character it cannot set. One emoji, a flag and Devanagari are
  the same in both, and with `default-with-font-fallbacks` both draw the
  emoji itself.
- **Why:** drawing three would mean taking the joiners out of the
  character, which the rule above forbids.
- **Approved:** 2026-12-20. **Test:**
  `a_word_of_characters_no_typeface_has_is_divided_inside_the_margin`,
  which counts the five boxes when it divides the word

### A first line in capitals that a word does not fit

```yaml
abstract:
  first-line-text-transform: uppercase
```

```asciidoc
[abstract]
--
Short aaaa…aaaa and more.
--
```

- **Asciidoctor PDF:** writes a broken page. When a word of the first
  line of an abstract is wider than the line in the case the theme gives
  that line, here sixty `a` as capitals, it writes `Inf Tw` into the page.
  A PDF reader reports the error and shows nothing past the title. The
  same happens with `capitalize`, and whether the word is the first one or
  a later one. Without the transform, or with words that fit, it works.
- **Ours:** measures the words in the case the first line sets them in.
  The first line ends before a word too wide for it, so here it is
  `SHORT`, and the rest follows in the case of the text around it. A first
  word too wide for the line is divided between whole characters, as
  above.
- **Why:** there is no working page to match. The user chose the result a
  first line in capitals should have.
- **Approved:** 2026-12-20. **Test:**
  `a_word_too_wide_only_in_capitals_starts_a_line_of_its_own_after_the_first_word`,
  `a_first_word_too_wide_only_in_capitals_is_divided_inside_the_margin`

### A divided first word is capitalized once

```yaml
abstract:
  first-line-text-transform: capitalize
```

```asciidoc
[abstract]
--
aaaa…aaaa
--
```

- **Asciidoctor PDF:** writes a broken page, as in the entry above.
- **Ours:** divides the word, here ninety `a`, and capitalizes it once, as
  a whole: `Aaaa…` on the first line, and the rest in small letters.
  Capitalizing each piece would print a capital for every character.
- **Why:** as above. The user chose that the word stays one word when it
  is divided.
- **Approved:** 2026-12-20. **Test:** `a_divided_first_word_is_capitalized_once`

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

### An admonition four deep has its label above its text

```asciidoc
[NOTE]
====
Level 1.

[NOTE]
=====
Level 2.

[NOTE]
======
Level 3.

[NOTE]
=======
Level 4.
=======
======
=====
====
```

- **Asciidoctor PDF:** keeps the label in its column beside the text at
  every level it can set. Past six levels on A4 it stops with
  `Prawn::Errors::CannotFit` and writes no PDF
- **Ours:** the outer three admonitions have the label column. From the
  fourth in, the label is a line above the text, and the text is as wide
  as the box. Ours renders at any depth
- **Why:** the engine lays out nothing more than 64 elements deep, and the
  emitter keeps a budget of 30 for boxes inside one another
  (`DEEPEST` in `crates/adocpdf-typst/src/boxes.rs`). A box takes 5 and a
  label column 4 more, so a fourth labelled admonition does not fit in it
- **Approved:** 2026-12-19. **Test:**
  `the_fourth_admonition_inside_one_another_has_its_label_above_its_text`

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

### A theme value that means nothing keeps the one inherited

```yaml
extends: default
base:
  font-size: abc
```

- **Asciidoctor PDF:** says nothing, and the body text is gone: the page has
  the title and no more. A variable that does not exist, `font-size: $nope`,
  does the same, with a warning that names it.
- **Ours:** the key is reported with its file and line, and the text is set at
  the size the theme it extends gives it: here the default theme, 10.5 points
- **Why:** a mistake in a theme should be found, not printed as an empty page.
- **Approved:** 2026-12-17. **Test:**
  `a_value_that_means_nothing_is_named_and_the_theme_keeps_its_own`,
  `a_value_that_means_nothing_keeps_the_one_the_parent_theme_gave`,
  `what_an_author_s_theme_asks_for_in_vain_is_reported_with_its_place`

### A language the reference does not know

```yaml
extends: default
base:
  hyphens: en-GB
```

- **Asciidoctor PDF:** stops with `cannot load such file --
  text/hyphen/language/en_gb` and writes no PDF. So do `pt_BR` and `xx`, and
  `hyphens: true` in a document with `:lang: xx`.
- **Ours:** the key is reported with its file and line, the value inherited
  is kept, which in the default theme divides no word, and the PDF is
  written
- **Why:** as for any other value that means nothing: a mistake in a theme
  should be reported, and the rest of the document still printed.
- **Approved:** 2026-12-19. **Test:**
  `a_language_the_reference_does_not_know_is_reported_and_the_pdf_written`,
  `a_language_the_reference_does_not_know_is_reported_and_the_inherited_kept`,
  `the_document_s_language_the_reference_does_not_know_is_reported_and_the_pdf_written`

### Six languages are not divided

```yaml
extends: default
base:
  hyphens: id
```

- **Asciidoctor PDF:** divides words in `eu`, `ga`, `hsb`, `ia`, `id` and
  `ms`
- **Ours:** divides no word in them, and reports it once
- **Why:** the layout engine has no rules for dividing words in these six.
- **Approved:** 2026-12-19. **Test:**
  `a_language_whose_words_are_not_divided_here_is_reported_once`,
  `a_language_the_engine_cannot_divide_is_accepted_and_reported_once`

### Helvetica, Times and Courier are embedded stand-ins

```yaml
extends: default
base:
  font-family: Helvetica
```

- **Asciidoctor PDF:** names Helvetica in the PDF without embedding it, and the
  reader supplies it
- **Ours:** embeds `AdocpdfSans`, the whole of Liberation Sans with
  Helvetica's width for every character of Windows-1252, Adobe's kerning and
  no other, and Adobe's height of a line; Times and Courier the same, from
  Liberation Serif and Mono. Text stands and breaks where the reference has
  it. The shapes of the letters are Liberation's. Where the reference prints
  `¬` for a character outside Windows-1252, Greek and Cyrillic included, ours
  prints the character, from the stand-in where Liberation has it.
- **Why:** the layout engine sets only text whose font it holds. Liberation is
  free to ship; the fonts it stands in for are not. The user does not want
  partial fonts shipped.
- **Approved:** 2026-12-17; whole fonts 2026-12-19. **Test:**
  `helvetica_needs_no_catalog_and_is_set_in_its_stand_in`,
  `each_character_is_exactly_as_wide_as_adobe_says`,
  `each_character_is_as_wide_as_adobe_says_once_shaped`,
  `only_adobes_pairs_are_kerned`,
  `greek_and_cyrillic_in_helvetica_are_set_in_its_stand_in`, and the document
  `stand-ins` of `everything_on_the_page_is_where_the_reference_has_it`

### A pair the reference does not kern

```asciidoc
it’s “A” Ạ
```

- **Asciidoctor PDF:** Noto Serif and Noto Sans split their kerning in two
  subtables, and Prawn reads only the first. The pairs of the second are
  not kerned: the curly quotes before a letter, Vietnamese and extended
  Cyrillic. `’s` is set as wide as `’` and `s` apart.
- **Ours:** both subtables are kerned, as the font says: `’s` by −102 of
  2,048 units, about 0.52 points narrower at 10.5 points; `“A` and `‘A` by
  −143. A line with such pairs is shorter than the reference's, and a line
  the reference fills to within about half a point can keep a word that
  the reference moves down. Every other pair is kerned as the reference
  kerns it.
- **Why:** the font's kerning is better than the reference losing it. The
  user: "do the approach that is better (does not need to match asciidoctor
  PDF)".
- **Approved:** 2026-12-19. **Test:**
  `a_curly_apostrophe_before_s_is_kerned_by_the_fonts_amount`,
  `a_vietnamese_pair_of_the_second_subtable_is_kerned`,
  `every_pair_the_reference_does_not_read_is_kerned_by_the_fonts_amount`,
  and the document `page-attributes` of
  `everything_on_the_page_is_where_the_reference_has_it`, which holds its
  title to exactly that much narrower

### Kerning rounded to the grid of the shipped fonts

- **Asciidoctor PDF:** kerns a pair of Noto by the font's amount times
  1,000 over 2,048 thousandths of an em, unrounded
- **Ours:** the shipped fonts are drawn at 16,000 units per em, which holds
  every width Prawn measures exactly but rounds each kerning pair to the
  nearest unit: at most 1/32,000 em a pair. Measured over every line of the
  reference corpus, the 1,680 paragraphs set to find where lines end, and
  the 9,280 lines of Pro Git, a line differs by at most 0.0014 points. No
  units per em holds both exactly: it would have to be a multiple of 1,000
  and of 2,048, and the format allows 16,384. The two stand-ins for bold
  Helvetica are drawn at 1,000, where an anchor of Liberation's does not
  fit 16,000; Adobe's numbers are whole thousandths, and exact at either.
- **Why:** no grid holds both Prawn's widths and Noto's kerning exactly,
  and the widths decide where lines end. The rounding is far below what a
  line's position is measured to.
- **Approved:** 2026-12-19. **Test:**
  `every_pair_the_reference_kerns_is_kerned_as_prawn_kerns_it`, which
  allows each pair the grid's half unit and no more

### A font a theme brings keeps its own widths

```yaml
font:
  catalog:
    Brand:
      normal: brand-regular.ttf
base:
  font-family: Brand
```

- **Asciidoctor PDF:** measures each glyph of the font cut down to a whole
  thousandth of an em
- **Ours:** measures each glyph as the font draws it. A line full to within
  about half a point can end one word earlier than in the reference. The
  fonts that ship with adocpdf are drawn so that they measure as the
  reference measures them, and this does not happen with them.
- **Why:** to measure as the reference does, the font itself has to be drawn
  again, which adocpdf does for the fonts it ships and not for a font a
  theme names.
- **Approved:** 2026-12-19. **Test:** none; the shipped fonts' side is
  `every_advance_of_a_shipped_face_is_prawns`

### Characters a typeface lacks are printed

```asciidoc
Some body text → ✓ ★ here.
```

- **Asciidoctor PDF:** in Noto Serif, the default theme's, the arrow and the
  tick, and a box for the star; with `base: {font-family: Helvetica}`, `Some
  body text ¬ ¬ ¬ here.` and a warning for each
- **Ours:** `Some body text → ✓ ★ here.` in both: what the typeface lacks
  comes from DejaVu Sans, which stands behind every typeface. Under Helvetica
  the arrow comes from the stand-in itself, which has every character of
  Liberation Sans, Greek and Cyrillic included; the tick and the star come
  from DejaVu Sans. A character that no font has is reported once, where it
  first appears.
- **Why:** the character the author wrote is worth more than a placeholder.
- **Approved:** 2026-12-17; the stand-in's whole fonts 2026-12-19. **Test:**
  `a_character_no_typeface_has_is_reported_where_the_source_first_has_it`,
  `what_no_typeface_has_is_named_once_and_in_order`,
  `greek_and_cyrillic_in_helvetica_are_set_in_its_stand_in`

### Symbol and ZapfDingbats are reported

```yaml
extends: default
base:
  font-family: Symbol
```

- **Asciidoctor PDF:** sets the text in the PDF's own Symbol font, so `Doc`
  prints as `∆οχ`
- **Ours:** the key is reported, and the text keeps the family it had
- **Why:** no stand-in ships for these two, whose characters are symbols in
  the places of letters; text set in one is not the text the author wrote.
- **Approved:** 2026-12-17. **Test:**
  `symbol_is_reported_and_the_text_keeps_the_family_it_had`

### A theme file is looked for beside the document

```asciidoc
= Doc
:pdf-theme: red-theme.yml
```

saved as `sub/book.adoc`, with a `red-theme.yml` both in `sub` and in the
directory above, and run from that directory.

- **Asciidoctor PDF:** takes the `red-theme.yml` of the directory it runs in
- **Ours:** takes `sub/red-theme.yml`, beside the document
- **Why:** the same command gives the same PDF wherever it is run from.
- **Approved:** 2026-12-17. **Test:**
  `a_theme_file_is_looked_for_beside_the_document_not_where_the_program_runs`

### A theme or a font outside the project root stops the render

```asciidoc
:pdf-themesdir: /usr/share/themes
```

- **Asciidoctor PDF:** reads the file
- **Ours:** no PDF; the path, and who asked for it, are reported. A link that
  leads out of the root is judged where it leads. `--project-root` widens the
  root.
- **Why:** a document does not read what its author did not hand over, which is
  the rule for every file it names.
- **Approved:** 2026-12-17. **Test:**
  `a_theme_file_outside_the_root_stops_the_render`,
  `a_theme_named_on_the_command_line_outside_the_root_is_refused`,
  `a_font_through_a_link_out_of_the_root_is_refused`

### A render's limits can be configured

```yaml
# my-theme.yml: one file of 1 MiB named nine times, or 24,000 families of
# one font, or an alias that stands for 4.8 GB of text
extends: [default, ./a.yml !important, ./a.yml !important, ...]
```

- **Asciidoctor PDF:** reads, applies and sets whatever a document and its
  themes ask for, however large
- **Ours:** a render has the limits below, each set with `--limit
  NAME=VALUE` on the command line. A count is digits; a size is digits,
  optionally followed by `KiB` or `MiB`. No document and no theme can change
  one. Every refusal and report of one names it and says how to raise it:
  `raise it with --limit NAME=N`.

  | Name | Default | Past it |
  |---|---|---|
  | `reference-growth` | 1 MiB | the document is refused |
  | `reference-estimate` | 16 MiB | the document is refused unparsed |
  | `conditional-rounds` | 16 | the conditionals are settled no further |
  | `theme-applications` | 256 | theme limit |
  | `theme-text` | 8 MiB | theme limit |
  | `theme-file-text` | 4 MiB | theme limit |
  | `theme-values` | 200,000 | theme limit |
  | `theme-terms` | 200,000 | theme limit |
  | `theme-stored` | 16 MiB | theme limit |
  | `theme-file-size` | 1 MiB | theme limit |
  | `theme-files` | 32 | theme limit |
  | `theme-depth` | 64 | theme limit |
  | `theme-events` | 100,000 | theme limit |
  | `theme-expression` | 1,000 | the value is reported, and the one inherited kept |
  | `font-families` | 1,024 | theme limit |
  | `font-files` | 256 | theme limit |
  | `font-faces` | 256 | theme limit |
  | `font-fallbacks` | 16 | the first are used, and the rest reported |
  | `font-file-size` | 32 MiB | theme limit |
  | `font-total-size` | 128 MiB | theme limit |
  | `toc-leader` | 100 | the value is reported, and the shipped `'. '` used |

  A theme limit replaces the theme that passes it: the document's theme by
  the default theme, and a section's theme by the theme the document is set
  in. Either is reported, naming the theme and the limit. What a refused
  section theme spent stays counted, so that many section themes cannot
  each spend a whole limit; what a refused document theme spent is given
  back. A limit the default theme itself passes stops the render, naming the
  default theme and the limit.

  `font-faces` counts, when the themes are loaded, the four styles of every
  family a theme sets text in or falls back on, and the last resort. A theme
  can be refused for faces its document would not have used.

  One limit cannot be set: a document with more than 2,000 lines of the form
  of an attribute entry is refused, naming the limit. It guards the memory of
  asciidoc-parser 0.31.3 (see [Memory with many
  attributes](#memory-with-many-attributes)), and the upgrade to 0.32.0,
  which fixes that, removes it.
- **Why:** without them, a document or a theme of a few kilobytes could
  make a render take minutes or gigabytes. Measured: 31 `!important` copies
  of a large file took 56 seconds; a theme file of 100 KB stood for 4.8 GB
  of text; seven section themes over a file of 5 KB took 502 seconds; a
  leader of 450 KB took 5 GB; 24,000 families of one file took 2.29 GB; a
  document of 15 KB took 2.59 GB through its references. The largest theme
  measured, RISC-V, takes 578 values, 269 terms and 22,577 bytes, and names
  about ten families. The user approved the limits on condition that they
  can be changed, and not through a theme.
- **Approved:** 2026-12-19. This takes in the entry "Theme files and fonts
  have size limits", approved 2026-12-17, whose effect changed on
  2026-12-19: a theme file or a font past its size no longer stops the
  render, and is a theme limit like the others.
- **Test:** `every_name_sets_a_limit_of_its_own`,
  `a_document_theme_past_a_limit_is_replaced_by_the_default_naming_the_limit`,
  `a_section_theme_past_a_limit_is_replaced_by_the_documents_naming_the_limit`,
  `a_section_under_a_replaced_document_theme_is_set_in_the_default_too`,
  `a_limit_the_default_theme_passes_stops_the_render_naming_both`,
  `section_themes_that_apply_too_many_files_are_replaced_naming_the_limit`,
  `a_document_refused_for_a_limit_is_told_the_option_that_raises_it`,
  `a_document_cannot_raise_a_limit`,
  `with_no_limit_given_the_output_is_the_same_as_with_every_default_given`,
  `a_render_applies_at_most_256_theme_files`,
  `a_render_applies_at_most_8_mib_of_theme_text`,
  `a_file_that_stands_for_more_than_4_mib_of_text_is_refused_quickly`,
  `a_render_applies_at_most_200000_values`,
  `a_render_works_out_at_most_200000_terms`,
  `a_render_stores_at_most_16_mib_of_keys_and_values`,
  `a_leader_of_more_than_100_characters_is_reported_and_the_shipped_one_kept`,
  `the_catalogs_of_a_render_name_at_most_1024_families`,
  `the_catalogs_of_a_render_name_at_most_256_font_files`,
  `a_theme_falls_back_on_at_most_16_families_the_first_it_names`,
  `a_document_whose_references_outgrow_its_source_by_a_mebibyte_is_refused`,
  `a_document_whose_references_could_stand_for_16_mib_is_refused_unparsed`,
  `code_of_every_kind_with_braces_renders`,
  `a_document_with_more_than_2000_attribute_entries_is_refused`,
  `entry_lines_that_are_not_entries_are_not_counted`

### The fallback fonts are not in the WASM module

```asciidoc
= Doc
:pdf-theme: default-with-font-fallbacks

日本
```

- **Asciidoctor PDF:** `日本`, in M+ 1p
- **Ours:** the same from the program. A build without the `fallback-fonts`
  feature, as the WASM module is to be, has no fallback fonts: it reports the
  two characters and prints what the default theme prints.
- **Why:** the fallback fonts are 2 MB, which every user of the module would
  download.
- **Approved:** 2026-12-17. **Test:**
  `japanese_is_printed_with_the_fallback_fonts_and_reported_without_them`

### The stand-ins are fetched by the page that hosts the WASM module

```yaml
extends: default
base:
  font-family: Helvetica
```

- **Asciidoctor PDF:** names Helvetica in the PDF, as above
- **Ours:** the same from the program. A build without the `stand-in-fonts`
  feature, as the WASM module is to be, does not carry the stand-ins: the
  page that hosts it fetches them only when a theme names Helvetica, Times or
  Courier, and hands them in. Until it does, or if it cannot, or if a face it
  hands in is not a font or passes a limit of fonts, the family is reported
  and its text is set in the default theme's family for it, Noto Serif or
  M+ 1mn, so lines break elsewhere than in the reference.
- **Why:** the stand-ins are 2.3 MB, which every user of the module would
  download, though few themes name them.
- **Approved:** 2026-12-19. **Test:**
  `the_base_theme_without_the_stand_ins_is_reported`,
  `the_stand_ins_handed_in_are_used_and_nothing_is_reported`,
  `the_stand_ins_handed_in_give_the_fonts_a_build_with_them_has`,
  `a_file_handed_in_that_is_not_a_font_is_reported_and_its_text_set_in_another`,
  `a_face_handed_in_past_the_size_of_a_font_is_reported_and_its_text_set_in_another`,
  `a_build_with_the_stand_ins_ignores_what_is_handed_in`

### A caption attribute that is unset

```asciidoc
= T
:warning-caption!:

WARNING: one
```

- **Asciidoctor PDF:** stops with `undefined method 'include?' for nil`, and
  writes no PDF
- **Ours:** the label is `WARNING`, as if the attribute had never been set
- **Approved:** 2026-12-19. **Test:**
  `an_unset_caption_attribute_leaves_the_default_caption`

### Angle brackets in a caption

```asciidoc
[NOTE,caption=a <x> b]
note

[NOTE,caption=a <b>bold</b> c]
note

:caution-caption: *Bold* & <x>

CAUTION: two
```

- **Asciidoctor PDF:** the first label is `AB` and the second `A BOLD C`:
  in a block's `caption`, `<x>` and `<b>` are read as tags and dropped. The
  third is `*BOLD* & <x>`: in a caption attribute the capitals skip `<x>`, as
  if it were a tag, but it is printed
- **Ours:** `A <X> B`, `A <B>BOLD</B> C` and `*BOLD* & <X>`: a caption is
  text, and no character in it means anything but itself
- **Why:** reading them as markup would let a caption inject structure,
  which nothing else from the source may do.
- **Approved:** 2026-12-19. **Test:** `a_caption_is_text_and_never_markup`

### Six underscores in text

```asciidoc
w1 ______ w2
```

- **Asciidoctor PDF:** `w1 w2`
- **Ours:** `w1 __ w2`, the first underscore in italics: the parser reads
  the run as pairs of marks around text, and each pair is printed as such.
  Between words, 7, 10, 11 and 12 underscores also print two more here than
  there; 1 to 5, 8 and 9 print the same. `Signature______` prints
  `Signature__` here and `Signature` there, and
  `Name: ______, (_full_), date ____` prints `Name: _, (_full), date __` here
  and `Name: , (full), date __` there, `full` in italics
- **Why:** Asciidoctor's quote substitutions run the constrained pass over
  the HTML its unconstrained pass already produced, so its pairs overlap and
  give `<em><em></em></em>`. Asciidoctor's own documentation calls
  overlapping pairs unspecified, and the draft AsciiDoc specification forbids
  overlapping and empty spans. An author who wants the marks as typed writes
  `+______+`.
- **Approved:** 2026-12-19. **Test:**
  `six_underscores_between_words_print_two_the_first_in_italics`,
  `marks_between_plus_signs_print_as_typed`

### Runs of other marks

```asciidoc
w1 ****** w2

w1 `````` w2

w1 ###### w2
```

- **Asciidoctor PDF:** `w1 w2` each time, for the same reason as six
  underscores. Eight `*` or `#` that touch both words, `w1********w2`, print
  two of them there
- **Ours:** `w1 ** w2`, ``w1 `` w2`` and `w1 ## w2`, as the parser reads the
  pairs, and four of eight that touch both words. Eight `#` between words
  print two highlighted `#` here and two side by side there; each highlight
  has its room on either side, so a text extractor reads a space between
  them, though the text has none
- **Why:** as for six underscores.
- **Approved:** 2026-12-19. **Test:**
  `six_of_the_other_marks_between_words_print_two`

Runs of `^` and `~` are no difference: both programs read them by one
pattern with no overlap, and print the same. **Test:**
`six_tildes_print_two_in_a_subscript_as_the_reference_does`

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
another, and can need more for the first. A document with more than 2,000
lines of the form of an entry is refused; see
[A render's limits can be configured](#a-renders-limits-can-be-configured).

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

Planned in three OpenSpec changes, which bring the rest of the page and the
missing content of lists and captions.

| Change | What it corrects |
|---|---|
| `fix-callouts-and-list-markers` | callouts print as plain digits, and their list has bullets; numerals and bullets do not change with depth; numeral styles, negative and reversed counts; `[ordered]` and `[unordered]` description lists; text that runs off the page; a verse line that begins with formatting is joined to the one before, and indents and tabs of a verse are lost |
| `fix-captions-titles-and-outline` | captions and their numbers; the lead paragraph of a preamble; formatting in the titles of the preface and the contents; the outline's title, depth and open entries; how the PDF opens |
| `theme-running-content` | what headers and footers say; `noheader`, `pdf-folio-placement`; columns, side margins, indented sections, breaks before parts and chapters |

### Where words are divided

The points at which words are divided have not been compared with Asciidoctor
PDF's, which uses other rules for each language.

### Theme keys that wait for a construct

Asciidoctor PDF's themes have keys for tables, headers and footers, images,
footnotes, the index, source highlighting and more that are read here and
change nothing yet. A theme that sets one is told so, key by key; the PDF lacks
what the key would style. [theming.md](theming.md#every-key) lists every key,
and names the change that brings each.

### A font style of the catalog's own

```yaml
font:
  catalog:
    Brand:
      normal: brand-regular.ttf
      light: brand-light.ttf
base:
  font-style: light
```

Asciidoctor PDF sets the text in `brand-light.ttf`: a catalog may name any
style. Here only `normal`, `bold`, `italic` and `bold_italic` are known; the
others are reported and the text keeps its style. Found in the RISC-V
documentation's theme.

### What the parser derives from the backend

```asciidoc
{basebackend} {filetype}

:filetype: html

{filetype}
```

Asciidoctor PDF prints `html pdf` and then `html`. Here `pdf pdf` and `pdf`:
`asciidoc-parser` 0.31.3 derives both from `backend`, before it reads anything
set, and lets no document change them. The conditions are right, as
`ifdef::basebackend-html[]` and `:filetype-pdf!:` are; only these two values,
read as text or in `ifeval`, are not.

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

#### An escaped reference in a title set with `:doctitle:`

```asciidoc
:doctitle: Ann \&#167; Bob

a
```

- **Asciidoctor PDF:** `Ann &amp;#167; Bob`
- **Ours:** `Ann \§ Bob`
- **To do:** print `Ann &#167; Bob`. Both programs are wrong here.

### Combining marks are copied twice

```asciidoc
J̌ and H̱
```

- **Asciidoctor PDF:** text copied from the PDF is `J̌ and H̱`
- **Ours:** `J̌ J̌ and H̱H̱`. The typesetting engine draws the mark as a glyph
  of its own and maps both glyphs to the whole cluster; a letter the font
  composes into one glyph, such as `é`, is right.

The fault is the engine's (typst-pdf 0.15.1, krilla 0.8.2), not ours. The
project waits for the engine to fix it; no issue has been filed there yet.

## Not decided yet

None at present.
