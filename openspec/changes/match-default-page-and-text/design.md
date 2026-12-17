## Context

Checked on 2026-12-17 against Asciidoctor PDF 2.3.24, its `default-theme.yml`,
and Typst 0.15.1 in a spike.

**The default theme, as it resolves.** A4; margins 36, 48.24, 48.24, 48.24 pt;
Noto Serif 10.5, `333333`, justified, 12/10.5 line height. Headings bold: 27,
22, 18, 13, 10.5, 9. Captions 9.975 italic, 4 above the block. Lead 13. Abstract
13 italic, `5C6266`, line height 1.4. Inline code M+ 1mn, `B12146`. Title page
to the right, title 27 in `999999` at 55%, subtitle 18 bold italic, authors 13
in `181818`. Contents 1.4 line height, dots `A9A9A9`. Footer 30 high, 9 pt, rule
0.25 in `DDDDDD`.

**What our emitter fixes in code today:** 12 constants in `emitter.rs`
(`TITLE_SCALE`, `SUBTITLE_SCALE`, `LEAD_SCALE`, `TITLE_PAGE_DROP`,
`FOOTER_SCALE` and the rest), the heading scale and the spacing.

**Verified in the spike** (Typst 0.15.1, the gem's fonts, page read back):

- With `top-edge: "ascender"`, `bottom-edge: "descender"` and a leading of
  (line height − 1) × size, body lines are 15.80 pt apart. The reference's file
  says 15.78.
- A negative leading works: a title of two lines at line height 0.9 sets
  closer.
- The abstract's first line: words measured with `measure` inside `layout`,
  then `linebreak(justify: true)`, gives a filled first line in another weight
  and the rest after it.
- A hidden heading gives an outline entry and no mark on the page.

**Rendered in the reference:** "First *bold*" in a caption sets "bold" upright,
and so does a bold word in an abstract. Its abstract begins bold italic for
exactly one line.

**Unverified:** Typst's `highlight` with a radius, a stroke and an extent as the
background of inline text across a line break; whether text of a smaller face
keeps a line's height without help. Tasks 2.1 and 2.2 settle them first.

## Goals / Non-Goals

**Goals.** Look like the reference by default, through theme keys alone.

**Non-Goals.** See the proposal.

## Decisions

**D1. Styles in core.** `TextStyle` (family, size, style, colour, line height,
kerning, transform, decoration; each optional) is resolved against its parent
when the theme is built, so `adocpdf-typst` receives complete styles and knows
nothing of inheritance. `Size` is points, or a factor of the text around it.

**D2. One way to emit a style.** `emitter.rs` gets a module that turns a
resolved `TextStyle`, a length, a colour or a margin into Typst, and no other
code writes a look. At the end of this change and the next, `emitter.rs` holds no
constant for a size, colour or distance; a test in the key table's inventory
proves each key moves something.

**D3. Line height** as in the spike. Vertical margins are then the reference's
numbers, with Typst's own paragraph and block spacing set to none and each gap
emitted, because Typst collapses weak spacing in ways the reference does not.

**D4. Letter case and bold are decided before the engine.** Transforms change
the model's text node by node. Bold inside an italic category emits an upright
face, as the reference does.

**D5. Headings near the foot.** An unbreakable block of heading and empty space
of `heading_min_height_after`, with the space taken back after it. Typst's own
rule that a heading sticks to what follows stays.

**D6. Comparing with the reference.** `scripts/reference/measure.sh` renders a
small corpus in the container, pinned by digest
(`sha256:f55a095fcb2e…`), and a Ruby script there writes for each piece of text
its page, position, size, font and colour, and for each line and box its
geometry. The files are stored. An `adocpdf-cli` test lays the same documents
out and compares: half a point for positions, exact for size, font and colour.
Documents are written so that each text fits on a line, since ours breaks lines
its own way; for long paragraphs the first line, the left edge and the pitch are
compared. The script needs Docker and is run by hand when the corpus changes;
the test needs nothing and runs in the gate. It is a test of our output, not a
checker of code.

**D7. Tests that will change.** All stored expected files change. Each carries
the whole preamble, so a first commit moves the preamble to one file of its own
and leaves the bodies; then a change to the default touches one file and the
bodies show only what they are about. Layout tests that state a relation
("indented further than") stand; those that state a number get the new one, in
the commit that changes it.

**D8. Page attributes** follow the others: the document's, its theme's, the
default. Page size names are a table in `adocpdf-theme`, used for both.

**D9. `[abstract]` on a paragraph or an open block is an abstract**, and is not
reported. This reverses `render-document-structure`'s D9, archived on
2026-12-17, which reported the style and set the text without it until a later
change gave the abstract its look. That change is this one, and the reference
was measured once tier 2 was in: Asciidoctor PDF 2.3.24 makes both an abstract.
The same paragraph, written once with `[abstract]` and once inside an
`[abstract]` open block, gave the same page in each program:

| | first line, top to bottom | second line | first word |
|---|---|---|---|
| Asciidoctor PDF, both forms | 86.12 to 103.80 | 109.00 to 126.68 | `A` at 48.24, `single` at 63.22 |
| Ours, both forms | 86.11 to 103.81 | 108.99 to 126.69 | `A` at 48.24, `single` at 63.21 |

Before the change ours set the open block as an abstract and still reported
`block style "abstract"`, and set the paragraph as body text, which a reader
sees at once as smaller type. On an example or a listing the style is still
reported, as nothing there acts on it.

## Boundaries

- **Dependency direction.** Unchanged; `architecture.toml` is not touched.
- **Injection.** New emitter paths print checked numbers and enumerations. The
  property from `load-theme-files` covers each new text key.
- **Determinism.** `measure` and `layout` depend on the document alone.

## Risks / Trade-offs

- [`measure` makes the abstract cost more] → one block in a document.
- [A contextual layout can fail to settle] → the first line depends on width
  only; a test renders an abstract in a page with contents and checks no
  warning comes.
- [Reviewing every expected file at once] → D7, and the comparison with the
  reference is what is reviewed.

## Migration Plan

One branch. Reverting it restores the old look. A document that wants the old
look can have it with a theme file, given in `docs/theming.md`.

## Approved by the user

On 2026-12-17:

- **DejaVu Sans Regular (759,720 bytes) stays as a last resort** for characters
  that the theme's typefaces and its fallback families lack. Example:
  `★ שלום 😀`. The reference's default theme prints empty boxes for all three; we
  print them, as today. Only where the reference loses text do we differ. `日本`
  is in neither: it stays a box, and is reported. `load-theme-files` (D13) puts
  this face behind every typeface; here the other five are removed.

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems":** the typeface, colours and spacing of text and
  headings; the title page; the footer's rule; the look of the abstract, the lead
  paragraph, captions, the contents and inline code; the four page attributes.
- **Into "Kept on purpose":** characters Noto Serif lacks come from DejaVu Sans.
  The user approved four more on 2026-12-17, having seen both outputs:
  - a block's title at the foot of a page moves to the next with its block;
  - no single first or last line of a paragraph is alone on a page;
  - larger or smaller text within a line leaves the lines evenly apart;
  - the dots of a contents entry can begin up to a point away, and be one fewer.
- **There already, only to refer to:** lines are broken by optimising the paragraph
  and not by filling them one by one, so they and the pages can end elsewhere. The
  user approved it on 2026-12-17; `render-document-structure` records it, since it
  applies today.

## Open Questions

None. A bold word in italic text is set upright, as in the reference.
