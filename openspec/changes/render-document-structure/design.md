## Context

See `proposal.md` — Why. The facts below were checked against the pinned
dependencies (`asciidoc-parser` 0.31.3, MIT; `typst` / `typst-library` 0.15.1,
Apache-2.0 — both already in `Cargo.lock`, neither changes) and against the
binary built from `main` at `a371390`. Anything not checked is marked
**unverified**.

**What the renderer does today with each tier-2 construct** (probed by rendering
a sample of each and reading the skipped report and the PDF text):

| Construct | Today |
|---|---|
| `[#id.role%opt]` on a paragraph | role reported; ID and option dropped silently |
| `[#id.role]` on any other block | role reported on lists only; everything else dropped silently |
| `[#id]` / `[[id]]` on a section | dropped silently |
| `:sectnums:` | ignored silently |
| `:doctype: book` + `= Part` | ignored; the part is clamped to level 1 by `clamp_level` in `parser.rs` and set like a chapter |
| `[appendix]`, `[glossary]` section | style ignored silently; a `[glossary]` *list* is reported as `list style "glossary"` |
| Author and revision lines | ignored silently; neither reaches the page |
| `= Title: Subtitle` | set as one title, separator included |
| `:toc:` | ignored silently |
| `toc::[]` | reported as `table of contents` |
| `:doctype: manpage` | ignored silently |
| `[#id]#span#` | dropped by design (`inline.rs`: "An id is deliberately dropped") |

**What the parser exposes** (read in `~/.cargo/registry/src/*/asciidoc-parser-0.31.3`):

- `SectionBlock::section_number() -> Option<&SectionNumber>`, with
  `components()` and `appendix_letter()`. Numbers are assigned in document
  order, honour `sectnumlevels` (default 3) and the `sectnums` attribute being
  toggled mid-document (`FLEXIBLE_ATTRIBUTES = ["sectnums"]`), and skip
  discrete headings and level 0 (`section.rs`, `sectnums_active`).
- `SectionBlock::section_type() -> SectionType::{Normal, Appendix, Discrete}`.
  Only `appendix` is distinguished; other special styles are visible only as
  `declared_style()`. An appendix root always gets a letter from the
  `appendix-number` counter and a `caption()` of `"{appendix-caption} {letter}: "`
  (default caption `Appendix`), whether or not `sectnums` is set.
- `SectionBlock::level()` returns 0 for a book part.
- `Header::subtitle()`, `Header::main_title()`: **strings**, partitioned from the
  substituted title at the last `"{title-separator} "` (default `": "`). There
  is no inline tree for either half; `Header::title_inlines()` is the tree of the
  whole title.
- `Header::authors() -> &[Author]` (`name()`, `email()`) and
  `Header::revision_line()` (`revnumber()`, `revdate()`, `revremark()`): all
  `&str`, no inline tree.
- `Document::toc_mode()` (`Disabled`, `Auto`, `Left`, `Right`, `Top`, `Bottom`,
  `Preamble`, `Macro`), `toc_levels()` (default 2), `toc_title()` (default
  `Table of Contents`), and `Block::Toc` for the macro.
- `Document::attribute_value("doctype")`.
- `IsBlock::roles()`, `options()`, `anchor()`, `attrlist().id()`. For a section,
  `IsBlock::id()` **falls back to the generated ID**, so it cannot tell an
  author's ID from the parser's; `attrlist().id()` and `anchor()` can.
- `Styled::id` on an inline span.
- Built-in defaults: `appendix-caption` = `Appendix`, `version-label` =
  `Version`, `toc-title` = `Table of Contents`. No `chapter-signifier` default
  exists, and the source says `partnums` is not modelled.
- `Document::attribute_value`, `has_attribute` and `is_attribute_set` report
  the document's **final** attribute state, not the value at a given block.
  `attribute_value` returns `InterpretedValue::Unset` both for an absent
  attribute and an explicitly unset one; `has_attribute` is documented as true
  "whether or not it is set", so `has_attribute && !is_attribute_set` is the
  explicit unset (read from the rustdoc in `document/document.rs`; a test pins
  it).
- **Where the parser departs from Asciidoctor:** `sectnums_active` has no style
  check, so with plain `:sectnums:` a `[glossary]`, `[preface]` or other
  special section takes a number and the sections after it count on from it.

**What Asciidoctor and Asciidoctor PDF do** (read in their `main` branches,
December 2026). Where the two renderers differ from the parser, this change
follows Asciidoctor PDF.

- `asciidoctor` `parser.rb`, `initialize_section`: a section with a style other
  than `abstract`-in-a-book or `sectN` is **special**, and a level-0 special
  section becomes level 1. A special section is numbered only if it is an
  appendix, or if `sectnums` is `all` — then, in a book, a level-1 one is
  numbered as a chapter. With plain `sectnums`, a non-special section at level
  1 or deeper is numbered, but a section nested in a special section (which
  inherits `special` from its parent, `section.rb`) is numbered only if its
  parent is. In a book, a level-0 section is a part, numbered when `partnums`
  is set, independently of `sectnums`. Under `manpage`, a section titled
  `Synopsis` is special. `[abstract]` in a book is an ordinary chapter.
  `sectnums` is read at the section's position.
- `asciidoctor` `abstract_block.rb`, `assign_numeral`: an unnumbered section
  consumes no number. An appendix takes its numeral from the `appendix-number`
  counter (`A`, `B`, …) and the caption `"{appendix-caption} {letter}: "`, or
  `"{letter}. "` when `appendix-caption` is unset. Chapters take theirs from
  one `chapter-number` counter, so chapters are numbered across parts, not
  per part. Parts are numbered in roman numerals.
- `asciidoctor` `section.rb`, `sectnum`: a number prints with a trailing
  period (`1.`, `1.1.`, `A.1.`), which settles what was unverified here.
- `numbered` is not a block option: `parser.rb` treats it only as a legacy
  alias of the `sectnums` attribute.
- `asciidoctor-pdf` `ext/asciidoctor/section.rb`, `numbered_title`: a section
  is set with its number only when it is numbered, has no caption and its
  level is within `sectnumlevels` (default 3). In a book, a numbered level-1
  section's heading is `Chapter 1. Title` — the `chapter-signifier`, `Chapter`
  when the attribute is unspecified and nothing when it is explicitly unset —
  and a numbered part's is `Part I: Title` (`part-signifier`, same rule,
  `Part`). The table of contents uses the form without the signifier
  (`1. Title`, `I: Title`); the heading and the PDF outline use the form with
  it (`converter.rb`, `TitleStyles` and `add_outline_level`). Articles get no
  signifier. An appendix uses its caption, never a signifier.
- `asciidoctor-pdf` `converter.rb`: the table of contents is set at the top
  for any `toc` placement other than `macro` and `preamble`, so `left` and
  `right` become top. A `preamble` placement is set only from
  `convert_preamble`, so a document without a preamble gets no table of
  contents. For `manpage` with `manpurpose` set, a "Name" section is generated
  (`generate_manname_section`); otherwise the document is laid out like any
  other.

**What the engine offers** (`typst-library` 0.15.1): `outline` takes
`title: Smart<Option<Content>>`, `depth: Option<NonZeroUsize>` and a `target`
selector defaulting to headings; `heading` takes `level: NonZeroUsize`,
`outlined` and `bookmarked`. The emitter already emits discrete headings with
`outlined: false, bookmarked: false`.

## Goals / Non-Goals

**Goals:**

- The page matches Asciidoctor PDF: the numbers, captions and signifiers a
  document gets are the ones Asciidoctor PDF would print for it.
- The AsciiDoc rules that decide them stay in the AsciiDoc adapter. The domain
  and the emitter receive finished model values and know nothing of
  `sectnums`, special sections or signifier attributes.
- Every structural decision — which page a part or chapter starts on, where the
  title page ends — is made in the domain planner, where it can be tested
  without the engine.
- Everything this change does not honour is reported, closing the gap between
  the inventory's promise and the renderer's behaviour.

**Non-Goals:**

- Carrying IDs into the model. They are reported, not stored (proposal,
  Non-goals).
- Theme settings for how the header, title page or table of contents *look*.
  Sizes and spacing are emitter constants beside the existing `TITLE_SCALE`, as
  heading sizes are today. What they *contain* is a setting (D11).

## Decisions

### D1 — One change for seven rows; the ID rows wait for tier 3

See the proposal's *Scope* section. The test for coherence was whether a
construct changes the `Document`/`Section` model and whether it can be tested
without the others; the seven document-structure rows fail the second test
together, and the two ID rows fail the first.

### D2 — Section numbers are computed in the AsciiDoc adapter, by Asciidoctor PDF's rule

`adocpdf-core` gains `SectionNumber`: a non-empty sequence of positive
components, with an optional leading label for an appendix's letter. It
validates on construction. It prints itself (`1.2.`, `A.1.`, always with the
trailing period Asciidoctor's `sectnum` prints); the planner composes it with
the heading's text, and the emitter passes the result through
`markup::string_literal`.

**The numbers are not copied from the parser.** The parser numbers special
sections and counts on from them (Context), which Asciidoctor PDF does not. So
`adocpdf-asciidoc` computes the components itself, in one pass over the
sections in document order, applying the rule quoted in Context:

1. A section is a **candidate** for a number where `sectnums` is on when it is
   reached. `sectnumlevels` is no part of that: a section too deep to show its
   number is counted, and the number shows again if the document raises the
   depth. The first version took the parser's answer to both questions, which
   uses the depth the document *ends* with.
2. A candidate is **numbered** unless it is special — a styled section, a
   section nested in a special section, or under `manpage` the `Name` section
   the document opens with or `Synopsis` — and is
   neither an appendix nor numbered by `sectnums` being `all`. A section nested
   in a special section is numbered only if its parent is.
3. A numbered section takes the next number among its numbered siblings;
   chapters (level 1 in a book) count across the whole book, parts included.
   An unnumbered section consumes nothing.
4. An appendix takes a letter (D14) and a caption (D3) and counts as numbered
   for rule 2, so its subsections become `A.1.`. An `[abstract]` section of an
   article is counted too and shows no number, in its heading or in the
   contents, which does not list it.
5. A special section written at level 0 is at level 1, as in Asciidoctor, and
   the level-1 sections the parser nested in it are its siblings. This is how
   a book with parts sets an appendix beside them. The parser does not letter
   such an appendix, so from the first one on the adapter counts the letters
   itself, from A.

Asciidoctor PDF sets the `Name` section itself, unnumbered, in place of the
one it takes out of the document (found by rendering one); leaving the written
one unnumbered gives the same page.

6. A section at level 2 or deeper directly under a numbered part takes the
   part's numeral in front (`I.1.`, and `I.1.1.` below it), as in Asciidoctor
   PDF, and is counted afresh in each part.

Three outcomes differ from Asciidoctor, and the user has confirmed each: a
numbered section inside an unnumbered one, a subsection of a nested appendix,
and a book's `[sect1]` chapter. `docs/asciidoctor-pdf-differences.md` has the
examples and the reasons (D19).

The parser's own components are not read at all.

**Why the adapter, not the domain.** Which sections are special, what
`sectnums: all` means and when a section is a chapter are the AsciiDoc
language's rules. The domain must not know AsciiDoc, and the adapter is the
ring that already translates the parser's output into the model, so the rule
lives beside the mapper, as a pure function over the mapped section tree with
its own unit tests. The model still receives a finished `SectionNumber`.

**`sectnums: all` is read from the attribute entries, by position.** The first
version of this design read it from the final attribute state. That cannot
work: the parser fills a bare `:sectnums:` in as `all`, so `attribute_value`
gives the same answer for both. The entry itself keeps the difference
(`Attribute::value()` is `Set` for the bare form), and entries in the body are
blocks the mapper walks past in order, so the value is also right at every
point of a document that switches it.

**Alternative rejected: the engine's `numbering`.** Typst could number headings
itself, but then the engine chooses the number — the argument the list
positions already settled — and it knows nothing of `sectnums` being switched
off mid-document, of special sections or of a document-set `appendix-number`.

**Alternative rejected: following the parser.** It is the implementation that
already exists, but after a `[glossary]` section it prints `2.` where
Asciidoctor PDF prints `1.`, and the project's rule is to match Asciidoctor
PDF. The divergence is drafted as an upstream issue (tasks.md, 3.6) so the
correction can eventually move to where it belongs.

### D3 — An appendix shows its caption, its subsections their number

The appendix root's heading is set as the parser's `caption()` followed by the
title, and the caption is not combined with a number: `Appendix A: Title`,
never `A. Appendix A: Title`. The word is the one that holds where the
appendix **ends**: Asciidoctor gives a section its caption when it is added to
its parent, after everything in it has been read. Its subsections carry their `SectionNumber`
(`A.1.`) when `sectnums` is on (D2). The caption comes from a document
attribute, so it is **content**: it is read with `map_plain_text`, as an
attribution is, and modelled as `InlineText` on the section, never as part of
the number. An appendix is captioned whether or not `sectnums` is set, and
never carries a chapter signifier (D10).

With `:appendix-caption!:` Asciidoctor sets the caption `A. ` (Context).
The parser's `caption()` does the same, and a test pins it.

### D4 — A part is its own block, and the engine's levels shift under it

`Block::Part(Part)` holds a heading, an optional theme and the chapters inside
it. It is not a `Section` with level 0 because `HeadingLevel` is 1–6 by
construction, and widening it would let a level-0 section appear in an article,
where it means nothing. The mapper produces a part only under `book`; under any
other doctype a level-0 section keeps today's behaviour (clamped to level 1).
What the parser produces for a level-0 heading in an article is
**unverified**; the existing clamping covers whatever it is. A part also
carries an optional number and signifier (D10).

The engine has no level 0, so a part is at outline depth 1 and a heading's
outline depth is one more than that of the heading it is under. The depth is on
the plan item, computed in the domain, so the emitter does not have to know
whether the document has parts.

A second version added one to the level inside a part instead. That left a hole
wherever the source skips a level, and the engine fills a hole by moving the
heading under whatever came before it: a `===` opening the document went inside
the table of contents' title. Nesting has no holes, and it also sets the
sections of an article under the level-0 heading they follow, as Asciidoctor
PDF does.

The first version of this design shifted every heading in a document with
parts. A preface or an appendix beside the parts would then have been nested
under whichever part came before it, or under nothing. Asciidoctor PDF nests by
what holds what, so a chapter beside the parts is beside them in the outline.
Its size on the page does not change: that follows the level.

### D5 — Book layout is planned, not emitted

Under `book`, the planner:

1. plans the header as a title page followed by a page break;
2. plans a page break before every part and every level-1 section (chapter);
3. **merges** that break with a theme transition at the same point: when the
   section's theme forces a page break, the chapter break is not planned
   again, so a chapter that changes geometry starts on one new page, not after
   a blank one.

`LayoutPlan::forced_page_breaks` goes on counting the breaks theme changes
force, which is what the command line reports it as. A chapter's own break is
an ordinary `Break` in the plan, and is not planned where a theme change has
already made one.

The alternative, emitting `pagebreak(weak: true)` in the emitter, would make
the rule invisible to the domain tests and leave `LayoutPlan::forced_page_breaks`
wrong. The plan is the place that already answers "where does a page break".

### D6 — The header: authors and revision as plain text, the subtitle from the tree

`Document` gains `subtitle: Option<InlineText>`, `authors: Vec<Author>`
(name, optional email) and `revision: Option<Revision>` (number, date, remark,
each optional). Authors and revision have no inline tree upstream, so they are
read with `map_plain_text`, as the attribution and the `:doctitle:` title are.
The parser's strings are already unescaped, because the registered
`PlainTextRenderer` writes characters rather than entities, so
`Author::name()` is used as it is (a test with `&` pins it). The revision is
read from the revision line and the header's `revnumber`, `revdate` and
`revremark` entries, whichever is later. Its label (`Version`) is
the `version-label` attribute, content again. None of this is set without a
title, as in Asciidoctor PDF.

**What is printed follows Asciidoctor PDF** (revised after review; the first
version set the whole header under an article's title). Without a title page it
prints the title as written, subtitle and separator included, and nothing else.
So the model keeps the whole title and, beside it, the two parts; the planner
picks. Nothing is reported for the authors and revision an article leaves out:
it is the documented behaviour, and `:title-page:` shows them.

**The subtitle is split from the title's tree, not taken from the string.**
Taking `main_title()` would throw away formatting the title path currently
keeps (`= A *Bold* Title` is bold today). `Title` finds the last text node, at
any depth, with the separator in it and cuts there. A span the cut falls in is
set on both sides of it (`= A *b: c* d` is "A **b**" over "**c** d"). An empty
separator divides nothing.

Two earlier versions took the parser's two strings, to check the cut or where
the separator was inside a span. Both lost formatting or put a character
reference on the page as it was typed.

This does not read structure back out of a string. The tree is still the only
source of structure, and the separator is text the language itself defines as
the divider, found in a text node.

### D7 — The table of contents is a block the adapter places

`Block::Contents(TableOfContents { title: InlineText, depth })` is positioned by
the mapper:

| `toc_mode()` | Position |
|---|---|
| `Auto`, `Left`, `Right`, `Top`, `Bottom` | first body block, and recorded on it as being set before the body |
| `Preamble` | after the preamble's blocks; nowhere, and reported, without a preamble |
| `Macro` | where `Block::Toc` appears |
| `Disabled` | nowhere |

A `toc::[]` that opens the body stands where an automatic contents would and
is not one: it is in the body, and the page count starts at it. So the block
says which it is, rather than the planner working it out from its position.

**The preamble** is everything before the first section. A discrete heading
does not end it. There is one if the document has a title, or if it is a book
that does not open with an abstract.

**Placing the contents settles the headings it lists.** Asciidoctor PDF reads
the signifiers and `sectnumlevels` when it draws an entry and keeps the text
for the heading. So for a heading the contents lists, they are what holds
where the contents is placed, and for any other, what holds at the heading.

A `Block::Toc` under any mode but `Macro` is reported as today. So is every one
after the first, and the request itself in a document with no sections:
Asciidoctor PDF sets one table of contents at most, and none when there is
nothing to list. What a macro says about its own table (`toc::[levels=1]`, a
block title above it) is reported, because Asciidoctor PDF reads only the
document's settings. The side-column
modes become `Auto` because a page has no side column; Asciidoctor PDF does
the same (Context). Where `Preamble` is asked for and the document has no
preamble, **no** table of contents is set, as in Asciidoctor PDF, and the
request is named in the skipped report so the absence is not silent.

Each entry shows a heading's **table-of-contents form**: its number or caption
and its title, without a chapter or part signifier (D10).

The depth is a level from 0 to 5, zero listing a book's parts alone, as
`:toclevels: 0` does in Asciidoctor PDF. The parser reads zero as one, so the
adapter reads the attribute itself for that case.

The planner decides what each heading's entry is, or that it is too deep to
have one, and the emitter marks the latter `outlined: false, bookmarked: true`.
The engine's `outline` is given no depth: it counts outline depths, and those
are one more than the level only inside a part (D4), so no one number would be
right for a document with chapters both in parts and beside them. The engine
computes page numbers. Under `book`, and after a title page, the contents sit on
their own page(s) (D5).

The contents' title is a heading of its own, in the PDF outline and not in the
contents, as in Asciidoctor PDF, and set at the size of a first-level section.

**An entry reads differently from its heading** (`1. Title` against
`Chapter 1. Title`) by carrying the entry on the heading as its `supplement`,
built like any other text, which an `outline.entry` show rule scoped to this
one outline sets in place of the heading's body. The spike that settled this
also showed the rule is needed regardless: the engine's own entry repeats the
heading's content, its size included. The supplement is what a reference would
print, and this renderer makes none; tier 3 has to keep that in mind.

**Discrete headings needed a depth too.** The engine takes a heading that is
left out of the outline to contain the deeper ones after it, and moves them up
a level. A `[discrete]` heading at level 1 inside a part, or a subsection,
therefore pulled the sections after it out of their parent. The planner now
gives it a depth of at least one below the heading it is under.

### D8 — Doctype

`Document` gains `Doctype::{Article, Book}`, read from
`attribute_value("doctype")`. The model has no third value: nothing in the
domain would treat one differently.

- **`manpage`** is laid out like an article and reported
  (`doctype "manpage"`). What Asciidoctor PDF adds to the article layout — the
  "Name" section it generates from `manname` and `manpurpose` — is deferred to
  **tier 5**, beside the other generated section, the index. Until then
  `manname`, `manpurpose` and `manvolnum`, where set, are each reported as
  unsupported, because they are content Asciidoctor PDF would have printed.
  The one manpage rule that changes numbering — a `Synopsis` section is
  special — is applied now, in D2, because the numbering pass is where it
  belongs and leaving it out would print a number Asciidoctor PDF does not.
- **`inline`** is laid out like an article and reported. It never gets special
  handling: it is the doctype for converting a single paragraph into an
  embeddable fragment, which a paged PDF has no use for, and Asciidoctor PDF
  gives it none either.
- Any other value is reported by name and laid out like an article.

The inventory's Doctype row is therefore `partial (tier 5)`: `article` and
`book` are honoured; `manpage` is laid out but its Name section is not
generated; `inline` is laid out as an article by design.

### D9 — Reporting what is not honoured

The mapper reports, at the block's location, until tier 3 gives IDs something
to link to:

- an **explicit** ID — `attrlist().id()` or `anchor()`, never `IsBlock::id()`,
  which returns generated section IDs;
- every role on a block or section other than the paragraph roles already
  honoured;
- every option, except those a test shows the parser already applied (for
  example, whether `%hardbreaks` is applied upstream is **unverified**);
- every block style nothing acts on: `abstract` on a paragraph or an open block,
  whose look is left to a later change, `partintro`, a name that is not known;
- an attribute list, a title or an attribute entry in a list item with no block
  after it to apply to (design D18).

**Every explicit ID is reported, one entry each.** Nothing visible is lost when
an ID is dropped, but the project's rule is that nothing is dropped without a
report, and the inventory already promises one. It also matches the separate
change `report-span-ids-and-options`, which reports an inline span's ID and
options through `Frame::Unsupported`; this change does not re-implement that,
and relies on it having landed (tasks.md, 1.2).

`numbered` is not an option (Context), so no `%numbered` exemption is needed.

**An anchor at the end of a section title** (`== Title [[id]]`) is stored by the
parser in the same field as a generated ID. The parser has already cut it from
the title, so what follows the title on its line, if it opens with `[[`, is an
anchor the parser recognised: the decision is the parser's and only the name is
read from the source, for the report.

**Known gap:** of what stands above the document title the parser exposes one
ID and the roles. A second ID and every option are lost before this renderer
sees them, and the inventory says so.

### D10 — Chapter and part signifiers, as Asciidoctor PDF prints them

In a book, a numbered chapter's heading reads `Chapter 1. Title` and a numbered
part's `Part I: Title`. The table of contents reads `1. Title` and `I: Title`;
the PDF outline uses the heading's form. An article never has a signifier, nor
does an appendix, an unnumbered chapter or an unnumbered part.

- **The label is content.** `chapter-signifier` and `part-signifier` are
  document attributes, and their defaults `Chapter` and `Part` are words the
  reader sees. All of them reach the markup through `markup::string_literal`,
  like any other text, and the injection tests gain a hostile signifier.
- **The AsciiDoc rule stays in the adapter.** The adapter decides the label:
  the attribute's value when set, the default when it is unspecified, none
  when it is explicitly unset (`:chapter-signifier!:`, read with
  `has_attribute` as in Context). The default words are literals in
  `adocpdf-asciidoc`, because "unspecified means `Chapter`" is an Asciidoctor
  PDF rule, not a domain one. The model gains `signifier: Option<InlineText>`
  on `Section` and on `Part`; the domain carries it and never invents one.
- **Part numbers.** `asciidoc-parser` does not model `partnums`, so the adapter
  numbers parts itself when `partnums` is set, in order, independently of
  `sectnums` (Context). `Part` gains an optional number, a positive integer the
  model validates; the emitter formats it in roman numerals (`I`, `II`) with
  the colon Asciidoctor PDF prints, and passes the result through
  `markup::string_literal`.
- **Which form goes where** is decided by the planner from model values only:
  the heading item carries the formal text (signifier, number, title) and the
  table-of-contents form (number, title); the emitter sets each where it
  belongs (D7).

- **Which word** is the one that holds at the heading, or where the contents is
  placed if it lists the heading (D7).

**Alternative rejected: leaving the signifier out until the parser or a theme
defines it.** That was this design's first answer. It prints a heading
Asciidoctor PDF does not, and the label is a document attribute rather than a
theme setting, so the document already says what it is.

### D11 — Document settings belong to the theme, and a document overrides them

`adocpdf-core` gains `settings.rs`. `DocumentSettings` is a field of `Theme`
with a default for each setting, and `Setting` is one override. `Document`
carries the overrides it makes, and the planner applies them, in order, to the
settings of the **default** theme, which is the document's own. A section's
theme has settings too, since it is a `Theme`, and they are never read:
`ThemeTransition` compares geometry and typography only, so they cannot cause a
page break either.

| Theme setting (Asciidoctor PDF's key) | Attribute | Default |
|---|---|---|
| `title_page` | `title-page` | a book has one |
| `title_page_authors_display` | `title-page-authors-display` | shown |
| `title_page_authors_content` (`name_only`, `with_email`, `with_url`) | `title-page-authors-content`, and the same with `-name-only`, `-with-email`, `-with-url` | `{author}` for each |
| `title_page_authors_delimiter` | `title-page-authors-delimiter` | `, ` |
| `title_page_revision_display` | `title-page-revision-display` | shown |
| `title_page_revision_delimiter` | `title-page-revision-delimiter` | `, ` |
| `page_numbering_start_at` | `page-numbering-start-at` | `body` |
| `running_content_start_at` | `running-content-start-at` | `body` |
| the footer | `nofooter`, `pagenums` | shown |

`title-page`, `notitle`, `nofooter` and `pagenums` are Asciidoctor's own
attributes; the rest are its theme keys with hyphens.

- **Precedence:** document attribute, then the document's theme, then the
  default. An invalid value is reported at its entry and the theme's stands.
- **`:title-page:`** with any value asks for a title page, as in Asciidoctor
  PDF, except `false`, which turns a book's off: Asciidoctor PDF's theme key
  takes that value and its attribute has no way to say it. A book without its
  title page prints no title, as there. `:title-page!:` does nothing there, in a
  book; here it is reported in one.
- **Author templates** are text with `{author}`, `{email}` and `{url}`, parsed
  into a closed set of pieces by a value object. Anything else in braces, and a
  template that names nothing of the author, is refused. The document writes
  `\{author}`, because AsciiDoc replaces an unescaped `{author}` with the first
  author before this renderer sees it, and the refusal of a template naming
  nothing catches exactly that mistake. Asciidoctor PDF's link macros in a
  template wait for tier 3: until links exist the template is refused and
  reported.
- The text in a template or a delimiter is content, joined to the author's name
  as inline text in the planner, and reaches the markup like any other text.

**Alternative rejected: settings on the plan's items.** The emitter would then
decide what an author line says, which is not a typesetting question.

### D12 — One page count, marked in the plan and computed once

`StartAt` is `cover`, `title`, `toc`, `after-toc`, `body` or a page of the body
counted from 1. The planner, which knows whether there is a title page and
where the contents are, turns it into a **place**: the first page, or a mark in
the flow after the break that is owed there, plus a number of pages to skip.
The fallbacks are Asciidoctor PDF's, checked by rendering each value, for the
count and for the footer, with and without a title page and with the contents
at the top, at a macro, at the preamble and absent: `cover` and `title` are the
first page, whatever is on it; `toc` without contents, and `after-toc` with the
contents at the top, are `body`; and an article without a title page has
nothing before its body, so every place is its first page.

An earlier version took `title` without a title page to be `toc`, and a test
held it to that. Rendering it showed otherwise, and the test was corrected.

**A footer asked for from the `cover`** starts at the body, a document with no
cover having no such page. The count then starts there too if it was to start
at the cover or the title page, or at a contents set before the body. That is
an oddity of Asciidoctor PDF, reproduced so that the numbers agree.

Pages from the mark on count 1, 2, 3; pages before it carry their physical
number in roman. The emitter writes one function, `folio`, that gives a page's
number from the mark's position, and the footer and the contents both call it.

**The PDF's page labels** come from the engine's page `numbering`, which can
only change at a page break and so cannot follow a mark that is *n* pages into
the body. The renderer sets them on the laid-out document instead: it asks the
introspector where the mark landed and gives each page the number `folio` gives
it. The labels exist whether or not there is a footer.

**The footer** is the engine's page footer, set once in the size and face of
the document's theme, so a section that changes typography does not change it.
It shows the same number, right on an odd one and left on an even one, from its
own mark on. Only `nofooter` and `pagenums` turn it off, there being nothing
else in it.

### D13 — The header is read from the header

The parser answers questions about a document's attributes with their state at
the *end* of the document, so an entry in the body rewrote the header, the
contents and the doctype. The mapper now folds the header's own entries into
`Attributes`, and everything fixed by the header is read from there: doctype,
the contents' mode and depth, the revision, `notitle`, `preface-title` and the
settings of D11. The mode is worked out from `toc`, `toc2`, `toc-placement` and
`toc-position` by the rule the parser itself applies.

A second `Attributes` starts as a copy and takes each body entry as the walk
passes it. What Asciidoctor PDF reads where a heading stands is read from that
one: `sectnums`, `sectnumlevels`, `partnums`, the two signifiers,
`appendix-caption` and `title-separator`, with the exceptions in D3 and D7.
`toc-title` is what the document says last, as there, and so are `nofooter` and
`pagenums`: the footers are drawn once the document is done. An entry that no
block follows is never carried out there, and does not count here.

An entry in the body that sets something only the header can is reported
(`attribute "toc" after the header`). Names are compared without case, as the
parser does.

### D14 — Appendix letters are counted here

The parser's letters stop at the first appendix it does not recognise, and
counting from A afterwards repeated some. The counter now lives in the mapper's
numbering: it starts after `appendix-number` and goes on from the last letter
issued, whoever issued it.

### D15 — A heading keeps its whole title and, beside it, its parts

`Title` in `adocpdf-core` is the whole inline text with an optional division
into main and subtitle. The document's title, a part's heading and a section's
all are one, and the split of D6 serves all three. A section's is divided only
where `[separator=…]` or `title-separator` names a separator, as in Asciidoctor
PDF, and once its number or caption is in front of it: with `:` as separator
`Appendix A: Extra` has "Extra" beneath "Appendix A". The engine's heading holds the whole title, which is what the outline
shows, and a show rule scoped to that one heading draws the two lines.

A separator in an attribute list above the document's title sets
`title-separator` for the whole document. The parser applies it and does not
say so, so it is read off the parts it divided the title into; one that the
title does not contain is missed. A `title` attribute in the header wins over
the title line, as in Asciidoctor.

### D16 — A skipped level is reported where Asciidoctor warns

Asciidoctor (`parser.rb`, `next_section`) warns where a section is deeper than
one level below what holds it. At the top of a document one level is expected,
and in a book level 0 as well. A special section other than an appendix, a
preface or an abstract expects none under it, so nothing in it is out of
sequence. A document with no title that opens with a section is not checked at
its top level.

The parser raises a warning of its own for this, and it was tried first.
Compared on nineteen documents it disagrees with Asciidoctor on seven: it warns
only for the first of several sections at the same wrong level, misses a first
section after untitled text, and warns about a section under an appendix
written at level 0, which is in sequence. It also names the parent's level as
the one expected. So the mapper checks as it walks, with the levels sections really
have, and reports at the heading's own line in Asciidoctor's words.

### D17 — Long sequences are grouped, not chained

Inline nodes are joined with `+`, which the engine parses as a tree as deep as
the sequence is long. Some 11,000 spans overflowed the stack and took the
process with them. Sequences longer than a fixed number are now joined in
groups of that number, recursively, so the depth grows with the logarithm of
the length. Shorter ones are written as before.

**Known limit:** the engine stops at a fixed depth of nested show rules, and
the contents uses some of it, so a `toc::[]` inside 30 nested blocks fails to
render where a paragraph there would not. The parser itself gives up a few
levels further in. Setting the contents without the engine's own outline
element would gain a little and lose what a screen reader is told, so it is
left.

### D18 — The source is corrected before one parse

The parser and Asciidoctor do not agree on every line of a list. Three examples:

- A title or an attribute list after a blank line begins a new list. After a
  block attached with `+` the parser goes on with the same list, and the title,
  `[start=…]` and the style are lost.
- An indented paragraph in an item goes on to a blank line or a `+` line before
  items are looked for, and what comes after an attribute list in those lines
  is parsed as blocks of the item. So `* a`, `+`, ` literal`, `[square]`, `* b`
  puts a square list inside `a`. The parser ends the paragraph too early.
- A paragraph declared as code (`[source]`, `[listing]`, `[literal]`) goes on to
  a blank line, a `+` line or the next item of any list around it, and an
  attribute list or a title on the way is code. The parser takes items into it.

Outside lists they disagree on a `[comment]` paragraph. In Asciidoctor it ends at
an attribute list and at the beginning of a delimited block too, and the parser
drops everything to the next blank line.

**What is done.** The `reading` module finds where Asciidoctor ends each item,
and each block in one, by its rules for reading lines. It then writes the lines
so that the parser ends them in the same places, and the parser reads the whole
document once. It can:

- add a line: a `+`, a blank line, the fences of a code, literal or verse
  block, or the delimiters of an example block that holds an item's lists
  together and that the mapper takes out again;
- drop a line: a `+`, a blank line, a comment, or something declared about a
  block that does not come, which is reported;
- take the same indentation off every line of a paragraph, as Asciidoctor does;
- mark a line as text that the parser would take for something else, with a
  reference to an attribute that stands for nothing. The source does not name
  it, and where attributes are not replaced the mapper takes it out. An earlier
  version used `{empty}`, `{plus}` and a backslash, which were printed there.

**How text could be lost, and why it is not.** A line can only be dropped if it
is one of those above, so this step takes no text away itself. A review of this
change found two ways in which the parser still did, and both are closed:

- *A fence that means something where it is added.* `____` around a verse closed
  the quotation it was in. A fence is now as long as no line of the source is,
  whatever its kind, so it can close nothing but its own block.
- *A comment that goes on too long*, as above. A blank line is added where
  Asciidoctor ends it.

Every loop here goes on by at least one line each time, whatever the line is, so
the reading of a document always ends. A map from each line to the line of the
source keeps every report's location right, and a report names the line that
asks for what is not honoured. Property tests hold all of it: every word is set
once or reported, on its own line, nothing added is ever set, and every document
is read within a bounded time.

**Comments in a paragraph.** Asciidoctor drops a `//` line from a paragraph, with
one exception, which is kept to: an indented paragraph without a style that
follows directly on the text of a description list's term, or on a block in its
item. There the comment is text.

**Why one parse.** The first version of this change found the misplaced lines in
the parsed document and parsed them again, apart. A review showed what that
costs. A fresh parser knows no author, no document title, no counter and no
footnote, so `{author}` printed as written, counters went back to 1, and a
footnote's number was used twice. A block that came back and was not a list was
dropped without a report. Every reading set all attributes again, so 4000
attributes with 4000 items never ended. With one parse none of that can happen.

**Conditionals and includes** decide which lines there are. If the source has
any, the parser settles them first, and the lines it then has are corrected and
parsed. Such a document is parsed twice, each time as a whole. Before it settles
them the parser does not know what block a line is in: it takes a `[comment]` or a
`////` in code for the beginning of a comment, and finds an attribute entry only
after a blank line. Asciidoctor sets an attribute in a block or an item only once
it has settled every conditional in it. So `reading::comments` prepares what the
parser is given for that step, and what it adds is taken out of the result.

One rule of Asciidoctor decides about comments there. It leaves the conditionals
in a comment alone only where it reads the document itself, line by line. It
reads the lines of a block or of an item first, with every conditional settled,
and looks for comments in them afterwards. So:

- in a block or an item the parser is shown no comment in this step, and
  settles every conditional there;
- whatever is open in an item ends with it: a comment, a paragraph, and what is
  declared. The next item begins afresh, and so do its attributes;
- a comment under the text of an item is no block, and what comes after it can
  still be that text, unless it says itself that it is a note or a quotation;
- a comment in a term without text leaves the term as it is, and what comes after
  the item is not in it.

A review found that the first version carried a comment and its state past the
end of an item. Text in a conditional that is not met was printed, and an
attribute under a second item was set too early.

Where blocks end depends on what the conditionals leave out, and that depends in
turn on the attributes set between them. So the step is repeated with what is
known to be left until nothing changes. Each time at least one more conditional
is right for good. Most documents need one time, some two, and it stops at 16.

**Limits.** Lists that have to be held together can be 8 deep, because each
needs delimiters of its own length, and the parser ends at 32 blocks inside one
another. A list that is deeper is set at the nearest place it can be, with all its
text, and reported; the content of a delimited block that is deeper is left out
and reported. The module stops looking for structure at 64 levels. The engine
has a limit of its own, which is reached first by a document nested that deep:
it lays out no page for 32 blocks inside one another, or for 16 checklists. That
was so before this change.

**What it costs.** About 3,100 lines with their comments, which is a large part
of this crate: a second reading of where the blocks of a list end, beside the
parser's. It is checked against Asciidoctor by tests of each case and was
compared with it on random documents, twice. Of 162,000 with lists, 69,582 had
the same structure before and 159,508 have it now. Of 170,000 that also have
quotations, verses, comments, `subs`, conditionals, a byte order mark, blocks
left open and runs of `:` and `;`, in part without any list, 91,660 had it
before and 168,966 have it now. After the fifth review it was compared on 96,000 more, made
of lists, comments and conditionals: 57,768 had the same structure before this
change and 95,991 have it now. Text that Asciidoctor PDF leaves out was printed
in 19,008 and is in 5, and text was lost in 4,425 and is in 4. These are six
documents. Five have the approved difference about a comment after an empty term.
In the sixth such a comment is below a `+` in an item around the term, where
Asciidoctor prints the text of the comment; that difference is approved too.

The last check compared the structure of 126,868 documents: each kind of item
with each kind of comment, each block after it, and up to two blank lines and a
`+` between them. 71,966 had the same structure before this change and 123,442
have it now. Twelve that had it do not. They have a comment below a `+` and a
term without text, and then a `+` and a table, an image or `toc::[]`, which
Asciidoctor loses and we do not support. The second `+` is printed, as it is
above a paragraph there.

Two of the random documents that did have the same structure have lost it, each
a case where two mistakes had cancelled out: `______` as text in a verse, of
which the parser prints two characters and Asciidoctor none (it does so in any
paragraph), and an escaped `ifdef` of which Asciidoctor prints the backslash.

It can go once the parser ends blocks where Asciidoctor does.

**Alternatives rejected.**

- *Parse fragments again, with their state carried over.* Counters, footnotes
  and the parser's own attributes cannot all be set from outside.
- *Keep the parser's reading and report where it differs.* It is the smallest,
  but the user asked for the reference's output.
- *An upstream issue, and the parser's reading until then.* The same.

### D19 — Differences from Asciidoctor PDF have one list

The rule is to match Asciidoctor PDF, and only the user can approve keeping a
difference. `docs/asciidoctor-pdf-differences.md` is the only list of them, with
an example, both outputs, the reason, the date of the approval and the test that
pins each, if it has one. It also lists what is a defect and not accepted, and what is waiting
for a decision. The inventory, the README and this design refer to it and repeat
nothing, because two lists would come to say different things.

### Dependency direction and the guard

New types live in `adocpdf-core`; `adocpdf-domain`, `adocpdf-asciidoc` and
`adocpdf-typst` use them inward-only. No crate gains a dependency, so
`architecture.toml` and `xtask/tests/architecture.rs` see nothing new.

### Boundaries this change touches

- **Injection.** The author templates, the delimiters, a preface title and a
  section's subtitle join this list with D11 and D15. Subtitle, author names and emails, revision fields, the
  appendix caption and letter, the chapter and part signifiers (the default
  words included), the contents title, the formatted section and part numbers
  and each heading's table-of-contents form are all source-derived or
  reader-visible text, and all reach the markup through
  `markup::string_literal`. Depths and levels are validated integers. The
  existing `properties` modules and `tests/injection.rs` gain header and
  heading cases.
- **In-band structure.** Only the subtitle split (D6) looks at text, and it
  takes no structure from it; everything else is read from the tree or from
  typed accessors.
- **Determinism.** No new input from the environment. The revision date is
  source text, not the clock. The engine's page numbers in the contents come
  from its introspection loop, which is deterministic for a given input; what
  happens if it fails to converge is **unverified**, and the byte-identity test
  gains a document with a table of contents.
- **Sandbox.** Untouched: nothing here reads a file.

## Risks / Trade-offs

- [A table of contents makes every page depend on the whole document, against
  the progressive-update goal] → Accepted: it is opt-in, the engine already
  caches layout per element, and a document without `:toc:` is unaffected.
  Progressive rendering will have to treat the contents as invalidated by any
  heading change, which is a smaller problem than the one it solves.
- [Reporting every explicit ID makes the skipped report noisy for documents
  written with cross-references in mind] → It is what the inventory already
  promises, it matches how inline span IDs are reported, the noise disappears
  in tier 3, and the alternative is a silence the project's first rule
  forbids.
- [Numbering is computed in the adapter, a second implementation beside the
  parser's] → Two implementations of one rule eventually disagree, so the
  adapter keeps the whole rule and reads only an appendix's letter from the
  parser. The upstream issue is drafted so the duplication can be removed; the
  tests stay.
- [A table of contents that reads differently from its headings depends on an
  engine capability not yet verified] → A spike precedes the emitter task; the
  fallback is a recorded divergence, never a silent one.
- [The `preamble` placement with no preamble now sets no contents] → It is
  what Asciidoctor PDF does; the request is reported, so an author who
  expected contents is told why there are none.
- [Chapters are numbered across parts, not per part] → Asciidoctor's counter
  does the same and its source records it as deliberate (issue 979); a test
  pins it so a later "fix" is a visible decision.
- [`manname`, `manpurpose` and `manvolnum` are reported but not printed] → The
  Name section is tier 5; until then the report says what is missing.
- [`reading` has a second set of rules for where the blocks of a list end] → A
  rule it has wrong can misplace a block, but not lose its text, which property
  tests check with the constructs that once did lose some. Text the parser
  already reads as Asciidoctor does reaches it unchanged.
- [`Block` and `PlanItem` gain variants and every match must handle them] → The
  compiler finds every site.

## Migration Plan

Not applicable — no released binaries. Order: model, then mapper, then plan,
then emission, construct by construct, each leaving the workspace green and the
inventory honest (tasks.md).

## Open Questions

None. The four questions this design first raised — special-section
numbering, reporting explicit IDs, the `manpage` and `inline` doctypes, and
the chapter signifier — are decided in D2, D9, D8 and D10, each by the rule
that the page matches Asciidoctor PDF.
