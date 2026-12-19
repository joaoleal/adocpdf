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
- Baselines stand where the reference puts them, for every line whose faces
  can be known before layout.

**Non-goals**

- Page breaking.
- Hyphenation.
- The stand-in fonts.
- Choosing a remedy for D3, which is put to the user.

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

**The issue for the user.** Two edges cannot always be known before layout:
the top of the first line, and the bottom of the last.

- **The first line's top.** Prawn places the first baseline below the box by
  the tallest ascender on that line. Ours is the tallest upper edge on it,
  less `D`.
- **The last line's bottom.** Prawn ends the box at the deepest descender on
  that line. Ours is `D`, the deepest of the whole paragraph.

The two agree when the paragraph has one face. They also agree when the faces
that decide them are on the first and last lines. Otherwise they differ. The
difference is the spread, among the paragraph's faces, of `line_gap +
descent` for the first line and of the descent for the last line.

As an example, take the default theme's fonts' own `hhea` numbers at 10.5 pt.
That is about 0.95 pt for a first line with code in it, and about 0.3 pt for
a paragraph whose deepest face is not on its last line. These numbers are
**not verified against the reference**: Prawn may read the `OS/2` values
instead. Task 2.1 measures them.

The remedies, for the user to choose from:

1. **Accept the difference,** recorded under *Not decided yet* until the user
   approves it. No cost.
2. **Measure the first line.** Lines are filled greedily now (D1), so the
   words on the first line are the longest prefix that fits. The emitter
   already finds such a prefix for a first line of its own style, by halving
   (`first_line` in `emitter.rs`). It can find it the same way for any
   paragraph that mixes faces, and lift the paragraph so that its first line
   has Prawn's top. The cost is about log₂ of the words measured, once per
   mixed paragraph. Only the last line's bottom is then left, at about 0.3 pt.
3. **Measure every line.** Find each line's words the same way and set the
   paragraph line by line, with Prawn's edges for each. This is exact. It
   costs a measurement for every line of every mixed paragraph, and it gives
   up the engine's own paragraph layout for those paragraphs, including its
   widow and orphan handling, which would then have to be rebuilt.

Remedy 2 is recommended. It removes the larger part of the difference at a
small cost, and keeps the engine's paragraphs whole. This change implements
remedy 1's mechanism, D3 above. A task for remedy 2 or 3 is added once the
user decides.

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
