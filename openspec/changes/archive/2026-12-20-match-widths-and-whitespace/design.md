## Context

Unless marked otherwise, every fact here was verified on 2026-12-19:

- in the reference container,
  `asciidoctor/docker-asciidoctor@sha256:f55a095f…cd38`, holding
  asciidoctor-pdf 2.3.24, prawn 2.4.0 and ttfunk 1.7.0;
- or with fontTools 4.60.1 against the files in
  `crates/adocpdf-theme/assets/fonts`.

**How Prawn measures a TrueType font** (`prawn/fonts/ttf.rb`):

- **Advance:** `Integer(hmtx.widths[gid] * scale_factor)`, where
  `scale_factor = 1000.0 / units_per_em`. `Integer` of a positive float
  truncates, so an advance is `floor(advance × 1000 / upm)` thousandths.
- **Ascender, descender, line gap:** `Integer(value * scale_factor)`.
  - The descender is negative, so it is truncated toward zero.
  - ttfunk reads each value from OS/2 when it is non-zero there, and from
    `hhea` otherwise.
  - The bounding box is truncated the same way.
- **Kerning:** `kern * scale_factor`, kept as a float and written into `TJ`
  unrounded.
  - The pairs are `@ttf.kerning.tables.first.pairs`, the first subtable of
    the legacy `kern` table, and nothing else.
  - ttfunk's `parse_version_0_tables` reads one subtable whatever the header
    says.
  - No GPOS is read.

**How Prawn measures an AFM font** (`prawn/fonts/afm.rb`): the `WX` widths
and `KPX` kerning are integers in thousandths, summed and scaled by size,
never rounded. A font at 1,000 units per em, or a multiple of it, holds them
exactly.

**The shipped faces:**

| Faces | Units per em | Legacy `kern` | GPOS |
|---|---|---|---|
| Noto Serif, Noto Sans (8) | 2048 | 2 format-0 subtables: Serif 10,678 + 6,339 pairs, Sans 10,513 + 5,021 | no |
| Noto Emoji | 2048 | none | no |
| M+ 1mn (4) | 1000 | none | no |
| M+ 1p fallback | 1000 | 1 subtable, 3,401 pairs | no |
| Stand-ins (12) | 2048 | none | Adobe's `kern` |

The Noto, emoji and M+ files are byte-identical to those in the gem's
`data/fonts`. Their SHA-256 sums are pinned in design D5.

Noto Serif Regular's second subtable has 6,339 pairs. Their left glyphs are
extended Cyrillic, Vietnamese and the curly quotes `‘ ’ “`:

- `’s` is −102 units;
- `“A` and `‘A` are −143.

The reference loses all of them. The layout engine applies every subtable.

## Decisions

**D1. Rescale rather than round in the engine.** The engine computes
advances from the font, and that cannot be changed from outside it. So the
fonts carry Prawn's numbers:

- each advance becomes exactly `floor(advance × 1000 / upm)` thousandths of
  an em;
- the ascender, descender and line gap become what Prawn truncates them to.

Today `fonts::thousandths` truncates the vertical metrics in the emitter.
With fonts that already hold whole thousandths it changes nothing, and it
stays, for fonts a theme brings.

**D2. 16,000 units per em, falling back to 1,000.**

No units-per-em value holds both Prawn's advances and Noto's kerning
exactly:

- an advance in thousandths needs a multiple of 1,000;
- `k × 1000 / 2048` needs a multiple of 2,048;
- the least common multiple is 128,000, and the format allows 16,384.

At 1,000, a kern rounds by up to 0.0005 em. At 16,000, it rounds by
0.00003125 em, 16 times less, and advances are still exact: 16 units a
thousandth.

So the script scales each face to 16,000 when every scaled value fits a
signed 16-bit field:

- every outline coordinate and component offset;
- every left side bearing;
- the bounding boxes;
- the vertical metrics in `head`, `hhea` and `OS/2`;
- every kerning value.

Advances are checked against 65,535. A face that does not fit is scaled to
1,000 instead. The script prints which faces fell back, and why, and never
writes a value that overflows.

Measured before building, the largest outline or metric value of any
shipped face at 16,000 is 22,848 (M+ 1p). That check did not look at GPOS,
and Liberation Sans Bold and Bold Italic have a mark anchor of 20,483 units
that scales to 160,023. So the script was changed to decide by compiling
every table at 16,000, and to fall back when compiling fails. Those two
stand-ins are drawn at 1,000 units per em. Adobe's numbers are whole
thousandths, so they are exact there too. Every other face is at 16,000.

A face already at 1,000 units per em, such as M+ 1mn and M+ 1p, already
holds Prawn's advances and kerning:

- its advances are integers, and `floor` of an integer is itself;
- M+ 1p's kerning is in whole units.

Its grid stays. Building showed that M+ does not hold Prawn's vertical
metrics, though:

- its OS/2 table, which ttfunk reads, says 860, −140 and 90;
- its `hhea` table, which the engine reads, says 1,075, −320 and 90.

So the script sets `hhea` and the Windows values to the OS/2 ones (D4), and
the M+ files change in those tables only.

**D3. Kerning: both subtables, rounded to the nearest unit.** The user chose
on 2026-12-19 to keep the second subtable, which the reference loses. A
pair in the first subtable is kerned as Prawn kerns it, to within half a
unit at 16,000 units per em. The two subtables share no pair, in any face,
so no pair is kerned twice.

Task 1.3 measured the worst case per line. It summed each kerned pair's
rounding over the runs the reference set, in:

- every document of the reference corpus;
- the 35 documents of the line-end corpus;
- the 9,280 lines of Pro Git.

The worst line differs by 0.0014 points (Pro Git, page 30), and the worst in
the reference corpus by 0.0008. No line differs by 0.005.

The shaper splits a legacy pair's kerning between its two glyphs. The tests
therefore measure a pair as a whole.

- **Approved difference:** a line with a pair of the second subtable, such as
  `it’s`, is shorter than the reference's.
- **Undecided difference:** what the rounding leaves, as measured.

**D4. Vertical metrics.** The script sets the `hhea` and `OS/2` typographic
values, as ttfunk would read them, to 16 × Prawn's truncated thousandths.
The `OS/2` win values are set to match too, so that no reader of either sees
another number.

- The engine reads the ascender and descender from `hhea`, or from `OS/2`
  when `USE_TYPO_METRICS` is set.
- `fonts::reach_of` reads the line gap from `OS/2` when it is non-zero, else
  from `hhea`.

`thousandths` already truncated those. Expected: no line moves. Measured:
none moves. The reference comparison and every layout test pass unchanged,
M+'s change included, so the engine's own reading of M+'s `hhea` reached no
line that the corpus measures.

**D5. Scripts and pinned inputs.**

- `scripts/fonts/gem-fonts.sh` copies `data/fonts/*.ttf` out of the pinned
  reference image, as `adobe-metrics.sh` copies the AFM files.
- `scripts/fonts/rescale-like-prawn.py GEM-FONTS-DIR CRATE`:
  - checks each input against its pinned SHA-256 and stops on a mismatch;
  - rescales as in D2;
  - writes `crates/adocpdf-theme/assets/fonts/<same name>`.

  The pinned SHA-256 sums are:

  | File | SHA-256 |
  |---|---|
  | `notoserif-regular-subset.ttf` | `28206d9f1a6861ca5bfa0ed9317bd46a06777400aa54bb4d99befea11b06019b` |
  | `notoserif-bold-subset.ttf` | `5acc682a251eafc5501101cb557984479dd6170e5f99c326705d8041d267a10b` |
  | `notoserif-italic-subset.ttf` | `b99f0324be62a765e030da76002bacc1f9a15a15c0caa47ece9570cf8a04cf06` |
  | `notoserif-bold_italic-subset.ttf` | `613c3608cda0ec5a47583d856ade12ed4de5a711ab41f3eb75b93c6896b29dbd` |
  | `notosans-regular-subset.ttf` | `55377c9d8fd661e74033364d7784130d47439ff71e5f64238baa132cff0716ff` |
  | `notosans-bold-subset.ttf` | `99cc014e7fdb813ae92550bcb423d24228313e14312a340a252f6c36da18c650` |
  | `notosans-italic-subset.ttf` | `379127e1064dad5374b7039561685e8a80df02ba53d6d57eaac857bb4db559dd` |
  | `notosans-bold_italic-subset.ttf` | `a0e1f1ee3b14d9561f4452077cc308c52020308e1f3ae418ababa6ce9879aa2c` |
  | `notoemoji-subset.ttf` | `6303972b57bfd803cf77a163ed8bd6eba091ef0d7efea77fc246d4c14f185997` |
  | `mplus1mn-regular-subset.ttf` | `92e42a867ad2c86d2d2a9faf0352346330199a0d6fa93ba509c0a12774409652` |
  | `mplus1mn-bold-subset.ttf` | `36da52dcd286bac0972abf24c3f91750168eb6ea063f0de546af6e9250fe4261` |
  | `mplus1mn-italic-subset.ttf` | `33f77d5952ade30a66cc0de055bad95176fb3ca1553ec58811dfc977bf499ae4` |
  | `mplus1mn-bold_italic-subset.ttf` | `dad41e030d4d31565d44faeaf8d0713af373cb65bbf1bbae7618e65a2e2088bf` |
  | `mplus1p-regular-fallback.ttf` | `9082f06fa8ed53f94a04f5ea63362d476e380c7b710b5a5e33fd64c1358459cd` |
- `cut-stand-ins.py` builds the stand-ins at the same units per em, so that
  Adobe's widths and kerning are exact: 16 units a thousandth. Before, at
  2,048, they were rounded to the nearest unit. Its inputs, Debian's
  `fonts-liberation 1:2.1.5`, are pinned by SHA-256 the same way.
- `scripts/fonts/prawn-metrics.sh` runs a Ruby script in the reference
  container. It loads each gem font with `Prawn::Fonts::TTF` and writes
  `crates/adocpdf-theme/reference/prawn-metrics/<face>.txt`:
  - the units per em;
  - Prawn's width for every code point in the font's `cmap`, from
    `character_width_by_code`;
  - Prawn's ascender, descender and line gap;
  - the first subtable's pairs by code point, in font units, from which
    Prawn's kerning is `k × 1000 / upm`.
- The second subtable's pairs are not Prawn's. The script writes them to the
  same file from the pinned original, marked as such.

Both scripts run twice to identical bytes. Neither is a crate. They need
fontTools 4.60.1, which `cut-stand-ins.py` already needs, and the reference
image already pinned. No dependency is added.

**D6. Tests of the widths.** These live in `crates/adocpdf-cli/tests/`, beside
`stand_ins.rs`. They read the fonts through the engine's `Font`, as
`stand_ins.rs` does.

- Every code point of every shipped face is as wide as Prawn says, exactly,
  read from the font.
- Every pair of every first subtable is kerned to within 1/32,000 em of
  Prawn's float.
- Every pair of a second subtable is kerned by the font's own amount,
  rounded.
- Each face's ascender, descender and line gap are Prawn's.
- `’s` in Noto Serif is kerned by −102/2048 em, rounded. A Vietnamese pair
  from the second subtable is kerned too. Both are checked as the engine
  shapes them.
- The paragraph of the undecided entry,
  `x x … pages 1990–2000 and before–after end`, is one line, as in the
  reference.
- The stand-ins' width tests hold to 0 rather than 0.5 thousandths.

**D7. A word wider than its place.** The emitter's `widest()` becomes the
width of the place it is writing into. `Inline` already takes it. Each place
narrows it from the one around it, as the layout does:

- **A list item:** by the theme's `list.indent` and the marker's room, at
  each level, as `lists.rs` writes them.
- **A box** (example, sidebar, quotation, verse, admonition): by its border
  and padding on each side.
- **An admonition's text:** also by the label column. That is the label's
  width at its style, or the theme's minimum width, plus its padding. It is
  measured with the same widths the engine uses: `Styles::width`, which
  reads the font.
- **A horizontal description list's description:** by its term column, which
  is computed now as the layout computes it. To keep the two from
  disagreeing, the emitter writes the column's width as a number rather than
  leaving it to `measure`.

A word that continues across formatting, as in `**aaa**aaaa`, is measured
whole. The breaker's state already carries the token across text nodes, and
it now carries its width so far too.

Not verified: that every place's width, as computed, equals the reference's.
The tests compare each kind of place with the reference.

Outcome, 2026-12-19. Built as follows, with three departures from the plan:

- The emitter keeps `inset`, how much narrower the place is than the
  page's text. A box adds its padding when it begins and gives it back when
  it ends. A quotation's rule adds nothing more, because the outer box holds
  half of it inside the padding. A list adds `list.indent`, and a stacked
  description adds `description.indent`.
- **Border:** a box narrows by its padding alone. The engine draws a border
  over the padding, and this layout already matches the reference.
- **Term column:** it is not written as a number. The emitter estimates it
  from the terms' letters to judge the description's width, and the engine
  still measures it. Writing the number would move every horizontal list
  by the kerning inside its terms. The estimate can be wrong only for a
  word within that much of the edge.
- **Across formatting:** the state does not carry the width. A token's
  whole width is known only after its last run, and its first run is
  written by then. So `Inline::write` writes the text once and notes each
  token's whole width. It writes the text again, knowing them, only where
  a token over several runs was wider than a line, or where a wide token
  began a run after spaces another run ended with. Those spaces are taken
  out with the line they end.

The reference document `wide-words` holds each place, and ours matches it.

**D8. The soft hyphen.** Verified by a prototype on 2026-12-19:

- **The run.** A U+00AD written in a run of its own,
  `text(fallback: false, "\u{AD}")`, is not shaped. So it reaches neither the
  page nor the text layer.
- **The break.** The engine still ends a line there and draws its own hyphen,
  whose text is U+00AD.
- **The result.** `super­cali­fragilistic­expialidocious` copies as
  `supercalifragilistic` + U+00AD at the line end. The hyphen is at x =
  543.78, where the reference draws it.

`breaks::pieces` writes each soft hyphen as a piece of its own, as it writes
an open break. Where no line ends, nothing is copied.

**D9. Whitespace.** Asciidoctor PDF's `FormattedText::Formatter#format` runs
`string.tr_s(" \t\n", " ")` when `normalize` is set. That is the default for
`ink_prose`, and the call is made on the converted string, before its inline
markup is parsed. It follows that:

- **Tags separate runs.** Two runs on either side of a tag are not adjacent
  in that string. So `a <b> b</b>` keeps both spaces.
- **Inline code** is in the string, so it is collapsed.
- **No-break spaces** are not in the set, so they are kept.

The emitter's inline writer does the same within a text node: each run of
space, tab and line feed becomes one space.

As built, a run ends with its text node. The adapter gathers text that is
contiguous in the source into one node. Two text nodes side by side had
something between them that left no text, and the reference measured
differently for the two such things:

- **An anchor:** the reference writes it as a tag, and `An [[here]] macro.`
  keeps both spaces.
- **A hidden index term:** the reference writes nothing, and
  `a (((hidden))) term` sets one space.

So the adapter no longer divides the text at a hidden index term. It still
reports one. The `whitespace` document of the reference corpus holds both
cases. It does not collapse for the places that pass
`normalize: false`:

- a quote's attribution and citation;
- the revision line;
- a contents entry;
- an image's alt text;
- the audio and video labels.

`converter.rb` lines 1349, 1360, 1734, 1943, 1971, 3233, 3902, 4003 and
5182 were read for these. Verbatim blocks are never inline-formatted and
keep every space.

Tested in the reference: `a  b    c d` sets as `a b c d`. `alpha<TAB><TAB>
<TAB>beta` sets as `alpha beta`, and a line can end there. A source line
that begins with a tab joins the line above with one space.

**D10. Licensing.** The Noto and emoji files are licensed Apache-2.0, which
allows modification. Section 4(b) requires modified files to carry
"prominent notices stating that You changed the files". `LICENSING.md` and
the `ABOUT-` files say they were rescaled, and how.

- **Reserved font names:** none apply. Apache-2.0 has none, and the
  copyright notice in each file names none. The files' name tables say SIL
  OFL 1.1, though Asciidoctor PDF gives them as Apache-2.0; D11 ships both
  texts.
- **Names:** the files keep their names and internal names. Asciidoctor
  PDF's own modified subsets kept them too.
- **M+:** the files are not changed. Their licence allows modification in any
  case.
- **The stand-ins** are already modified OFL fonts under other names.

**D11. Decided after the gate**, by the user on 2026-12-19:

- **Kerning rounding:** accepted. It moves from undecided to approved.
- **The Noto licence:** the files' name tables say SIL OFL 1.1, and
  Asciidoctor PDF's `NOTICE.adoc` says Apache-2.0. Both texts ship beside
  the files, `LICENSE-noto` and `LICENSE-noto-ofl`, so either reading is
  met. No Reserved Font Name is declared.
- **The nested-admonition test:** twelve notes inside one another is no
  document anyone writes. The innermost of them is 48.74 pt wide, and its
  word "innermost." is 54.5 pt, so it never fitted. The test passed only
  because `Page::text` joins runs with nothing between them. The fixture
  becomes a mix of blocks that passes the boxing budget, with innermost
  text that fits its line.
- **Labels of nested admonitions:** accepted as a difference. Asciidoctor
  PDF keeps the label column at every level it can set, and fails with
  `Prawn::Errors::CannotFit` past six on A4. Ours keeps it for the outer
  three, puts the label above the text deeper in, and goes on rendering.

**D12. Where a word too wide for its line is cut**, decided by the user on
2026-12-20 ("select the most correct"):

- **Asciidoctor PDF** cuts it between code points: Prawn's `wrap_by_char`
  (`line_wrap.rb` lines 305 to 308) walks the token with `each_char`. It
  can cut a Devanagari `कि` or a family emoji in two.
- **Typst** never cuts it. Its breaker (`typst-layout` 0.15.1,
  `inline/linebreak.rs`, `breakpoints`) ends a line only at a UAX #14
  break opportunity, from the ICU segmenter, or where it hyphenates. A
  word with none is set whole on its line and runs past the margin.
- **Chosen:** cut it inside the margin, as the reference does, but only
  between grapheme clusters, the extended clusters of UAX #29, which are
  what a reader takes for one character. One rule serves every place a
  word is cut: the first line of an abstract and ordinary paragraphs both
  ask Typst's `Str::clusters()`, and the hand-written list of joining
  characters in `breaks.rs` goes, since it missed Devanagari and Thai
  vowel signs.
- **A character no typeface has** is counted as wide as the engine draws
  it: one .notdef box for each code point of its cluster, as Typst's
  `shape_tofus` draws them. For a family emoji with no font that is five
  boxes where the reference draws three, the font having the joiner.
  Accepted by the user on 2026-12-20.

## Boundaries

- **Injection:** the new pieces are fixed markup (D8). Text still goes through
  `string_literal` only. Collapsing whitespace changes text before that, and
  creates no structure.
- **Determinism:** the scripts write byte-identical files on a second run.
  The emitter's widths come from the theme and the fonts.
- **Dependency direction:** unchanged. No crate gains a dependency, and the
  architecture guard sees nothing new.

## Risks

- **A place's width could be computed wrong.** If the emitter's width for a
  place differs from the layout's, a word would be divided where the
  reference does not divide it. The tests compare each kind of place with
  the reference.
- **The scaled outlines are rounded to a 16,000 grid.** That is finer than
  the source's, and changes nothing visible.
