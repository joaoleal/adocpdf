## Context

The findings come from a review of tree `96e369e`. Times and sizes below were
measured on this machine with release builds of that tree and of `main`, under
`systemd-run -p MemoryMax=3G`; the reference is Asciidoctor PDF 2.3.24 in the
pinned container.

## Decisions

**D1. One shelf of theme files per render.** `ShippedThemes::load` holds one
shelf for the document's theme and every section theme. The shelf keeps each
file it was asked for by its resolved place (`Origin`): the text read once,
the YAML parsed once, or why it could not be. A chain that names a file again,
with `!important` or from another section theme, takes it from the shelf.
Applying a file's keys still happens each time a chain asks, since a variable
is whatever its key has at that point.

The shelf counts what a render applies. Two caps, both new and both reported
when passed, naming the file that passed them and the limit:

- 256 applications of a file, of any theme. One theme is at most 32 files, so
  this is eight such themes in full; a real document has one theme of a few
  files and a few section themes.
- 8 MiB of theme text applied, which is eight theme files at their own limit
  of 1 MiB.

Measured, every theme that ships comes to 14 KiB together. Where the
document's theme passes a cap it is unusable, and the default theme is used,
as for any unusable theme; the shelf then forgets what the author's theme
applied, keeping the files it read, so that the default theme and the section
themes are never refused for what the author's theme took. A section theme
that passes a cap stops the render, as a section theme that cannot be read
does now.

The reference has neither cap; each is recorded under "Not decided yet" in
`docs/asciidoctor-pdf-differences.md` with its value, and put to the user.

Reports: the reports of every theme are gathered, and an identical one
(same text, file and line) is kept once, the first time.

A map in the YAML tree is built with an index from key to place, so a key
given twice is found without looking through those before it. The last value
still wins in the place of the first, as in Ruby's `Hash`, so the order of
keys, and everything read from them, is what it was.

Determinism: the shelf is a `BTreeMap` keyed by `Origin`; nothing is read
from it in map order.

**D2. Merge keys as Psych reads them.** Asciidoctor PDF reads themes with
Psych (`YAML.safe_load ... aliases: true`). Psych's `revive_hash` treats a key
`<<` whose node has no `!!str` tag specially: a map, or an alias of one, is
merged into the map being built (`hash.merge!`, so its keys take their place
or are added at the end, and a later key of the map wins over them); a list of
maps is merged from the last to the first into one map, which is then merged;
anything else is a key called `<<`. Verified by the reviewer's example in the
reference: `heading: { <<: *brand, font-style: italic }` with
`brand: { font-color: FF0000 }` gives a red italic heading. The merged nodes
come through aliases, so they are counted against the 100,000 events of a
file as every alias is.

**D3. The leader of a table of contents is at most 100 characters.** The
reference's default is `. `; a theme that gives more is reported with the
limit, and the leader of the theme before it is used, as for any value that
means nothing.

**D4. A thematic break with no border colour.** The reference's
`convert_thematic_break` calls `stroke_horizontal_rule` with
`thematic_break_border_color`, which, when nil, strokes in the current stroke
colour, black, and with `line_width || 0.5`. Measured: the base theme's break
is a black rule. So the rule's colour is `thematic_break_border_color`, or
black where the key is absent; a theme that sets it to `transparent` still
draws nothing. `base_border_color` is not consulted, as there.

**D5. An admonition's label is its caption.** Measured in the reference: with
an author's theme that extends nothing, the labels are `Note` and `Warning`;
with the default theme, `NOTE`; `:tip-caption: Hinweis` gives `Hinweis`, and
`HINWEIS` under the default theme; `[NOTE,caption=Eigen]` gives `Eigen`; a
caption with `*` and `&` prints them as written. Angle brackets are not printed
as written there: the reference reads `<x>` and `<b>` in a caption as tags,
dropping them from a block's `caption` and skipping them when it changes case.
Here they are printed as written, which no character from the source can turn
into markup; that difference is put to the user. So the parser gives each
admonition its caption: the block's `caption` attribute, else the document's
`{name}-caption` where the block stands, else the capitalised name. The theme's
`admonition_label_text_transform` sets the case, which the label's style
already carries. The caption is document content and reaches the markup only
through `string_literal`.

Not matched: `:warning-caption!:` makes the reference fail with
`undefined method 'include?' for nil`; here the default caption is used. This
is put to the user.

**D6. Divided boxes are found after layout.** Each box that can be divided
ended with `place(right, dx: …, context { locate(<box-N>) … divided.update(…) })`
and each page's foreground read `divided.final()`. Measured on 3,000 example
blocks: 0.93 s and 398 MB; without that script, 0.42 s and 201 MB, the cost
being the contexts themselves (keeping the context and dropping the
`update` costs as much). So each box ends with a labelled `metadata` placed
where its right edge is, the page's foreground with a `metadata` holding the
top and bottom of its text area, and the renderer, after layout, reads the
positions of `<box-N>` and its end from the introspector, and for each box
whose start and end are on different pages adds the same dashed lines to the
pages between, at the same places, in the same order and colours. The engine
lays the document out once either way.

The reference corpus and a document with boxes divided across pages, rendered
before and after to images, are the check that the pages are the same.

Also measured and not changed: the optimal line breaker with spaces that may
not shrink costs 1.5 s of the 4.4 s of 1,388 pages. Typst 0.15.1's
`linebreak_optimized_approximate` returns an infinite bound as soon as an
approximated line is overfull, which, with no shrinkability, is often, and the
exact pass then searches unbounded. A greedy breaker sets these pages
byte-identically in 2.8 s, and Prawn wraps greedily
(`Prawn::Text::Formatted::LineWrap#wrap_line`, one line at a time), but the
theming capability requires the optimal breaker: that is the user's decision.

**D7. The word joiner is a run of its own.** Typst 0.15.1 does not shape a
run that is only default-ignorable characters (`shape_segment`), so it puts
nothing of it in the PDF; it merges adjacent text of equal styles into one run
(`build_text`), which is how U+2060 joined the next word and reached the
text layer. Setting it in a run of its own style, one that changes nothing
(`text(fallback: false, …)`, as the page already says), keeps it from being
shaped, while line breaking, which reads the whole paragraph's text, still
sees it. Verified with `pdftotext`: the joiner is gone and the lines break
where they did.

**D8. `media`.** `print` picks `default-for-print` where no theme is named,
and the rest of what it does in the reference is about links, which are
reported one by one. So `print` and `screen` are not reported. `prepress`
is, as `attribute "media" with value "prepress"`, followed by what is not
done: measured, the reference starts a chapter of a book on a right-hand page
by adding a blank page (13 pages against 7) and alternates inner and outer
margins (54 and 42.48 points on pages 3 and 2).

**D9. Files that are not regular.** `PathResolver` gains `is_special`:
whether a path names something that exists and is neither a regular file
nor a directory (a FIFO, a socket, a device). `SandboxedPath::readable`
resolves as `resolve` does, then refuses such a path with
`DomainError::InputUnreadable` and the reason "it is not a regular file".
The document, theme files and font files are read through it, so the host
never opens one. The output is checked the same way, by
`SandboxedPath::writable`, which refuses with
`DomainError::OutputUnwritable` and the same reason: opening a FIFO to write
waits for a reader as opening one to read waits for a writer. A new file, a
regular file and a directory pass the check (a directory then fails to open,
as before). The check follows the resolution, so a link to a FIFO is refused
too. Between the check and the open a file
can still be replaced; that is a non-goal.

**D10. An alias shares what it names.** The second review found that an
alias copied the node it named, strings and all, so that a file of 65 KB, a
scalar of 100,000 characters named by a map of 300 aliases named 160 times,
stood for 4.8 GB of text while staying under the 100,000 events of D2. A node
is now shared: `Node` holds its kind behind an `Rc`, and a key is an
`Rc<str>`, so an alias, and a merge of the map it names, costs a pointer.

What a file stands for once its aliases are repeated is bounded besides its
events: the bytes of its scalars and keys, counted at each alias as the events
are, may come to 4 MiB (4,194,304 bytes). A file that passes it is unusable,
naming the line and the limit. Any file under the size limit of 1 MiB with no
aliases is within it four times over.

**D11. Applying themes has a budget per render.** Applying a file walks the
tree its aliases stand for, works out every expression in it and stores every
value: a file of 5 KB stood for 48,000 values of 240 terms each, applied 31
times by each of seven section themes, which took 502 s. The caps of D1 count
text, not work. So the shelf of D1 carries a budget of work done, counted as it
is done:

- values: each key applied, a map's included, and each font and fallback;
- terms: each variable put in the place of its name, and each word of an
  expression worked out;
- bytes: of each flattened key and each value stored, and of the text a
  variable adds to an expression as it is put in.

Each limit is given in "Limits measured" below. The first to be passed ends
the application: for the document's theme it is reported, naming the file,
the line, what passed and the limit, and the default theme is used, the
budget then beginning again (D1); for a section theme the render stops with
the same words.

An expression is worked out at most once per theme while its result cannot
differ. The arithmetic is a function of the text once its variables are in
place, so its results are kept by that text. Putting variables in place is
kept by the text as written, with the version of the value each variable
resolved to; it is used again only while every one of those is unchanged, and
never for a text naming a variable nothing has, whose report names its line.
What is kept is per theme, and is never read in map order.

**D12. Two merge keys Psych reads otherwise.** Psych merges where the key's
node is an alias of `<<`, since an alias has no `!!str` tag; and where the
value is an alias of a list, `hash.merge!` of a list raises `TypeError`, which
Psych rescues by keeping `<<` as a key. So an alias read as a key merges where
its text is `<<`, and a list merges only where it is written in place, its
maps perhaps aliases.

**D13. `capitalize` uses title case.** The reference capitalises a word with
Ruby's `String#capitalize`, which takes the title case of the first letter:
`ǆ` becomes `ǅ`, `ß` becomes `Ss`, `ﬁ` becomes `Fi`, and `ᾳ` becomes `ᾼ`, where
the upper case is `Ǆ`, `SS`, `FI` and `ΑΙ`. The standard library has no title
case, so the 135 letters whose title case is not their upper case, from Unicode
16.0 and checked against the reference's Ruby (Unicode 15.0) for those above,
are a table in `adocpdf-core`.

**D14. A font that cannot be read is named with its theme.** A font the
sandbox refuses as not a regular file was reported as `cannot read input
fonts/x.ttf`. It is now an invalid theme, naming the theme, the font file and
the catalog entry that asked for it, and the reason; the exit code is that of
an invalid theme, as for a file that is not a font.

**D15. A font file is loaded once, and only used faces reach the engine.**
The third review found that each entry of a catalog became a face of its own:
every entry parsed its file again, and every entry was a record in the
engine's font book, which holds the face's coverage (about 95 KB for M+ 1p).
A catalog of 24,000 entries naming one file took 2.29 GB; in eight section
themes the render was killed past 3 GB. The values budget of D11 allows
200,000 entries, so it does not bound this.

So `Fonts` parses each distinct font file once, known by its bytes, and every
family and style the catalog gives that file points at the one parsed face.
The engine's book is built after emission, from the families the document
sets text in (each with every style the catalog gives it), the fallback
families and the last resort, in the catalog's order as before, so the faces
the engine selects, and the PDF, are those it selected before. The reference
loads a face only when text is set in it, and a file that is not a font is
refused only then, as here already.

Distinct files and faces are bounded too, each limit reported with what
passed it:

- 1,024 families the catalogs of a render name, counted across section
  themes; with deduplication alone, eight section themes of 24,000 families
  still took 257 MB, because each entry is a record;
- 256 font files an author's catalogs may name per render, read once each;
  the 128 MiB of all fonts still applies;
- 256 faces in the engine's book per render, that is 64 families in four
  styles, which a document sets text in or falls back on;
- 16 fallback families; more are reported and the first 16 used.

Section themes no longer copy the catalog they add to; each takes the one
before and gives it back.

**D16. Georgian Mtavruli under `capitalize`.** Ruby's title case of a
Mtavruli capital (U+1C90 to U+1CBF) is the Mkhedruli letter
(U+10D0 to U+10FF), Onigmo's special case for Georgian, so `ᲐA` capitalised
is `აa` in the reference. That rule is added to the table of D13.

**D17. A document's text may outgrow its source by 1 MiB.** An attribute
reference stands for up to 4,096 bytes (the parser's secure-mode
`max-attribute-value-size`, as in Asciidoctor), so a short document can
stand for far more text than it has: a 66 KB document referring 20,000 times
to a 4 KB attribute was killed past 3 GB after 34 s, and a 15 KB one
referring to it 2,000 times took 2.59 GB. Layout costs about 270 bytes of
memory per byte of text, so what bounds the render is the text.

The mapper counts the bytes of text it puts in the model, and the document
is refused, as a parse failure naming the limit, once they pass the bytes of
its source plus 1 MiB. A document's own text costs what it costs; only what
references add is bounded.

The parser holds every replaced reference as text, about three bytes for
each, before the mapper sees a block: 330,000 references in 1 MB were
killed past 3 GB inside the parser. The parser has no hook that would let
its own substitution be counted or stopped, and every parse, including the
one that settles conditionals, substitutes in full, so what it would
substitute has to be judged before it runs. That judgement is a reading of
the lines, and the fourth review showed that the first one refused real
documents: a listing of 4,200 lines of `print(f"user {name}")` was refused,
because every `{word}` counted 4,096 bytes whether or not it named anything
and whether or not it was substituted there.

So the reading now counts what a reference could really add, and only where
it could be added:

- a name an entry gives a value counts the longest value any entry gives it
  (continued lines included, at most 4,096 bytes); a name set by
  `{set:…}` or `{counter:…}` counts what that sets;
- a name the parser has before the document begins (its built-in and the
  ones this renderer sets) counts its value, asked of a parser set up as
  for the parse;
- the attributes the header gives (`doctitle`, `author`, `email`, the
  revision and the rest) count the longest of the title, author and
  revision lines, not of every line before a blank one;
- any other name is never set, stays as written, and counts nothing;
- lines a conditional certainly leaves out count nothing, nor do listing,
  literal, comment and passthrough blocks whose attribute lines say nothing
  of `subs`.

The reading must never count less than the parser substitutes, or the bound
is gone, so each rule leans towards counting:

- A name is taken as maybe set if any line of the document, anywhere, could
  set it.
- Conditionals are followed as the parser's preprocessor follows them: line
  by line, with its stack, its directive pattern, and its rule that nothing
  inside a `////` comment block is a directive. A conditional is left out
  only when that is certain: `ifdef` of names nothing could set, `ifndef` of
  names the parser has and nothing could unset.
- At an `ifeval`, a conditional in doubt, or an attribute line naming
  `comment` (whose paragraph or open block the preprocessor reads raw), the
  reading stops judging: every line from there on is kept, and counted at
  the most any of them could cost.
- A delimiter opens a block only at the start of a block (after a blank
  line, the start of the document, a closed block, or attribute and title
  lines that are themselves at the start of one), never inside a table, and
  only if it closes before the block around it does; it closes at the first
  line that matches it once trailing spaces are dropped. A block never
  closed is not left out, and a delimiter the reading cannot place stops
  the judging as above.
- The parser keeps some text more than once: a section title, a block title
  and the lines under them up to eight times, a table's cells twice (an `a|`
  cell is parsed again, entries included). A reference there counts that
  many times.

The parser has no hook to count or stop its own substitution, so bounding
it in the parser itself would mean changing the parser; the reading is the
only place the count can be made today. Counting the parser's output after
the fact, as the 1 MiB check does, comes too late, since the memory is
already taken. A property test holds the reading to never counting fewer
entries or references than the parser takes, on documents built from
blocks, delimiters, tables, titles, conditionals and comments in any order.
It ran 50,000 cases twice; the counterexamples it found along the way are
kept in `proptest-regressions/`.

A document the reading puts past 16 MiB is refused unparsed. A real
document comes nowhere near it: the 1 MiB counted after mapping is the
limit one meets. The reference has no such limit, so this is a difference
put to the user.

**D18. A document has at most 2,000 attribute entries.** The parser's memory
grows with the attributes defined times the entries in the body that follow
a block (asciidoc-parser#1463): 2,000 entries took 410 MB, 4,000 took
1.58 GB, and it is quadratic, so the count has to be made before parsing
too. It is made by the reading of D17: an entry inside a listing, literal,
comment or passthrough block, or under a conditional that certainly leaves
it out, is not an entry and is not counted, whatever its attribute lines
say; everywhere else a line of the form counts. The fourth review found a
document of 1,100 listings of `:attr-N: value N`, 500 such lines in a
comment and 500 under `ifdef::never[]` refused for "2100" with no entry at
all. The highest count among 1,244 real documents the reviewer rendered was
244. A document with more than 2,000 is refused naming the limit. The
reference has no such limit; a difference put to the user.

**D20. A font limit is a theme limit.** A document theme whose catalog
passes 1,024 families or 256 font files is reported, naming the theme and
the limit, and the default theme is used, as for the limits of D1 and D11; a
section theme that passes one stops the render, as there. What the refused
theme read does not count against the default. The limit of 256 faces is
met only once the document is set, when no other theme can be chosen, and
still stops the render; no theme can reach it today, because a document
sets text in the families of roles, which are not honoured, and the base,
heading and code families.

**D19. Combining marks doubled in the text layer are the engine's.** `J̌`
(J and U+030C) extracts as `J̌ J̌`. The minimal source
`A J\u{30C} b` compiled by Typst 0.15.1 into a PDF by typst-pdf 0.15.1 and
krilla 0.8.2, with no set rule, does the same: the mark is drawn as a glyph
of its own in a run of its own, and the ToUnicode map gives both the base
glyph and the mark glyph the whole cluster, `<004A030C>`. `é`, which the
font composes into one glyph, is right. Nothing of ours is between the
source and that map, so it is reported upstream, not fixed here.

## Limits measured

Measured with the budget's own counters, each theme loaded alone (values,
terms, bytes):

| Theme | Values | Terms | Bytes |
|---|---|---|---|
| base | 119 | 17 | 2,933 |
| default | 266 | 164 | 10,499 |
| large-print | 298 | 203 | 11,954 |
| default-for-print-with-font-fallbacks | 294 | 169 | 11,415 |
| chronicles | 301 | 172 | 11,788 |
| chronicles-dark | 368 | 180 | 13,936 |
| RISC-V | 578 | 269 | 22,577 |

The limits per render are 200,000 values, 200,000 terms and 16 MiB
(16,777,216 bytes): 346, 743 and 743 times the largest theme measured, the
RISC-V theme, so that eight themes of its size have more than forty times
the room they need. A test holds every theme that ships under a hundredth of
each limit. At the limits, the hostile cases measured end in under 0.1 s and
40 MB, the rest of the render included.

### Every place input decides the cost

The third review's sweep. Each row is a place where a theme, a document or a
file beside them decides how much time or memory a render takes, the bound
that applies, and the worst case built from a small document and files
beside it, timed with the release build under a 3 GB limit, before this
review's fixes (tree 35d760b5) and after.

| Place | Bound | Worst case built | Before | After |
|---|---|---|---|---|
| Theme files | 1 MiB a file, 32 files a theme, 64 levels | earlier rounds | - | refused at once |
| Applications of theme files | 256, and 8 MiB of theme text | 31 `!important` copies of a large file | 56 s | under 0.1 s, reported |
| YAML of a theme file | 100,000 events, 4 MiB of text once aliases repeat | 100 KB standing for 4.8 GB | killed past 3 GB | under 0.1 s, reported |
| Applying themes | 200,000 values, 200,000 terms, 16 MiB stored | 5 KB of aliases, 7 section themes × 31 | 502 s | under 0.1 s, 40 MB, reported |
| Contents leader | 100 characters | 450 KB of dots | past 5 GB | reported, shipped value used |
| Families in catalogs (D15) | 1,024 a render, section themes included | 24,000 families naming one file | 2.46 s, 2.29 GB | 0.04 s, 31 MB, refused |
| The same in section themes | as above | 8 section themes × 24,000 families | killed past 3 GB at 4.3 s | 0.05 s, 32 MB, refused |
| The same, an author's font | as above | 8 × 24,000 families naming `f.ttf` | killed past 3 GB at 4.0 s | 0.07 s, 39 MB, refused |
| Font files | 256 files, 32 MiB each, 128 MiB together, each read and parsed once | 257 files | - | refused at the 257th |
| Faces given the engine | 256 (64 families in four styles) | 1,000 families × 4 styles, 65 used | 0.40 s, 400 MB | 0.04 s, 30 MB |
| Fallback families | 16, the rest reported | 20 named | - | first 16 used |
| Images, logos, backgrounds, running content a theme names | none needed: none is read | - | - | - |
| Page geometry and type size | none: pages grow with the document | 5 KB at a type size of 1000 | 751 pages, 0.10 s, 74 MB | the same |
| | | 50 KB at a type size of 1000 | 7,501 pages, 0.81 s, 382 MB | the same |
| | | margins that leave no width | refused | refused |
| Text from attribute references (D17) | 1 MiB beyond the source; 16 MiB judged from the lines before parsing | 15 KB, 2,000 references to 4 KB | 4.34 s, 2.59 GB | 0.05 s, 39 MB, refused |
| | | 66 KB, 20,000 references | killed past 3 GB at 34 s | 0.03 s, 8 MB, refused |
| | | 1 MB, 330,000 references | killed past 3 GB at 4.4 s | 0.04 s, 8 MB, refused |
| | | 64 KB, 1,000 references to a 54 KB title | killed past 3 GB at 19 s | 0.02 s, 8 MB, refused |
| | | 17 KB, 4,080 references, under 16 MiB | killed past 3 GB at 14 s | 0.08 s, 62 MB, refused |
| | | 5 KB, 240 references, just under 1 MiB | 1.00 s, 333 MB | the same, rendered |
| Attribute entries (D18) | 2,000 | 4,000 after paragraphs, 70 KB | 1.12 s, 1.58 GB | 0.03 s, 8 MB, refused |
| | | 2,000 after paragraphs, 34 KB | 0.32 s, 409 MB | the same, rendered |
| | | 1,998 entries and 240 references | 1.16 s, 421 MB | the same, rendered |
| Attribute values built of references | 4,096 bytes a value (secure mode) | `{a5}` ten times `{a4}`, six deep | 0.03 s | the same |
| Conditionals | 16 rounds of settling | 3,000 conditionals | 0.10 s | 0.12 s |
| | | 1,998 conditionals around entries | 1.00 s, 333 MB | the same |
| Blocks inside blocks | 32 levels (parser), the rest reported | - | - | - |
| Inline formatting inside itself | none needed | 2,000 levels of `*_` | - | 0.08 s, 45 MB |
| One word of 200,000 characters | none needed | 200 KB | - | 0.14 s, 86 MB |
| A document's own text | none: linear, about 530 bytes a byte | 3.8 MB of prose | 1,388 pages, 4.35 s, 2 GB | the same |
| Includes, file macros, URLs | none is read (secure mode) | - | - | - |
| Reports | one a construct, linear in the document | - | - | - |

What the table leaves: a document's own text costs memory in proportion to
its length, about 530 bytes of memory to a byte of source, so a document of
5 MB needs about 3 GB. That is not amplification: the cost is in what the
author wrote, as it is in the reference.

Many small blocks cost more than prose: 50,000 two-line listings, 1.25 MB,
pass 3 GB with or without this change, braces or none, so that is not a
cost the reading adds or could bound. It is left for a change of its own.

### The fourth review

The reviewer's cases, with the release build under a 3 GB limit, before
(tree d0935a6) and after:

| Case | Before | After |
|---|---|---|
| 4,200-line `[source,python]` listing of f-strings and URL templates, 162 KB | refused, 16 MiB | 1.34 s, 119 MB, rendered |
| A listing of 4,200 lines `{x}` | refused, 16 MiB | 0.19 s, 58 MB, rendered |
| The same, 4,097 lines | rendered, 0.18 s | the same |
| A 20,000-character `:description:` and 900 lines `url /users/{id}` | refused, 16 MiB | 0.07 s, 40 MB, rendered |
| No header, a long first line, the same listing | refused, 16 MiB | 0.18 s, 45 MB, rendered |
| 1,100 listings of `:attr-N:`, 500 in a comment, 500 left out | refused, 2100 | 0.25 s, 125 MB, rendered |
| A document theme of 24,000 families | refused | reported, default theme used |

Every hostile case of the third review is still refused, in 0.10 s or less,
and so are references in a listing whose subs include attributes, in an
`a|` cell, and under an `ifeval`, about 1 MB each.

## Dependencies, boundaries

No new dependency, so the architecture guard sees nothing new. The sandbox
boundary is widened (D9), never narrowed. The injection boundary is touched
by D5 (a caption is content, through `string_literal`) and D7 (a constant).
Determinism: D1's shelf is ordered; D6 reads positions the engine computed
and walks boxes in their number order.
