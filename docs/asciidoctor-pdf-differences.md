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
| [Not decided yet](#not-decided-yet) | Differences waiting for the user's decision. Eleven at present. |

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
  descent anywhere in the paragraph. Under the default theme a paragraph of
  nothing but code is 0.95 points further from the one above, and `big`
  text moves the paragraph's top or the next paragraph by 0.61 points, up
  or down. A paragraph in one face, and inline code within a line of
  prose, are not moved.
- **Why:** placing those two edges exactly needs a second pass of layout.
  The user chose one pass: "We don't need to follow prawn". The
  measurements are in design D3 of `fill-and-space-lines-as-the-reference-does`.
- **Until that change is in:** the pages follow [the entry
  above](#larger-or-smaller-text-in-a-line-leaves-the-lines-evenly-apart)
  and [the undecided line of
  code](#a-line-of-nothing-but-code-is-as-far-from-the-next-as-any), which
  the change removes.
- **Approved:** 2026-12-19. **Test:** planned, in that change:
  `a_paragraph_of_nothing_but_code_is_a_little_further_from_the_one_above_than_the_reference_puts_it`,
  `the_paragraph_after_larger_text_starts_a_little_lower_than_the_reference_puts_it`
  and
  `a_paragraph_with_larger_text_on_its_last_line_starts_a_little_higher_than_the_reference_puts_it`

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
  the size the default theme gives it, 10.5 points
- **Why:** a mistake in a theme should be found, not printed as an empty page.
- **Approved:** 2026-12-17. **Test:**
  `a_value_that_means_nothing_is_named_and_the_theme_keeps_its_own`,
  `what_an_author_s_theme_asks_for_in_vain_is_reported_with_its_place`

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

### Theme files and fonts have size limits

A theme file over 1 MiB, or fonts beyond the limits in
[theming.md](theming.md#limits).

- **Asciidoctor PDF:** reads them, whatever their size
- **Ours:** no PDF; the file and the limit are reported
- **Why:** a document should not be able to make the program read without end.
- **Approved:** 2026-12-17. **Test:** `a_file_outside_the_root_or_too_large_stops`,
  `fonts_over_the_limit_stop`, `all_fonts_together_have_a_limit`
- **Changed, approved 2026-12-19:** a theme file or a font past its size
  limit no longer stops the render. The document's theme is replaced by
  the default theme and a section's theme by the document's, and the file
  and the limit are reported. The render still stops when the default
  theme itself passes a limit. This takes effect with
  `configure-the-limits`, which folds this entry into "A render's limits
  can be configured" and renames the tests; until then the render stops as
  above.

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
[Not decided yet](#a-document-has-at-most-2000-attribute-entries).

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

### A line of nothing but code is as far from the next as any

```asciidoc
A plain line before.

`only code here`

A plain line after.
```

- **Asciidoctor PDF:** the line of code is 2.2 points closer to the one above
  than a line of prose would be, and the line after it 1.6 points closer to it:
  a line is as tall as the faces in it reach, and M+ 1mn reaches less far than
  Noto Serif
- **Ours:** every line as far from the next as in plain text, which is the rule
  approved for [larger or smaller
  text](#larger-or-smaller-text-in-a-line-leaves-the-lines-evenly-apart)
- **Asked:** whether that approval covers a line in a face of the same size that
  reaches less far. Under the base theme the line of Courier is 1.1 points
  closer in the reference.

### A render applies at most 256 theme files, and 8 MiB of theme text

```yaml
# my-theme.yml: 300 entries, or one file of 1 MiB named nine times
extends: [default, ./a.yml !important, ./a.yml !important, ...]
```

- **Asciidoctor PDF:** applies every file named, however many times and
  however large together
- **Ours:** each file is read once per render, but applying it counts every
  time. Past 256 applications, or past 8 MiB (8388608 bytes) of theme text
  applied, the theme is reported, naming the file that went over and the
  limit, and the default theme is used. A section theme that goes over stops
  the render.
- **Why:** without a limit, a theme of a few lines could make a render take
  minutes: 31 `!important` copies of a large file took 56 seconds. Every theme
  that ships comes to 14 KiB together, so the limits are far beyond real use.
- **Asked:** whether these limits, and their values, are acceptable. **Test:**
  `a_render_applies_at_most_256_theme_files`,
  `a_render_applies_at_most_8_mib_of_theme_text`

### A theme file stands for at most 4 MiB of text

```yaml
e: &e 'x…'               # 100,000 characters
m: &m {k0: *e, k1: *e, …} # 300 keys
x0: *m                    # and so on, 160 times
```

- **Asciidoctor PDF:** reads it, repeating what each alias names
- **Ours:** an alias shares what it names, and a file whose scalars and keys
  come to more than 4 MiB (4194304 bytes) once its aliases are repeated is
  reported, naming the line and the limit; the default theme is used, or a
  section theme stops the render
- **Why:** this file of 100 KB stood for 4.8 GB of text, and the render was
  killed past 3 GB. A file without aliases is within the limit four times
  over, since a theme file may be 1 MiB.
- **Asked:** whether the limit, and its value, are acceptable. **Test:**
  `a_file_that_stands_for_more_than_4_mib_of_text_is_refused_quickly`,
  `a_theme_whose_aliases_stand_for_gigabytes_is_reported_in_moments`

### The work of applying a render's themes is bounded

A file of 5 KB that stands, through aliases, for 48,000 expressions, applied
31 times by each of seven section themes.

- **Asciidoctor PDF:** works them all out
- **Ours:** a render may apply 200,000 values, work out 200,000 terms and
  store 16 MiB (16777216 bytes) of keys and values, the themes of sections
  included; the first limit passed is reported, naming the file, the line,
  the limit and what passed it. The default theme is then used, or a section
  theme stops the render. An expression is worked out once per theme while
  its result cannot differ.
- **Why:** that case took 502 seconds. The largest theme measured, the RISC-V
  theme, takes 578 values, 269 terms and 22,577 bytes; the default theme 266,
  164 and 10,499. So the limits are 346, 743 and 743 times the RISC-V theme.
- **Asked:** whether the limits, and their values, are acceptable. **Test:**
  `a_render_applies_at_most_200000_values`,
  `a_render_works_out_at_most_200000_terms`,
  `a_render_stores_at_most_16_mib_of_keys_and_values`

### The dots of a contents entry are at most 100 characters

```yaml
toc:
  dot-leader-content: '. . . (450 KB of them)'
```

- **Asciidoctor PDF:** uses the value, whatever its length
- **Ours:** a value of more than 100 characters is reported, naming the key,
  its length and the limit, and the shipped `'. '` is used
- **Why:** a leader of 450 KB took the render past 5 GB of memory. The shipped
  value is two characters.
- **Asked:** whether the limit, and its value, are acceptable. **Test:**
  `a_leader_of_more_than_100_characters_is_reported_and_the_shipped_one_kept`

### The fonts of a render are bounded

```yaml
# my-theme.yml: one file named by 24,000 families
font:
  catalog:
    F0: &f {normal: f.ttf}
    F1: *f      # and so on, to F23999
```

- **Asciidoctor PDF:** registers every family named
- **Ours:** the catalogs of a render, section themes included, may name
  1,024 families and 256 font files. A document theme past either is
  reported, naming the theme and the limit, and the default theme is used;
  a section theme past either stops the render, as for the other theme
  limits. A document may set text in, or fall back on, 256
  faces (64 families in four styles). A theme may fall back on 16 families;
  more are reported and the first 16 used. Each file is read and parsed once,
  however many families name it.
- **Why:** each family was a face of its own, about 95 KB each: that theme
  took 2.29 GB, and in eight section themes the render was killed past 3 GB.
  The largest theme measured, RISC-V, names about ten families.
- **Asked:** whether these limits, and their values, are acceptable.
  **Test:** `the_catalogs_of_a_render_name_at_most_1024_families`,
  `the_catalogs_of_a_render_name_at_most_256_font_files`,
  `a_document_theme_past_the_families_a_render_may_name_is_reported`,
  `a_section_theme_past_the_families_a_render_may_name_stops_the_render`,
  `a_document_that_needs_more_than_256_faces_is_refused`,
  `a_theme_falls_back_on_at_most_16_families_the_first_it_names`

### A document's text may outgrow its source by 1 MiB

```asciidoc
= T
:a: Lorem ipsum dolor sit amet consectetur. (4,000 bytes of it)

{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}{a}
(and so on, 2,000 times)
```

- **Asciidoctor PDF:** sets all of it
- **Ours:** a document whose text, once its attribute references are
  replaced, is more than 1 MiB (1048576 bytes) longer than its source is
  refused, as is one whose references could, judged from its lines before it
  is parsed, stand for more than 16 MiB. The message names the limit. That
  judgement counts a reference only where the parser could replace it, and
  only by what its name could be set to: a `{name}` nothing sets, or one in
  a listing, literal, comment or passthrough block whose subs leave
  attributes alone, or under a conditional that leaves it out, counts
  nothing, so code full of braces renders as it does in the reference.
- **Why:** an attribute stands for up to 4,096 bytes, so this document of
  15 KB took 2.59 GB, and one of 66 KB was killed past 3 GB after 34 s. A
  document's own text is not limited; only what references add.
- **Asked:** whether the limits, and their values, are acceptable.
  **Test:**
  `a_document_whose_references_outgrow_its_source_by_a_mebibyte_is_refused`,
  `a_document_whose_references_could_stand_for_16_mib_is_refused_unparsed`,
  `code_of_every_kind_with_braces_renders`,
  `a_cookbook_of_f_strings_and_url_templates_renders`

### A document has at most 2,000 attribute entries

```asciidoc
p0

:v0: x

p1

:v1: x
(and so on)
```

- **Asciidoctor PDF:** reads them all
- **Ours:** a document with more than 2,000 lines of the form of an
  attribute entry is refused, naming the limit. A line in a listing,
  literal, comment or passthrough block, or under a conditional that leaves
  it out, is not an entry and is not counted.
- **Why:** the parser's memory grows with the attributes times the entries
  after a block (see [Memory with many attributes](#memory-with-many-attributes)):
  2,000 take 410 MB, 4,000 took 1.58 GB.
- **Asked:** whether the limit, and its value, are acceptable. **Test:**
  `a_document_with_more_than_2000_attribute_entries_is_refused`,
  `entry_lines_that_are_not_entries_are_not_counted`

### Combining marks are copied twice

```asciidoc
J̌ and H̱
```

- **Asciidoctor PDF:** text copied from the PDF is `J̌ and H̱`
- **Ours:** `J̌ J̌ and H̱H̱`. The typesetting engine draws the mark as a glyph
  of its own and maps both glyphs to the whole cluster; a letter the font
  composes into one glyph, such as `é`, is right. It is the engine's
  (typst-pdf 0.15.1, krilla 0.8.2), not ours, and is to be reported there.
- **Asked:** whether to wait for the engine. This is a difference until it
  is fixed upstream.

### A caption attribute that is unset

```asciidoc
= T
:warning-caption!:

WARNING: one
```

- **Asciidoctor PDF:** stops with `undefined method 'include?' for nil`, and
  writes no PDF
- **Ours:** the label is `WARNING`, as if the attribute had never been set
- **Asked:** whether to print the default caption, as now, or no label.
  **Test:** `an_unset_caption_attribute_leaves_the_default_caption`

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
- **Asked:** whether to keep printing the brackets. Reading them as markup
  would let a caption inject structure, which nothing else from the source may
  do. **Test:** `a_caption_is_text_and_never_markup`
