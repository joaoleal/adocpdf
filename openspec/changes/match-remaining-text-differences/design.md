## Context

Checked on 2026-12-17: Asciidoctor PDF 2.3.24 in the pinned container,
`asciidoc-parser` 0.31.3 and its main branch of that day, and the tip of
`render-document-structure`. Each case was rendered in both programs, and its tree
printed by a small program around the parser.

| Case | Source | Ours today | Asciidoctor PDF | Where it is fixed |
|---|---|---|---|---|
| 9 | `[quote, Ann&nbsp;B]` | `Ann&nbsp;B` | `Ann B`, no break | here |
| 10 | `[subs=attributes]`, indented ` 20{deg}` | `20&#176;` | `20°` | here |
| 11 | the same on a listing, `:d: {deg}`, `:s: pass:[&#167;]` | `&#176; &#167;` | `° §` | here |
| 12 | `:x: \&hellip;`, `{x}` | `\&hellip;` | `&hellip;` | here |
| 13 | `[subs=none]`, `NOTE: Written in {cpp}` | `Written in C++` | `Written in {cpp}` | **parser** |
| 14 | `w1 ______ w2` | 2 underscores | none | here; **decided: 6** |
| 15 | `-- Acme,Inc` | `Acme, Inc` | `Acme,Inc` | **parser** |
| 16 | `-- Ann \&#167; B` | `Ann § B` | `Ann &#167; B` | here |
| 17 | `-- <<bio>>` | `bio` | `[bio]` | here |
| 18 | `a:: b`, `[[id]]`, `\ifdef::x[]` | `ifdef::x[]` | `\ifdef::x[]` | here |
| 19 | `:doctitle: Ann \&#167; Bob` | `Ann \§ Bob` | `Ann &amp;#167; Bob` | here; **decided: `Ann &#167; Bob`** |
| 20 | `:doctitle: Ann +&#167;+ Bob` | `Ann § Bob` | `Ann &amp;#167; Bob` | here; **decided: `Ann &#167; Bob`** |
| 21 | `:doctitle: Ann +*b*+ and *c* Bob` | `Ann *b* and *c* Bob` | `Ann *b* and` **c** `Bob` | here |
| 22 | `:v: Ann +&#167;+ Bob`, `{v}` in a paragraph | `Ann § Bob` | `Ann +§+ Bob` | **parser** |
| 23 | the PDF's title for `= Ann +&#167;+ Bob` | none | `Ann § Bob` | here |

**What `+` means.** Text between plus signs is literal in AsciiDoc. Ours is already
right where the reference was seen to print `&#167;` and `*b*` as typed: a title
line, a section title, a caption, a paragraph, an item, a term and its
description, a quotation, an admonition, and inside bold. Only `:doctitle:` and
attributes' values are wrong.

**What a title set by `:doctitle:` is.** In the reference it is a title like any
other: `*c*`, `_d_`, `(C)`, `...`, quotation marks and links all work. We print
the marks as typed. The same text on a title line is right here in every case
tried, so there the parser needs nothing.

**Why 10, 11, 16 and 19 need no parser.** They were thought to. The parser writes an
attribute's value, and an attribution, through a renderer that we supply, and ours
writes `&` for a typed `&`. That throws away the one fact needed. With a renderer
that writes `&amp;`, as the parser's own does, the parser hands over:

| Source | Value |
|---|---|
| `:co: &#167;` | `&amp;#167;` — typed |
| `:d: {deg}` | `&#176;` — from a predefined attribute |
| `:s: pass:[&#167;]` | `&#167;` — raw |
| `:m: {deg} &#167;` | `&#176; &amp;#167;` — one of each |
| `-- Ann \&#167; B` | `Ann &amp;#167; B` — escaped |
| `-- Ann +++&#167;+++ B` | `Ann &#167; B` — raw |
| `[quote,Ann \&#167; B]` | `Ann \&#167; B` — nothing applied |

and the tree of an indented literal paragraph tells `{deg}` from `{co}` the same
way, without knowing which attribute a piece came from.

## Goals / Non-Goals

**Goals.** The fifteen cases, and the eight decisions of the third round, with the
rule behind each and not the one example.

**Non-Goals.** See the proposal.

## Decisions

**D1. Our renderer's output is text with references, not plain text.** It writes
`&amp;`, `&lt;` and `&gt;` for the characters, a resolved reference as its
character, and an unknown one with `&amp;`. One function turns such text into
characters, once, and everything that reads a string of the parser's goes through
it: attributions, titles, names, the settings an attribute gives. A setting read
without it would see `A &amp; B`, so the raw string gets a type of its own whose
only way out is that function.

**D2. Two ways to read it**, as the block's `Replacements` already says:

- **Replacements applied** (body text, and an attribute that is printed by itself,
  such as a contents title or a caption's word): `&amp;` followed by what
  Asciidoctor takes for a reference gives the character, if it names one; after a
  backslash it stays as typed and the backslash goes. Asciidoctor's pattern is
  letters with up to two digits, two to five decimal digits, or two to five
  hexadecimal ones, so `\&a1;` keeps its backslash, as there.
- **Not applied** (a `--` line, single quotes, which have had theirs; a block that
  leaves replacements out): `&amp;` gives `&` and what follows is text.

In both, a raw `&` with a reference gives the character.
`may_be_document_defined`, which guessed from the attribute's name, goes.

An unquoted block attribute has had no substitutions. It is read as the first way
but keeps its backslash, which gives `Ann \§ B` as in the reference and leaves
`[quote, Ann {co}]` at `Ann §`, which the user chose to keep. The parser does not
say how a value was quoted; the attribute's span does.

**D3. Runs of underscores, on the tree.** The parser reads `______` as `__`, `_`
in italics, `__` and one more. A span knows its form, so its markers are known and
nothing has to be looked up in the source.

1. Lay the paragraph out flat: each italic span's markers stand before and after
   its content, marked as belonging to it.
2. Find the runs, markers included: three or more underscores that touch no letter
   or digit, and five or more wherever they stand.
3. A span with a marker in such a run is no span: its markers become text and its
   content stays where it is.

`Name: ______, date: ____` comes from the parser as an italic `_` followed by an
italic `, date: ___`. Both lose their markers to text, and the line is as typed.
No string is scanned for structure: the step only takes structure away. A `pass`
or an attribute's value is text already and never has a marker.

The same is done for `*`, `#`, backticks, `^` and `~`, each by its own kind of span.
`^` and `~` have one form, with one mark on each side.
Five is the limit for runs in a word because markup never needs more than three
marks in one place, as in `___a___`.

An attribute list on such a span is reported, since its text has no span any more.
In an attribution, which has no tree, our renderer does the same for a span whose
content is underscores only.

This applies wherever such an attribute is printed by itself: `:toc-title:`,
`:note-caption:`, `:appendix-caption:`, `:revremark:`, an author's name. The user
decided that `&#167;` gives its character there, and with a backslash the code.

**D4. `<<bio>>` in an attribution.** Our renderer gets the target and writes it in
brackets. `xref:other.adoc[]` prints `other.pdf` there, as in the reference.

**D5. The backslash of case 18.** In the reference this is an accident: the lines of
attributes are put back and the escape with them. `reading.rs` already finds where
an item ends at such lines. It records the number of the directive's line, and the
mapper puts the backslash back before the text of the block that begins there.
Writing it into the source does not work: the parser prints two or none.

**D6. A title set by an attribute is read as a title line.** The parser gives such a
title as a string, with neither its marks read nor its plus signs left. So
`reading.rs`, which already corrects the source before the one parse, gives the
parser a title line in its place: the text of the last `:doctitle:` of the header,
where one holds at its end. It replaces the title line there is, or stands where
the entry was. Then it has a tree, and cases 19 to 21 and `Ann &#167; Bob` are what
the same title line gives today.

Attribute references in it are replaced first, by the text of the attribute as it
was typed, since the reference replaces them when the entry is read: with
`:v: *x*`, `:doctitle: {v}` is bold there. Predefined ones are left to the parser. A
value that is `pass:q[…]` as a whole is an inline passthrough in a title line and
needs nothing.

Alternative: parse the title apart, with a parser of its own. Rejected, as it was
for lists: counters, attributes and footnotes would have to be carried over.

**D7. The PDF's title.** The title's plain text, through Typst's
`document(title:)`, as text by `string_literal`. In the reference the title line's
text is read for references once more on its way there, which is why
`= Ann +&#167;+ Bob` is `Ann § Bob` in the properties and not on the page; we do the
same. For a title set by an attribute the reference gives `Ann &#167; Bob`, which is
our text as it stands. A document without a title is `Untitled`, or what
`untitled-label` says.

**D8. What only the parser can do** is the last group of tasks. If its next
release does not bring the fixes, the requirements that need them, two in
`block-constructs` and one in `inline-formatting`, move to a change of their
own, so that the rest can be archived.

### For the parser

None has an issue upstream (searched on 2026-12-17). Nothing was posted.

| Minimal reproduction | 0.31.3 | Asciidoctor 2.0.26 |
|---|---|---|
| `[subs=none]` above `NOTE: {cpp} *b*` | normal substitutions | `{cpp} *b*` |
| `"Body."` above `-- Acme,Inc` | attribution `Acme`, citation `Inc` | attribution `Acme,Inc` |
| `:v: Ann +&#167;+ B`, also `+++…+++`, `$$…$$` and `pass:[…]` inside a value | value `Ann &amp;#167; B` | value `Ann +&amp;#167;+ B` |
| `______, (_a_)` | `<em>_</em><em>, (_a</em>)` | `<em><em></em></em>, (<em>a</em>)` |
| `"Be brief."`, then `-- Ann`, then `more text` | attribution `Ann`, `more text` lost | one paragraph of all three lines |

The second also cuts `-- <<bio,Her life>>` in half. The cause is that the line is
divided at `,` where Asciidoctor divides at `, `. In the
third, a value's substitutions are special characters and attributes, and take out
passthroughs as well, which Asciidoctor does only with macros. The fourth is not
needed for the decided cases, only for the open problem under Risks. #1478 would give an attribution a
tree; with it, D1 is still needed for attributes' values.

Case 22 could be done here by writing `{plus}` for the plus signs of a value before
the parse. Not planned: it would have to find passthroughs as the parser does, and
links in a value would change.

The fifth is worked around by D14.

Case 15 could be done here, by finding the line in the source again and joining the
two halves, for names but not for cross-references. Not planned: it repeats the
parser's reading and would be taken out again.

### Decided in the third round

The user answered the three questions of the second round, and five more, on
2026-12-17. D9 to D16 follow from them. They are planned on top of
`render-document-structure`, whose `reading/` module they change.

**D9. A code in a raw passthrough gives its character.** The AsciiDoc syntax says
`+++…+++` and `pass:[…]` pass their content "directly to the output", and that `+`
and `++` are for escaping. So the mapper reads the text of a raw passthrough with
the decoder of D1, in the way with replacements applied but with no escape: the
backslash of `+++\&#167;+++` stays, as in the reference. Measured in both programs:

| Source, in text and in every kind of title | Ours today | Reference | After |
|---|---|---|---|
| `+++&#167;+++`, `pass:[&#167;]`, `pass:[&#xA7;]`, `` `+++&#167;+++` `` | `&#167;` | `§` | `§` |
| `+&#167;+`, `++&#167;++` | `&#167;` | `&#167;` | `&#167;` |
| `+++&hellip;+++`, `pass:[&copy;]` | as typed | as typed | as typed |
| `pass:[&lt;b&gt;]`, `+++&lt;+++` | as typed | `<b>`, `<` | `<b>`, `<` |
| `+++&amp;#167;+++` | as typed | `&#167;` | `&#167;` |
| `+++\&#167;+++` | as typed | `\§` | `\§` |
| `pass:c[&#167;]` | `&#167;`, reported | `&#167;` | the same |

A `++++` block already prints `§` here, and keeps it by the same rule. A decoded
`<` or `*` is a character: the passthrough still creates no structure.
Tags stay text (approved, fourth round).

**D10. `{doctitle}` in text shows the title as it is printed.** The user: "no
asterisks, it should present the bold in the paragraph". The parser gives what an
attribute reference produced as text nodes whose location is the reference, and
the header's title as a tree (`title_inlines`), so this can be done now. Where a
run of nodes comes from `{doctitle}` and the attribute still holds the header's
title, the mapper puts the mapped title tree in its place: `= Guide to *bold*
text` and `The title is {doctitle}.` give "The title is Guide to **bold** text.",
and so for italics, code, links and every kind of formatting. With D6 a title set
by `:doctitle:` is a title line, so it takes the same path. `= Ann +&#167;+ Bob`
gives `Ann &#167; Bob`, since that part of the tree is literal. In a verbatim
block with `subs=attributes` the title is printed as typed on its line, which is
what the reference prints there. A `:doctitle:` entry in the body is a value like
any other. This is an approved difference: the reference prints
`Guide to *bold* text`.

**D11. `{title}` in text is not replaced**, as in the reference, where the
attribute `title` is taken away when the header ends. `reading.rs` adds `:!title:`
after the header, through its record of changes, so locations do not move. An
entry in the body sets it again, as there. The document's title stays the one
`:title:` gives, `Ann § Bob` for `:title: Ann &#167; Bob`, as the user approved.
Like any missing attribute, `{title}` is then reported.

**D12. A block title that cannot be printed is reported with the reason and what
to do.** The AsciiDoc syntax gives a block title to the block below it, and a
section heading is no block. So ours stays: the title is not printed. What changes
is the report: a reason, printed after the location.

| Source | Report |
|---|---|
| `.Cap` above `== Head` | `adocpdf: skipped block title "Cap" at line 3, column 1, because a section heading follows it; move it below the heading, directly above the block it names` |
| `.Cap` above `'''` | `adocpdf: skipped block title "Cap" at line 3, column 1, because a thematic break follows it, which takes no title; move it directly above the block it names` |
| `.Cap` above `<<<` | the same, with "a page break" |
| `.One` above `.Two` above a block | `adocpdf: skipped block title "One" at line 3, column 1, because another block title follows it; a block has one title, so remove one of them` |
| `.Cap` at the end of the document, of an item or of a block | `adocpdf: skipped block title "Cap" at line 3, column 1, because no block follows it; move it directly above the block it names` |
| `[source]` with nothing after it | `adocpdf: skipped block attributes "[source]" at line 3, column 1, because no block follows it; move them directly above the block they apply to` |
| `:a: b` as the last line of an item | `adocpdf: skipped attribute entry ":a: b" at line 3, column 1, because it ends a list item, where it sets nothing; move it above the list` |

Today these read `skipped title "Cap"` and `skipped ".Cap", with no block after
it`. The same poor message comes from four places in the tier 2 branch:
`reading/blocks.rs` (`leave_out_declarations`, `leave_out_entries`,
`report_title`) and `parser.rs` (`skip(format!("title {title:?}"), …)`). All four
take the new form. Other reports, such as `skipped table`, name a construct that
is not supported, which is reason enough, and are not changed. `SkippedConstruct`
in the domain gets an optional reason; `report_wording.rs` pins every form.

**D13. A two-line heading is reported.** The user keeps ours, which prints such a
heading as text, and wants it reported. A line of text with an underline below it
is reported where Asciidoctor reads a section heading, and only there:

    adocpdf: skipped two-line heading "Section One" at line 3, column 1, which is not supported; write it as "== Section One"

with one `=` more than the level: `=` is level 0, `-` 1, `~` 2, `^` 3, `+` 4. The rule
is the reference's (`Parser.is_two_line_section_title?` in Asciidoctor 2.0.26;
**unverified** against its source, but it agrees with every case measured): the
underline is one of those characters repeated, its length is within one of the
title's, the title has a letter, digit or underscore and does not begin with `.`,
and the two lines stand where a block begins. Measured in the reference:

| Source | Heading there | Reported here |
|---|---|---|
| `Section One` over 11, 10 or 12 `-` | level 1 | yes |
| `Section One` over 9 `-` | no: a paragraph and a listing | no |
| `Head` over `~~~~`, `^^^^`, `++++`, `====` | levels 2, 3, 4, 0 | yes |
| `Hi` over `--` | level 1 | yes |
| `* Head`, `#Head`, ` Head` (indented) over as many `-` | level 1 | yes |
| a blank line, then `----` | no: a listing | no |
| `.Head`, `// Head` or `[source]` over `-----` | no | no |
| `!!!!` over `----` | no: no letter | no |
| `Head` over `--~-` | no | no |
| `Head` over `----` as the second line of a paragraph | no | no |
| `Head` over `----` after `* item` | no: the item goes on | no |
| ` Head` over ` ----`, both indented | no: a literal | no |
| `Head` over `====` at the very start | the document's title | yes, as `= Head` |

`reading/` already knows where a block begins and where delimited blocks and items
are; it compares the two lines there. A test renders a list of such pairs in both
programs and requires a report exactly where the reference has a heading.

**D14. Text after the attribution of a quoted paragraph is kept.** For

    "Be brief."
    -- Ann
    more text

the reference sees no quoted paragraph, since its last line is not the attribution,
and prints one paragraph: `"Be brief." — Ann more text`. The parser takes the last
`-- ` line anywhere and drops what follows, silently, also with `[normal]`, a role,
`{empty}` and inside a list item. Where the parser would read a paragraph so,
`reading.rs` writes `&#34;` for its first `"`, so the parser sees a plain
paragraph and prints the same character. A paragraph that names its `subs` keeps
its source and the lost text is reported. A minimal reproduction is in "For the
parser".

**D15. A block after a term's text is its own block when it is not a paragraph.**
`x:: a` directly followed by `NOTE: b` gives a note under the term in the
reference, and so do `> q`, `.T` above `NOTE: b`, and a description nested in
another. A plain line joins the text, and `x::` with no text keeps its usual
reading. Measured only in description lists. The item reading of `reading/`
attaches such a line to the item, as if a `+` stood above it.

**D16. An escaped directive in a conditional that is left out is printed.** In

    ifdef::nope[]
    \ifdef::x[]
    \endif::[]
    endif::[]

the reference prints `ifdef::x[]` and `endif::[]`, without the backslash, and
likewise `\ifeval::[…]`; an escaped `\include::` there is dropped. Ours drops all
of them. `resolved()` in `parser.rs` finds the lines left out through the parser's
`Document::source_map()`, and puts each escaped conditional back, as text, at its
place. A conditional that holds is already right in both.

## Boundaries

- **Dependency direction.** No new edge, and `architecture.toml` is not touched.
  The reason of D12 is a plain value in the domain's `SkippedConstruct`, which
  the command line's presenter prints.
- **Injection.** D1 keeps the rule that a string from the parser is text: the
  decoder yields characters, and never looks at one twice. The module `properties`
  in `inline.rs` is extended: no text of such marks loses or gains a character,
  and no reference decodes to structure.
- **Structure never in-band.** D3 moves markers from the tree to text, never from
  text to the tree. `&amp;` is not structure; it is how the parser's strings
  already say "this was typed".
- **Injection.** D9 decodes a raw passthrough once and gives characters, never
  markup: `<strong>` stays text, and a decoded `<` or `*` is a character. D10 puts
  a tree in the place of text, and that tree is the mapped title, so nothing is
  read out of a string. The module `properties` gains both. D14 writes a reference
  into the source, whose only effect is a `"`.
- **Determinism, sandbox.** Not touched.

## Risks / Trade-offs

- [Every reader of an attribute's value is touched by D1] → the type makes a
  forgotten one fail to compile.
- [Italics beside a run can be lost: in `Name: ______, (_full_), date ____` the
  parser takes `, (_full` as one span, so after D3 `_full_` is plain text with its
  underscores] → no underscore is lost. The reference does put `full` in italics,
  because it reads six underscores as two spans with nothing in them and leaves
  none over. The parser leaves one over, which is the last line of "For the
  parser". D3 works with either reading. The user accepts it as an open problem
  until the parser is fixed.
- [A title line in place of `:doctitle:` might change more than the title, such as
  where the header ends or what an author line is] → tests compare whole documents
  in both spellings, with and without a title line, an author and a blank line.
  Two such documents were compared and did not differ.
- [Stored expected files] → those with `&nbsp;` or a run change, and are looked at.

## Migration Plan

One branch, undone by reverting it. An author who wrote `\&#167;` in an attribution
and liked the `§` removes the backslash.

## Approved by the user

On 2026-12-17, in two rounds. Cases 9 to 13, 15 to 18 and 21 to 23 print what the
reference prints. These differ from it:

- **All underscores of `w1 ______ w2` are printed.** The reference prints none of
  six, and two of eight. So for `*`, `#`, backticks, `^` and `~`: `w1 ****** w2`
  prints nothing between the words there.
- **Five or more in a row are text also where they touch a letter.** Example:
  `Signature______` prints six here and none there; `a______b` six here and two
  there. Three and four that touch a letter are read as there: `___a___`.
- **An escaped reference in a title set by `:doctitle:` is printed as typed.**
  `:doctitle: Ann \&#167; Bob` and `:doctitle: Ann +&#167;+ Bob` both print
  `Ann &#167; Bob`. The reference prints `Ann &amp;#167; Bob`, its double escape.
- **A reference typed in an attribute that is printed by itself gives its
  character.** `:doctitle: Ann &#167; Bob` prints `Ann § Bob` here and
  `Ann &#167; Bob` there; so do the contents title, the words of captions and
  labels, the revision remark and authors' names. With a backslash,
  `:toc-title: C \&#167; D`, the code is printed without the backslash here and
  with it there.

Third round, on 2026-12-17:

- **`{doctitle}` in text shows the title's formatting.** `= Guide to *bold* text`
  with `The title is {doctitle}.` prints "The title is Guide to **bold** text."
  here and `Guide to *bold* text` there. `= Ann +&#167;+ Bob` prints
  `Ann &#167; Bob` here and `Ann +§+ Bob` there.
- **`:title: Ann &#167; Bob` gives the title `Ann § Bob`**; the reference prints
  `Ann &#167; Bob`. `{title}` in text matches the reference (D11).
- **A block title above a section heading is not printed**, and is reported with
  the reason (D12); the reference prints it above the section's first paragraph.
- **A two-line heading is printed as text**, and reported (D13); the reference
  reads a heading.
- Raw passthroughs (D9), quoted paragraphs (D14), blocks after a term (D15) and
  escaped conditionals (D16) match the reference.

Fourth round, on 2026-12-17:

- **A code in a `++++` passthrough block gives its character**, by the same rule
  as `+++` and `pass:[]`, which the AsciiDoc syntax gives the same meaning: raw
  content, no substitutions. Content `Z &#167; &lt; x` prints `Z § < x` here and
  `Z &#167; &lt; x` in the reference.
- **HTML tags in a raw passthrough are printed as typed.** `+++<strong>s</strong>+++`
  prints the tags here and a bold `s` in the reference; so for `<em>`, `<code>`,
  `<sup>`, `<sub>`, `<a href>`, `<font color>` and `<br>`. A passthrough creates no
  structure.
- **An open problem: `{doctitle}` by way of another attribute.** For
  `= Guide to *bold* text`, `:a: {doctitle}` and a paragraph with `{doctitle}` and
  `{a}`, the reference prints `Guide to *bold* text` for both. Here `{doctitle}`
  is bold (D10) and `{a}` is `Guide to bold text`, plain, until the parser says
  which attribute a value came from.

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems" or "Not decided yet":** cases 9 to 23, and italics or
  bold in a title set by `:doctitle:`; those that wait for the parser only when it
  is fixed.
- **Into "Kept on purpose":** the four approved above.
- **Into "Open problems":** formatting beside a run on the same line.
  `Name: ______, (_full_), date ____` prints both blanks and `(_full_)` as typed;
  the reference prints *full* in italics, and the first blank not at all. It waits
  for the parser.
- **Into "Kept on purpose":** those of the third and fourth rounds above, but the
  last.
- **Into "Open problems":** `{doctitle}` by way of another attribute.
- **Out of "Open problems":** text lost after an attribution, a note after a term,
  escaped directives in a conditional left out, and codes in raw passthroughs.

## Open Questions

None. The user answered the three questions of the third round on 2026-12-17;
see "Fourth round" under "Approved by the user".
