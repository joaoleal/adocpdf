## Context

**Line breaking.** The emitter asks the engine for `linebreaks: "optimized"`
(`emitter.rs`, `page_style`). Typst 0.15.1 then chooses every break of a
paragraph together. The user has decided on the reference's way, which fills
each line in turn.

**Line spacing.** Each run of text gets the paragraph's own line edges.
`Styles::text` in `style.rs` drops a run's `top-edge` and `bottom-edge`, so
every line is as tall as the paragraph's typeface makes it, whatever is in it.
The user has decided on the reference's way, which is different.

**What Prawn does.** Verified in the reference's container: Prawn's
`text/formatted/wrap.rb` and `line_wrap.rb`, from the gem that Asciidoctor PDF
2.3.24 uses.

- **One line at a time.** `Wrap#wrap` calls `LineWrap#wrap_line` once for each
  line. That fills the line with the fragments that fit, and the next line
  starts where it stopped.
- **The first baseline.** It is the tallest ascender on the line, `@ascender`,
  below the top of the box.
- **Every later baseline.** It is lower than the one before by `@line_height
  + @leading`. `@line_height` is the arranger's `max_line_height`, the
  largest `ascender - descender + line_gap` of the line's fragments. It is
  read in `enough_height_for_this_line?` just before the baseline moves, so it
  is the lower line's, not the upper one's.
- **The leading.** It belongs to the whole paragraph. Asciidoctor PDF sets it
  from the paragraph's line height and size.
- **Break opportunities.** `LineWrap#scan_pattern` breaks text into tokens at
  whitespace (space, tab, zero-width space), the soft hyphen and the
  hyphen-minus. A line can end only between tokens. A token wider than a
  whole line is divided between characters unless `disable_wrap_by_char` is
  set, which Asciidoctor PDF does not set for body text. That last point is
  **not verified**, and task 1.2 checks it.

## Goals / Non-Goals

**Goals**

- Lines end where the reference ends them.
- Every line after a paragraph's first stands where the reference puts it,
  in one pass of layout.

**Non-goals**

- Page breaking.
- Hyphenation.
- The stand-in fonts.
- Matching the first line's top and the last line's bottom of a paragraph
  that mixes faces. The user accepted these differences (D3).

## Decisions

**D1. The greedy breaker.** The emitter asks for `linebreaks: "simple"`. It
asks explicitly, as now: left to `auto`, Typst picks its breaker by whether
the text is justified, and the reference fills lines the same way either
way. Spaces still stretch to justify a line and never shrink (D3 of
`settle-the-default-look-review`). Shrinking would let a line take a word
that the reference's cannot.

The breaker's speed was measured before: 1,388 pages take 2.8 s instead of
4.4 s.

**D2. Only the reference's break opportunities.** Typst finds where a line may
end by Unicode's line-breaking algorithm (UAX #14). That allows more places
than Prawn's tokens do: after `/` before a letter, on both sides of an em
dash, after an en dash, between ideographs, and others. Typst may also add
opportunities of its own inside links. **None of this is verified yet.**

Task 1.2 sets a corpus in both programs. The corpus holds URLs, paths, dashes
of each kind, `?` and `!` between words, CJK text, and a word longer than a
line. Then:

- **Where Typst can end a line and Prawn cannot,** the emitter holds the two
  characters together with U+2060, the word joiner, set as the emitter
  already sets it beside a highlight (`HELD` in `style.rs`). Prawn sets no
  such character, so nothing is drawn and nothing reaches the text layer: D7
  of `settle-the-default-look-review` keeps a joiner out of it.
- **Where Prawn can end a line and Typst cannot,** a zero-width break
  opportunity is added, for example at a soft hyphen if Typst does not
  already break there.
- **For a word wider than the line,** Prawn divides it between characters.
  The emitter can offer a break opportunity between each pair of its
  characters, but only for a word that is known to be wider than any line.
  Whether Typst then divides it where Prawn does is measured.

Whatever does not match after this is put to the user as a difference, with
the example and its measurement. It is not accepted.

*Outcome.* Typst ends lines where UAX #14 allows, and inside anything after
`://` or starting `www.` it divides at every change between letters, digits
and marks. The emitter's `breaks` module models where it ends one, pair by
pair, and holds or opens each pair where that differs from Prawn's token
pattern. `line_ends.rs` sets 2,400 pairs of characters in both senses and
fails on 1,806 of them without the module. Two more things turned out to
belong to the reference's text rather than to its breaker:

- Asciidoctor follows a replaced `--` between words and a replaced `...`
  with U+200B, and Prawn ends lines there. The parser adapter now keeps it,
  and the emitter writes every U+200B as a break of its own, outside the
  text a reader copies. A dash or an ellipsis typed as itself has none.
- Asciidoctor PDF gives a link that shows its own address a U+200B after
  each `/`, `?`, `&` and `#` past the scheme (`breakable_uri`). The adapter
  does the same.

A word wider than the page's text starts a line of its own and is divided
between any two characters, the first line of an abstract included. Of the
35 constructs set 48 ways each, all match but five paragraphs whose widths
differ by under half a point and a tab; those, a word wider than a narrower
place, and the copying of soft hyphens and no-break spaces are under *Not
decided yet* in `docs/asciidoctor-pdf-differences.md`.

**D3. Line spacing.** The engine's own model is different from Prawn's. Typst
sets two lines of a paragraph apart by:

> the lower edge of the upper line + `par.leading` + the upper edge of the
> lower line

Each edge is the largest of the edges of the runs on that line, and the
emitter sets each run's edges. Prawn's distance, from above, is:

> the height of the lower line's tallest run + the leading

So the emitter gives every run of a paragraph the same lower edge, `D`: the
deepest descent of any face that occurs in the paragraph, at its size. The
emitter knows every run's face and size before layout, so `D` is a constant
it can compute. Each run's upper edge is then its own `ascent + descent +
line_gap`, at its own size, less `D`, plus half the paragraph's leading.
`par.leading` stays at the other half. Then the distance between two lines is:

> `D` + ½ leading + max over the lower line's runs of (height − `D` + ½
> leading) = max height on the lower line + leading

That is Prawn's, for every line after the first, whatever is on the line
above. In a paragraph with one face, `D` is that face's descent. The edges are
then exactly the ones emitted today, so such a paragraph's PDF does not
change: a characterisation test checks it byte for byte.

**The rule is chosen: one pass, this rule, no correction.** On 2026-12-19
the user chose it, saying "We don't need to follow prawn". Every line after
a paragraph's first is spaced exactly as the reference spaces it. Two edges
are not, and are left as they fall:

- **The first line's top.** Prawn places the first baseline below the box by
  the tallest ascender on that line. Ours is the tallest upper edge on it,
  less `D`.
- **The last line's bottom.** Prawn ends the box at the deepest descender on
  that line. Ours is `D`, the deepest of the whole paragraph.

The two agree when the paragraph has one face, and when the faces that decide
them are on the first and last lines. Otherwise they differ by the spread,
among the paragraph's faces, of `line_gap + descent` for the first line and
of the descent for the last line. Measured against the reference under the
default theme, that is:

- +0.95 pt above a paragraph of nothing but code;
- ±0.61 pt on either side of a paragraph with `big` text on one of its lines;
- nothing for inline code within a line of prose.

These are recorded in `docs/asciidoctor-pdf-differences.md` as approved on
2026-12-19.

Under the base theme, measured the same way once the rule was built (ours
minus the reference, in points):

- +0.45 above a paragraph of nothing but Courier, and nothing below it;
- −0.52 at the top of a paragraph with `big` text below its first line,
  +0.47 below a paragraph whose `big` text is not on its last line, and
  +0.52 above a paragraph whose first line holds it;
- +0.40 above a paragraph whose first line holds bold Helvetica, the whole
  paragraph bold or a word of it. Adobe's metrics give bold Helvetica a
  taller box than regular, so Prawn sets lines of it further apart, and so
  does this rule; but Prawn places a first line by the ascender alone,
  which the two share. Only the first line moves: every later line is as
  far from the one above as in the reference. The user approved this on
  2026-12-19, and the reference comparison asserts it exactly in
  `stand-ins.adoc`.

A paragraph whose text is all in the face around it does not move, under
either theme, and its markup is as before. Two things the prototype did not
show were found in building it: the engine gives every line the edges of
the paragraph's own text as well, even with none of that text on it, so the
emitter sets those to the paragraph's depth too (otherwise a paragraph of
nothing but code is 1.59 points too far from the next); and a paragraph's
depth counts only the faces its text is set in.

**The alternatives that were measured.** Four were built as throwaway
prototypes in a scratch copy of this branch, none of them committed:

- **R2, measure the first line.** Find the first line's words by halving
  with `measure()`, and lift the paragraph to Prawn's top. The last line's
  bottom is left.
- **R2 + shortcut.** R2, measuring only where the lift could depend on which
  words land on the first line.
- **R3, measure every line.** Set the paragraph line by line in script, each
  line with Prawn's edges.
- **Two passes.** Lay out with this rule, read each mixed paragraph's first
  and last lines from the laid-out pages through markers and the
  introspector, emit corrections for the paragraphs that need them, and lay
  out again. The cap is three passes.

All variants used the greedy breaker of D1. "Today" is the spacing before
this change, which keeps every line evenly apart, with the same breaker.

**Distance from Asciidoctor PDF.** Six paragraphs that mix faces, each between
two paragraphs of prose, under the default theme. The baselines were read
from both PDFs. The table gives ours minus the reference, in points; values
under 0.02 pt are shown as 0:

| Where | Today | Chosen (R1) | R2 | R2 + shortcut | R3 | Two passes |
|---|---|---|---|---|---|---|
| Above a first line holding `big` text | −2.25 | 0 | 0 | 0 | 0 | 0 |
| Below a paragraph whose `big` text is not on its last line | 0 | +0.61 | +0.61 | +0.61 | 0 | 0 |
| Above a paragraph with `big` text on its last line | 0 | −0.61 | 0 | 0 | 0 | 0 |
| A line with `small` and `big` text, from the line above | −2.85 | 0 | 0 | 0 | 0 | 0 |
| Below that paragraph | −0.62 | 0 | 0 | 0 | 0 | 0 |
| Above a paragraph of nothing but code | +2.19 | +0.95 | 0 | 0 | 0 | 0 |
| Below it | +1.59 | 0 | 0 | 0 | 0 | 0 |
| Code on a first, middle or last line of prose | 0 | 0 | 0 | 0 | 0 | 0 |

**Cost.** Release build, wall time and peak memory, median of three runs,
each run under a 6 GB limit. The two-pass column comes from a later build of
the prototype; on it, Today and R1 measured within 0.05 s and 2 MB of the
figures shown.

| Document | Today | Chosen (R1) | R2 | R2 + shortcut | R3 | Two passes |
|---|---|---|---|---|---|---|
| Pro Git 2.1.433, 405 pages, about 1,400 paragraphs with inline code | 0.73 s, 549 MB | 0.75 s, 556 MB | 1.22 s, 694 MB | 0.79 s, 556 MB | 1.72 s, 988 MB | 0.75 s, 554 MB |
| 1,388 pages of prose, no mixed paragraph | 2.75 s, 1,976 MB | 2.75 s, 1,977 MB | 2.76 s, 1,977 MB | 2.72 s, 1,977 MB | 2.77 s, 1,977 MB | 2.73 s, 1,978 MB |
| The same with code in each of 16,400 paragraphs | 3.38 s, 2,190 MB | 3.69 s, 2,275 MB | 13.50 s, 4,200 MB | 3.99 s, 2,275 MB | killed past 6 GB at 21.3 s | 3.96 s, 2,451 MB |
| Its first tenth, 138 pages | 0.37 s, 240 MB | 0.40 s, 249 MB | 1.32 s, 395 MB | 0.42 s, 249 MB | 2.14 s, 637 MB | 0.42 s, 266 MB |
| The same tenth with `big` text instead of code | 0.37 s, 236 MB | 0.39 s, 245 MB | 1.28 s, 379 MB | 1.30 s, 380 MB | 2.04 s, 606 MB | 0.72 s, 475 MB |
| All 1,388 pages with `big` text in 16,400 paragraphs | 3.32 s, 2,150 MB | 3.64 s, 2,241 MB | - | - | - | 7.38 s, 4,573 MB |

The two passes were only needed where a paragraph's faces differ in reach,
as with `big` text. Inline code under the default theme needed no
correction, so those documents were laid out once. Where every paragraph
was corrected, two passes always settled: a correction moves a paragraph
up or down and never changes which words are on its first and last lines.
Clearing the engine's cache between passes brought the last row to 6.89 s
and 2,610 MB.

**Why each was not chosen:**

- **R2** costs a measured layout per mixed paragraph, 3.5 to 4 times slower
  where most paragraphs mix faces, and still leaves the last line's bottom.
- **R2 + shortcut** costs what the chosen rule costs for inline code, but
  is as slow as R2 wherever sizes mix, and also leaves the last line.
- **R3** is exact but the most expensive: it passed 6 GB on the large mixed
  document. Setting each line as its own paragraph also gives up the
  engine's widow and orphan control, which would reverse the approved
  difference "No single line of a paragraph is alone on a page".
- **Two passes** was exact and kept widow and orphan control. It cost
  nothing where no paragraph needed a correction, but twice the layout
  where every paragraph did. It needs markers, a frame walk and a second
  layout. The user chose the simpler one-pass rule, whose differences are
  about a point or less.

**D4. Where the edges come from.** The edges of a run are set in
`Styles::text`. It stops dropping `top-edge` and `bottom-edge`, and computes
them from the run's own face and size, with the paragraph's `D` and leading.
`D` is found once per paragraph from the faces of its runs, by walking its
inline tree before it is emitted. Headings, list items, cells and captions
all set their text through the same path, so they change with it. The
reference corpus checks each of them.

## Boundaries

- **Injection.** None is touched. The edges are numbers built from validated
  theme values and font metrics. The word joiner is a constant, emitted as
  now.
- **Determinism.** None is touched: the greedy breaker and the edges depend
  only on the document, the theme and the fonts.
- **Dependencies.** None is new.

## Risks / Trade-offs

- **Paragraphs that render today will break differently.** That is the
  decision. The characterisation expectations and the reference corpus are
  updated in the same task as the breaker, with the reference's lines as the
  check.
- **Holding text together can make a line overfull** where Typst would have
  broken it. Prawn would overflow, or divide the word, in the same place, so
  matching it is the point. The test of a word wider than the line covers it.
- **Archive order.** The requirement "A line's height comes from its typeface
  and theme" is added by `match-default-page-and-text`, which is not archived
  yet, so that change must be archived first. `openspec validate --strict`
  passes, and reports that the archive would otherwise refuse that delta.
