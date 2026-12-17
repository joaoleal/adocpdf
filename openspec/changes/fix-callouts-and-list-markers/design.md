## Context

Checked on 2026-12-17 against branch `feat/render-document-structure`
(`939d3f6`), `asciidoc-parser` 0.31.3 (MIT) and Asciidoctor PDF 2.3.24.

**Rendered, ours against the reference.**

| Source | Ours | Reference |
|---|---|---|
| `puts 1 # <1>` | `puts 1 1` | `puts 1 ①` |
| `puts 3 # <12> <25>` | `puts 3 12 25` | `puts 3 ⑫`, nothing for 25 |
| `x <.>` | `x 1` | `x ①` |
| `A <1>` with a space at the end of the line | `A <1>` | `A ①` |
| `<1> One` below it | `• One` | `① One` |
| `.` to `.....` | `1.` five times | `1. a. i. A. I.` |
| `[decimal]` | `1.`, reported | `01.` |
| `[loweralpha,start=26]` | `26.`, reported | `z.`, `aa.` |
| `[start=-2]` | `1.`, reported | `-2.`, `-1.` |
| `[%reversed]`, three items | `1. 2. 3.`, reported | `3. 2. 1.` |
| `[lowerroman%reversed]` | `1. 2.`, reported | `ii. i.` |
| `[none]` on a numbered list | `1.`, reported | no numeral |
| bullets, four deep | `• ‣ – •` | `• ◦ ▪ ▪` |
| bullet inside a numbered list | `•` | `◦` |
| `[unordered]` on `a:: b` | `a b`, reported | `• a: b` |

**Text off the page.** A run of 143 characters without a space was rendered by
both programs in these places: listing, indented listing, listing with words
before and after, literal block, listing in a list and in an example, note,
bullet, quotation, verse, inline code, bold, plain paragraph, centred paragraph,
term and description, horizontal list, block title, section heading, article
title, title page, sidebar, callout list, and contents. In ours it reaches the
edge of the page in **every one** and its end is lost; in the reference in none.
Thirty words of code, a compound of thirty parts and an address of fifteen
segments wrap in both.

The reference puts the run on a line of its own ("Start", then the run), fills
each line, adds no hyphen, and goes on with the next word behind its end.

**Verses**, rendered by both programs. The reference prints every line and indent
in all of these.

| A line begins with | Ours |
|---|---|
| bold, italic, code, mark, a role, a link, a bare address, a cross-reference | joined to the line before |
| a passthrough, an attribute or character reference, `(C)`, a footnote, an image, `kbd:[]` | kept |
| two spaces, four spaces, a tab, before text or formatting | kept, indent lost, the first line's excepted |
| a tab between words (`ab`, tab, `cd`) | `abcd` |
| formatting after a blank line, after ` +`, or over a line's end | kept |

The reference sets the two, four and four spaces' widths exactly, the last being
a tab, and a wrapped line goes back to the left edge. It expands tabs to every
fourth column (`expand_tabs`) and makes the first space of a line a no-break one
(`guard_indentation`), so copied text does not change otherwise.

**The cause, confirmed by reading.** `push_lines` in
`crates/adocpdf-asciidoc/src/inline.rs` takes its last break off again when the
text ends with a newline. It is called for each stretch of text, so also for one
that a node follows, and there the break was the line's end. What survives is
text the parser hands over in one stretch, such as a passthrough's. Trailing
whitespace at the end of the content is already cut in `finish`, before the last
call, so the rule protects nothing there. A test,
`a_trailing_newline_does_not_add_an_empty_line`, calls the function directly and
holds it to the old rule.

**Read in the code.** `verbatim_content` in
`crates/adocpdf-asciidoc/src/parser.rs` flattens inline nodes with
`plain_text()`, which drops the report that `inline.rs` makes for
`ParsedNode::Callout`. `list()` maps `ListType::Callout` to an unordered list.
`SourceList::marker_style()` gives the numeral style of the list's dots and
never of its declared style (probed: `[lowergreek]` still says `arabic`). The
parser numbers `<.>` as the reference does (six cases rendered), but misses a
callout that a space follows at the end of its line. The parser warns
`CalloutListItemOutOfSequence` and `NoCalloutFound`.

**Read in the reference.** Glyphs come from `conum_glyphs`: `circled`,
`filled`, or a list of characters and ranges. A number beyond the set prints
nothing. A list's depth (`list_level`) counts bulleted and numbered lists and no
others. The list is marked 1, 2, 3 whatever it is written as.

## Goals / Non-Goals

**Goals.** Print what the reference prints for callouts, numerals and bullets;
put each value that a theme of Asciidoctor PDF can set into `Theme` at once.

**Non-Goals.** See the proposal.

## Decisions

**D1. Verbatim content is a sequence, not a string.** `Verbatim` holds
`Vec<VerbatimPiece>` with `Text(String)` and `Callouts(Vec<CalloutNumber>)`,
where `CalloutNumber` is at least one. A marker character in the string was
rejected: structure never travels in-band. The emitter sets a text piece
through `markup::string_literal`, as now, and a callout as a glyph from the
theme, itself through `string_literal`.

**D2. The parser's tree is the source of callouts.** The mapper walks the inline
tree and takes `ParsedNode::Callout`. Its guard goes with it, because the parser
keeps it on the node. Spaces at the end of a line hide a callout from the parser
and not from Asciidoctor, which drops them when it reads a file. The adapter
drops them too, but only where a callout ends the line, so that every other
space stays and no location moves. The space before the marker stays, as in the reference.

**D3. `ListKind::Callout` is a kind of its own.** Its items are counted by the
planner. It is not an ordered list with a style, because its marker comes from
the callout style and no source attribute changes its count.

**D4. Numerals are computed in core.** `NumeralStyle` has a function from an
`i64` to text, or to nothing where the style cannot show it. The engine is not
asked to number anything, as the existing requirement demands. Greek follows
Ruby's `succ` from `α`, which the reference uses, so the final sigma is counted
(the 24th is `ψ`, seen in a render). Arabic, decimal and roman go below one;
letters and Greek do not.

**D5. Depth is counted in the planner,** across bulleted and numbered lists,
through any other block between them. Description and callout lists do not
count.

**D6. Values live on `Theme`.** `Theme` gains `callouts: CalloutStyle { glyphs,
color, family }` and `bullets: BulletStyle`, one `Option<char-string>` for each
of disc, circle, square, checked and unchecked. `Color` is new in core: RGB,
CMYK or transparent, the three kinds an Asciidoctor PDF theme can write.
`GlyphSet` is validated when made: not empty, no control characters. Both are
part of what a section's theme changes, and neither is page geometry.

**D7. The face.** M+ 1mn Regular is embedded under the name `M+ 1mn`.
`FontFamily` must accept `+`. It stays inside a string literal, so the wider
alphabet opens nothing. Verified by a spike on Typst 0.15.1: the subset from the
gem loads, draws ①, ⑳, ❶ and ⓴, and is embedded in the PDF.

**D8. Runs that are too wide.** Typst breaks no word it cannot hyphenate.
Verified in a spike on 0.15.1, over body text, code and a heading:

| Between two characters | Breaks | Copied text |
|---|---|---|
| `h(0pt)` | no | clean |
| a zero-width space | yes | one added after each character |
| an empty `box()` | yes | clean |

So an empty box is put between the characters of a run, with a line break before
the run where it is not the first on its line, and only where the run is wider
than its line. The width is known once layout runs, from `layout` and `measure`;
the spike did this for a paragraph. A run shorter than a fixed small length skips
the check, so ordinary text costs nothing. **Unverified:** the same inside a
heading, a term and an entry of the contents, where `layout` may not stand. If it
cannot, the emitter passes the width down, which it knows from the page and from
the insets it writes itself. Kerning and ligatures inside a broken run are lost;
the pieces are whole grapheme clusters, so no accent leaves its letter.

**D9. A break belongs to what follows it.** `push_lines` pushes a break for each
newline and takes none back. The end of the whole content alone is trimmed, in
`finish`, for spans that close there as well. The old test's claim, no empty line
at the end of a verse, is kept and made at the level where it is true: through
the mapper, for a verse that ends in a newline, in a span and in a break.

**D10. Indents in the mapper.** Only where line ends are kept (`SoftBreaks::Keep`),
tabs become spaces by column and each space that begins a line a no-break space,
before any node the line begins with. The column runs on over the nodes of a
line, in characters printed. The emitter is not changed: it already sets
no-break spaces as text.

**D11. A plain item in a checklist.** Asciidoctor PDF gives an item without a
checkbox no marker where another item of its list has one: `* Plain`, `* [x] Done`
prints `Plain` with nothing before it and its text where `Done` begins; ours
prints a bullet today (measured 2026-12-17). The user decided to match. The
planner knows the list is a checklist and leaves the marker empty, keeping the
marker's width.

## Boundaries

- **Dependency direction.** New types are in core; nothing new crosses a ring.
- **Injection.** Glyphs and bullets are theme text and go through
  `string_literal`. Colours are emitted from numbers.
- **Injection, again.** Each piece of a broken run goes through `string_literal`
  by itself, so a cut can never end a literal early. The property that reads text
  back from the PDF covers it.
- **Determinism.** No new input. Widths come from embedded faces.

## Risks / Trade-offs

- [Stored expected files change: `callouts`, `blocks`, `styles`, `roles`,
  `fixture-supported`, others with a list] → each is replaced by hand in the
  commit of the task that changes it, with the reason.
- [A line of code holding a glyph from another face could be taller] → the
  callout is set with the line's own height; a layout test compares the pitch
  of lines with and without one.

- [A long run becomes hundreds of small elements] → measured with a block of
  5,000 such lines before merging; a run of 100,000 characters joins the hang
  tests, next to the limits already there.

## Migration Plan

One branch, merged alone. Undone by reverting it.

## Approved by the user

On 2026-12-17:

- **A callout beyond the theme's 20 glyphs prints nothing, and is reported.**
  Example: `puts 1 # <21>`. Ours printed `21`; the reference prints nothing and
  says nothing. We print nothing, and the report names the callout.
- **The title of a callout list is printed**, though the reference drops it
  (approved earlier).

- **In a verse, a tab reaches the next fourth column counted in visible text.**
  Example: `*ab*`, a tab, `cd`. The reference counts columns in its HTML, where
  `<strong>` has eight characters, so it leaves one space there and two without
  the bold (rendered on 2026-12-17). We leave two either way.

- **A run that has to be split loses its kerning.** Example: `AVAVAV…`, 143
  characters long. The reference sets each line of it whole; we cut it into
  single characters, so its pairs are not drawn closer together and it may take
  a little more room. Only runs wider than their line are affected.

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems":** a bullet on a plain item of a checklist;
  callouts as plain digits and bullets in callout
  lists; numerals and bullets by depth, numeral styles, reversed and negative
  counts; description lists as lists; text that runs off the page; lines and
  indents of a verse.
- **Into "Kept on purpose":** a tab in a verse counts visible text; the title of
  a callout list is printed; a run that has to be split loses its kerning.
- **The PDF is the same, we only report more:** a callout, or an item of a callout
  list, beyond 20; a start that letters cannot show.

## Open Questions

None.
