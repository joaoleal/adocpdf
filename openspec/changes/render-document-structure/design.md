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

**What the engine offers** (`typst-library` 0.15.1): `outline` takes
`title: Smart<Option<Content>>`, `depth: Option<NonZeroUsize>` and a `target`
selector defaulting to headings; `heading` takes `level: NonZeroUsize`,
`outlined` and `bookmarked`. The emitter already emits discrete headings with
`outlined: false, bookmarked: false`.

## Goals / Non-Goals

**Goals:**

- The structure the parser computed reaches the page unchanged: no number,
  letter or caption is recomputed here.
- Every structural decision — which page a part or chapter starts on, where the
  title page ends — is made in the domain planner, where it can be tested
  without the engine.
- Everything this change does not honour is reported, closing the gap between
  the inventory's promise and the renderer's behaviour.

**Non-Goals:**

- Carrying IDs into the model. They are reported, not stored (proposal,
  Non-goals).
- Theme settings for the header, title page or table of contents. Sizes and
  spacing are emitter constants beside the existing `TITLE_SCALE`, as heading
  sizes are today.

## Decisions

### D1 — One change for seven rows; the ID rows wait for tier 3

See the proposal's *Scope* section. The test for coherence was whether a
construct changes the `Document`/`Section` model and whether it can be tested
without the others; the seven document-structure rows fail the second test
together, and the two ID rows fail the first.

### D2 — Section numbers come from the parser, as model values

`adocpdf-core` gains `SectionNumber`: a non-empty sequence of positive
components, with an optional leading label for an appendix's letter. It
validates on construction. The mapper copies `components()` and
`appendix_letter()` across; the planner carries it; the emitter formats it
(`1.2.`, `A.1.`) and passes the result through `markup::string_literal`.

**Alternative rejected: the engine's `numbering`.** Typst could number headings
itself, but then the engine chooses the number — the argument the list
positions already settled — and it knows nothing of `sectnums` being switched
off mid-document or of a document-set `appendix-number`.

**Alternative rejected: recomputing in the domain.** It would duplicate the
language's rules (levels, toggling, appendix counters) in a ring that must not
know AsciiDoc, and two implementations of one rule eventually disagree.

**The trailing period** (`1.1.` rather than `1.1`) is what Asciidoctor's
converters print; `SectionNumber`'s `Display` in the parser omits it. That
Asciidoctor PDF prints the same is **unverified**.

**Special-section numbering follows the parser.** `sectnums_active` has no
style check, so a numbered `[glossary]` section takes a number and the sections
after it count on from it. Asciidoctor's documentation is understood to leave
special sections unnumbered unless `sectnums` is `all` — **unverified**, and
an open question below.

### D3 — An appendix shows its caption, its subsections their number

The appendix root's heading is set as the parser's `caption()` followed by the
title, and the caption is not combined with a number: `Appendix A: Title`,
never `A. Appendix A: Title`. Its subsections carry their `SectionNumber`
(`A.1.`). The caption comes from a document attribute, so it is **content**: it
is read with `map_plain_text`, as an attribution is, and modelled as
`InlineText` on the section, never as part of the number.

### D4 — A part is its own block, and the engine's levels shift under it

`Block::Part(Part)` holds a heading, an optional theme and the chapters inside
it. It is not a `Section` with level 0 because `HeadingLevel` is 1–6 by
construction, and widening it would let a level-0 section appear in an article,
where it means nothing. The mapper produces a part only under `book`; under any
other doctype a level-0 section keeps today's behaviour (clamped to level 1).
What the parser produces for a level-0 heading in an article is
**unverified**; the existing clamping covers whatever it is.

The engine has no level 0, so in a document containing a part the planner gives
every heading an outline depth one greater than its level, and a part depth 1.
The depth is on the plan item, computed in the domain, so the emitter does not
have to know whether the document has parts.

### D5 — Book layout is planned, not emitted

Under `book`, the planner:

1. plans the header as a title page followed by a page break;
2. plans a page break before every part and every level-1 section (chapter);
3. **merges** that break with a theme transition at the same point: when the
   section's theme forces a page break, the chapter break is not planned
   again, so a chapter that changes geometry starts on one new page, not after
   a blank one.

The alternative, emitting `pagebreak(weak: true)` in the emitter, would make
the rule invisible to the domain tests and leave `LayoutPlan::forced_page_breaks`
wrong. The plan is the place that already answers "where does a page break".

### D6 — The header: authors and revision as plain text, the subtitle from the tree

`Document` gains `subtitle: Option<InlineText>`, `authors: Vec<Author>`
(name, optional email) and `revision: Option<Revision>` (number, date, remark,
each optional). Authors and revision have no inline tree upstream, so they are
read with `map_plain_text`, as the attribution and the `:doctitle:` title are.
Whether `Author::name()` is HTML-escaped by the parser's header substitutions
is **unverified**; a test with `&` in a name settles it, and `raw_name()` is the
fallback. The revision label (`Version`) is the `version-label` attribute,
content again.

**The subtitle is split from the title's tree, not taken from the string.**
Taking `main_title()` would throw away formatting the title path currently
keeps (`= A *Bold* Title` is bold today). The mapper finds the last occurrence
of the separator inside a **top-level text node** of `title_inlines()` and
splits the tree there. It accepts the split only if the plain text of both
halves equals the parser's `main_title()` and `subtitle()`; otherwise it falls
back to those two strings, losing formatting but never the partition.

This does not read structure back out of a string. The tree is still the only
source of structure; the separator is text the language itself defines as the
divider, found in a text node, and the comparison with upstream only rejects a
split the parser disagrees with (a separator inside bold, for instance).
Whether `PlainTextRenderer`'s rendering of a title always equals
`map_inlines(...).plain_text()` is **unverified**; a mismatch only selects the
fallback, which is the safe direction.

### D7 — The table of contents is a block the adapter places

`Block::Contents(TableOfContents { title: InlineText, depth })` is positioned by
the mapper:

| `toc_mode()` | Position |
|---|---|
| `Auto`, `Left`, `Right`, `Top`, `Bottom` | first body block |
| `Preamble` | after the preamble's blocks |
| `Macro` | where `Block::Toc` appears |
| `Disabled` | nowhere |

A `Block::Toc` under any mode but `Macro` is reported as today. The side-column
modes become `Auto` because a page has no side column; Asciidoctor PDF does
the same — **unverified**. Where `Preamble` is asked for and the document has no
preamble, the contents go after the header — Asciidoctor's behaviour there is
**unverified**.

The emitter sets it with `outline(title: <string_literal>, depth: <n>)`, with
`n` offset by one when the document has parts (D4). The engine computes page
numbers; headings already opt out with `outlined: false` where they must.
Whether a string literal is accepted where `title` expects content is
**unverified**; `text(<string_literal>)` is the fallback. Under `book`, the
contents sit on their own page(s) after the title page (D5).

### D8 — Doctype

`Document` gains `Doctype::{Article, Book}`, read from
`attribute_value("doctype")`. Any other value is reported
(`doctype "manpage"`) and the document is planned as an article.

### D9 — Reporting what is not honoured

The mapper reports, at the block's location:

- an **explicit** ID — `attrlist().id()` or `anchor()`, never `IsBlock::id()`,
  which returns generated section IDs;
- every role on a block or section other than the paragraph roles already
  honoured;
- every option, except those a test shows the parser already applied (for
  example, whether `%hardbreaks` is applied upstream is **unverified**).

The inline mapper reports a span's `Styled::id` through the existing
`Frame::Unsupported`, which keeps its text.

**Known gap:** an anchor embedded at the end of a section title
(`== Title [[id]]`) is stored by the parser in the same field as a generated ID,
and the accessor that distinguishes them is `#[cfg(test)]`. It is not reported.
Reading the title's source span for `]]` would be reconstructing structure from
text, which this project does not do.

### Dependency direction and the guard

New types live in `adocpdf-core`; `adocpdf-domain`, `adocpdf-asciidoc` and
`adocpdf-typst` use them inward-only. No crate gains a dependency, so
`architecture.toml` and `xtask/tests/architecture.rs` see nothing new.

### Boundaries this change touches

- **Injection.** Subtitle, author names and emails, revision fields, the
  appendix caption and letter, the contents title and the formatted section
  number are all source-derived and all reach the markup through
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
  promises, the noise disappears in tier 3, and the alternative is a silence
  the project's first rule forbids. Open question below.
- [The subtitle fallback loses formatting silently] → It triggers only when the
  parser and the tree disagree on where the subtitle starts; a test pins the
  common case to the tree path.
- [Following the parser's numbering of special sections may diverge from
  Asciidoctor] → Recorded as unverified and as an open question; the change
  takes the parser's answer because it is the one that exists.
- [`Block` and `PlanItem` gain variants and every match must handle them] → The
  compiler finds every site.

## Migration Plan

Not applicable — no released binaries. Order: model, then mapper, then plan,
then emission, construct by construct, each leaving the workspace green and the
inventory honest (tasks.md).

## Open Questions

These change user-visible output but not the shape of the plan; each has a
default the tasks follow unless the answer differs.

1. **Special-section numbering.** Follow the parser (numbered, default) or
   Asciidoctor's documented rule (unnumbered unless `sectnums: all`, which
   would mean computing numbers here, against D2)?
2. **Explicit IDs.** Report each one until tier 3 (default), or stay silent
   because nothing visible is lost?
3. **The `manpage` and `inline` doctypes.** Report them and record the Doctype
   row as `partial (tier 5)` (default), or record them as `never`?
4. **Chapter signifier.** Confirm that `Chapter 1.` stays out until the parser
   or a theme defines the label.
