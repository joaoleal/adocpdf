## Why

On 2026-12-19 the user decided two questions about how lines are set.

- **Line breaking.** Lines are filled in turn, the fastest way, as Asciidoctor
  PDF fills them. Paragraphs may then break differently from how they break
  now. This removes the approved difference "Lines are broken by looking at
  the whole paragraph" (2026-12-17).
- **Line spacing.** Asciidoctor PDF is matched: a line is as tall as the faces
  in it. This covers a line of nothing but code, which is undecided today. It
  also covers larger or smaller text inside a line, and so reverses the
  approval "Larger or smaller text in a line leaves the lines evenly apart"
  (2026-12-17). The user's words were "match unless there is some other
  issue". One issue was found: in one pass of layout, the first line's top
  and the last line's bottom of a paragraph that mixes faces cannot always
  be placed as the reference places them. Five ways of placing them were
  measured (design D3). The user chose the simplest, one pass and no
  correction, saying "We don't need to follow prawn", and accepted a
  difference of up to about 1 pt on those two edges.

**This re-opens a decision recorded in the project context.**
`openspec/config.yaml` lists among the project's deliberate differences "a
markedly better layout engine, of LaTeX calibre (optimal line breaking,
penalty-driven page breaking)". The user's decision replaces the line-breaking
half of that: lines are broken as the reference breaks them. Pages are still
broken by the engine's penalties, which this change does not touch. The
context is updated to say so.

The speed was measured in `settle-the-default-look-review`. The optimal
breaker costs 1.5 s of the 4.4 s that 1,388 pages take; a greedy breaker sets
them in 2.8 s. Prawn, which Asciidoctor PDF uses, wraps greedily: its
`LineWrap#wrap_line` fills one line at a time.

## What Changes

- **Lines are filled one at a time.** The engine is asked for its greedy
  breaker. A line ends where the reference ends it, given the same breaking
  opportunities.
- **A line breaks only where the reference can break one.** Prawn breaks a
  line only at a space, a tab, a zero-width space, after a hyphen-minus and at
  a soft hyphen. Where the engine would break elsewhere, for example after `/`
  or beside an em dash, the text is held together. Where Prawn breaks a word
  wider than the line between two letters, the breaker does too. Each such
  rule is measured against the reference first. Where it cannot be matched,
  it is put to the user.
- **A line is as tall as the faces in it.** The distance from one baseline to
  the next is the height of the lower line's tallest face plus the
  paragraph's leading, as in Prawn. Every run of a paragraph is given the
  same lower edge, the deepest descent in the paragraph, so every line after
  the first stands where the reference puts it. The first line's top and the
  last line's bottom of a paragraph that mixes faces may be up to about 1 pt
  from the reference's: +0.95 pt above a paragraph of nothing but code, and
  ±0.61 pt for `big` text.
- **Records.**
  - `docs/asciidoctor-pdf-differences.md` loses "Lines are broken by looking
    at the whole paragraph", "Larger or smaller text in a line leaves the
    lines evenly apart" and the undecided "A line of nothing but code is as
    far from the next as any".
  - It gains "The first and last lines of a paragraph that mixes faces",
    approved by the user on 2026-12-19.
  - Their tests are replaced by tests that the greedy breaker is used and
    that lines break and stand where the reference has them.
  - `openspec/config.yaml` is updated as above.

## Non-goals

- **Page breaking.** The engine's penalties and the theme's widow and orphan
  costs stay.
- **Hyphenation.** It stays as the theme's language asks.
- **Matching the first and last lines of a mixed paragraph exactly.** It
  needs a second pass of layout or a measured one, and the user chose one
  pass (design D3).
- **The stand-ins for Helvetica, Times and Courier.** They are undecided,
  and they belong to separate work.

## Layers touched

- `adocpdf-typst`: the emitter's paragraph settings, the edges of each run of
  text, and holding text together where the reference cannot break.
- `adocpdf-cli`: tests, and the reference corpus.
- Documentation and `openspec/config.yaml`.

## Capabilities

### Modified Capabilities

- `theming`: optimal line breaking is replaced by filling lines in turn, and
  a line's height comes from the faces in it.
