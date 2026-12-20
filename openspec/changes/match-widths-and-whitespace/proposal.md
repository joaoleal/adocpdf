## Why

Four differences from Asciidoctor PDF were waiting for the user. On
2026-12-19 the user decided all four: match the reference.

1. **Glyph widths.** Prawn takes each glyph's advance as
   `Integer(advance * 1000.0 / units_per_em)`, cut down to a thousandth of an
   em. The layout engine takes the exact advance. In Noto Serif, at 2,048
   units per em, 20 × `x` measures 121.406 points in ours and 121.380 in
   theirs. A line the reference fills to within half a point can lose its
   last word in ours. Kerning already matches: `AVATAR` differs by 0.027
   points and `WAVY` by 0.018, which the widths account for. The undecided
   entry blamed the `kern` table, and that was wrong.
2. **A word wider than a list item, a box or a cell.** The reference divides
   it at that place's edge. Ours divides only a word wider than the page's
   text, so a word wider than a narrower place runs past its right edge.
3. **A soft hyphen in copied text.** The reference keeps a soft hyphen out
   of the text a reader copies. At a line it ends, the reference draws a
   hyphen whose text is one U+00AD. Ours copies a U+00AD at every soft
   hyphen, and two at a line's end.
4. **Whitespace in prose.** Asciidoctor PDF collapses every run of spaces,
   tabs and newlines in prose to one space before it parses the inline
   markup. Inline code is collapsed too. Ours keeps the run, and does not
   draw a tab at all, so `alpha<TAB>beta` is set as `alphabeta`.

Measuring 3 and 4 in the reference also showed that the no-break space is
not a difference. Both programs copy it as U+00A0. The undecided entry said
the reference copies a space, and that half of the entry is dropped.

The user also decided how the shipped Noto fonts kern. Noto Sans and Serif
split their `kern` table in two subtables. Prawn reads only the first, so
the reference loses the second's pairs:

- the curly quotes (`’s`, about −0.52 points at 10.5 points);
- Vietnamese;
- extended Cyrillic.

The user chose to keep both: "do the approach that is better (does not need
to match asciidoctor PDF)".

## What Changes

- **The shipped fonts take Prawn's widths.**
  - Each Noto face, the emoji face and each stand-in is rescaled to 16,000
    units per em. Every advance is set to 16 × `floor(advance × 1000 /
    units_per_em)`, Prawn's number exactly.
  - Ascender, descender and line gap are set the same way, from what Prawn
    truncates them to.
  - Kerning values are scaled and rounded to the nearest unit. Both of
    Noto's subtables are kept.
  - The stand-ins take Adobe's widths and kerning, which are whole
    thousandths, exactly: 16 units each.
  - A face whose outlines would overflow at 16,000 falls back to 1,000 units
    per em, and the script says so. None does today.
  - The M+ faces are already at 1,000 units per em, where Prawn's widths are
    the font's own. Only their `hhea` line metrics change, to the OS/2 ones
    Prawn reads.
- **`scripts/fonts/rescale-like-prawn.py`** makes the shipped Noto and emoji
  faces from Asciidoctor PDF 2.3.24's files, pinned by SHA-256.
  `cut-stand-ins.py` writes the stand-ins at the same units per em.
  `scripts/fonts/prawn-metrics.sh` writes Prawn's own widths and kerning for
  each face, from Prawn's code in the reference container, and the tests
  hold the fonts to them.
- **A word wider than the place it is in is divided at that place's edge.**
  The emitter knows the width of each place it writes into:
  - a list item, at every level;
  - an admonition's text column;
  - the inside of an example, a sidebar or a quotation;
  - a horizontal description list's description.

  A word that continues across formatting is measured whole.
- **A soft hyphen does not reach the copied text.** Where a line ends at one,
  the hyphen drawn is copied as one U+00AD, as in the reference. A soft
  hyphen is still a place a line may end.
- **Whitespace in prose is collapsed as the reference collapses it.**
  - Every run of spaces, tabs and line feeds becomes one space, inline code
    included, wherever Asciidoctor PDF's `ink_prose` normalizes.
  - Where it passes `normalize: false`, the text is kept as it is: a quote's
    attribution and citation, the revision line, contents entries, alt text,
    and the audio and video labels.
  - Literal, listing and other verbatim blocks keep every space.
  - A no-break space is not whitespace to this rule.
- **`docs/asciidoctor-pdf-differences.md`**:
  - removes the four undecided entries;
  - adds the approved entry for split kerning tables (2026-12-19);
  - adds the approved entry for fonts a theme brings, which keep their own
    widths (2026-12-19);
  - adds the kerning that is left after rounding as undecided, with its
    measured worst case per line.
- **`LICENSING.md`** says the shipped Noto and emoji files are modified,
  keeps their licences and notices, and says that no reserved font name
  applies.

## Non-goals

- Fonts a user's theme brings. They keep their own widths. A line full to
  within about half a point can end one word earlier with such a font, and
  the user approved that on 2026-12-19.
- Tables, which are not rendered yet. Their cells get the width rule when
  tables are built.
- DejaVu Sans, the engine's last resort, which the reference does not have.
  It is not rescaled.
- Kerning across formatting, or between a word and a space. Both work as
  they do today.

## Layers touched

- `adocpdf-theme`: the font files and the reference data beside them. No
  code, and no new dependency.
- `adocpdf-typst`:
  - the emitter carries each place's width to the inline writer;
  - the inline writer collapses whitespace and writes soft hyphens out of
    the copied text.
- `adocpdf-asciidoc`: unchanged, unless design D5 finds that the parser
  already collapses something.
- `adocpdf-cli`: tests, and the reference corpus.
- `scripts/fonts`, `LICENSING.md` and the documentation.

No crate, dependency or architecture rule changes.

## Capabilities

### Modified Capabilities

- `theming`: the shipped fonts measure text as Prawn measures it.
- `inline-formatting`:
  - whitespace in prose is collapsed;
  - a soft hyphen is kept out of the copied text;
  - a word wider than its place is divided at that place's edge.
