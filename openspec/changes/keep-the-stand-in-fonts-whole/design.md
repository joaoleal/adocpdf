## Context

`scripts/fonts/cut-stand-ins.py` makes twelve stand-ins from Liberation 2.1.5,
as Debian's `fonts-liberation 1:2.1.5` ships it. It:

- subsets each face to Windows-1252's 218 characters, of about 2,300;
- drops GSUB, GPOS, GDEF, the legacy `kern` table and the hinting;
- narrows or centres the glyphs whose widths differ from Adobe's: `¯ ± µ ·
  ÷`, 3 to 5 a face;
- adds Adobe's kerning as a `kern` feature, without pairs with a space;
- sets the ascender, descender and line gap from Adobe's AFM files.

The twelve files total 233 KB and are always compiled in.

The user chose whole fonts on 2026-12-19, Liberation rather than TeX Gyre.

Verified with fontTools 4.60.1, in Liberation 2.1.5:

| Face | Legacy `kern` table | GSUB features | GPOS features |
|---|---|---|---|
| Sans Regular | yes | `ccmp dlig subs sups` | `kern mark mkmk` |
| Sans Bold Italic | yes | `ccmp dlig locl subs sups` | `kern mark mkmk` |
| Serif Regular | yes | `ccmp dlig subs sups` | `kern mark` |
| Mono Regular | no | `ccmp dlig subs sups` | `mark` |

The twelve uncut files total 4,360,440 bytes.

## Decisions

**D1. Keep every glyph.** The script no longer subsets. It still drops the
hinting: Typst does not use it, and it is a large part of each file. It
still drops `FFTM` and keeps the source's timestamps, so that a second run
writes the same bytes.

**D2. Layout features: keep them, without Liberation's kerning.**

- **The two kernings would fight.** The shaper applies every lookup of the
  `kern` feature. Adobe's pairs added beside Liberation's would kern a pair
  that both list twice, and would kern pairs that Adobe does not.
- **So Liberation's own kerning goes:** the `kern` feature's lookups in GPOS,
  and the legacy `kern` table, which a shaper reads when GPOS has no `kern`.
  Adobe's pairs are added as the only `kern` feature.
- **The rest stays.** `ccmp`, `mark` and `mkmk` compose and place accents.
  The added Greek, Cyrillic and Hebrew need them, and without them an accent
  typed as a combining mark would sit wrong. `dlig`, `subs`, `sups` and `locl`
  stay too: the engine asks for none of the first three, and `locl` applies
  only under a language a theme names.
- **None of these changes a Windows-1252 character's advance.** `ccmp`
  could, in principle, compose a sequence into one glyph. To check that it
  does not:
  - the width test shapes each character, not only reads its advance;
  - the `stand-ins` document of the reference corpus must still match.

  If the result differs, the fallback is to drop GSUB and GPOS as today and
  keep only Adobe's `kern`. That choice would be recorded here with the
  measurement.

How Adobe's feature is added to an existing GPOS with feaLib, without
rebuilding the other features, is **not verified**. If feaLib cannot add it
in place, the script builds the `kern` lookups in a scratch font and merges
them into the face's GPOS.

**D3. Widths, kerning and line heights are Adobe's, as now.** Only the 218
Windows-1252 characters have Adobe widths; every other glyph keeps
Liberation's. That is the only choice: Adobe's metrics stop at 315
characters and say nothing of Greek or Cyrillic.

**D4. The size, and the WASM build.** The binary grows by about 4.1 MB:
4.36 MB of whole faces, less the 233 KB cut ones, before what the hinting
gives back. Task 1.1 measures the actual growth of the release binary and
records it here.

The fonts move behind a new cargo feature of `adocpdf-theme`,
`stand-in-fonts`. `adocpdf-cli` turns it on, as it turns on
`fallback-fonts`.

Without the feature:

- `shipped.rs` has no stand-ins;
- a theme that names Helvetica, Times-Roman or Courier without a catalog is
  reported once per family, naming it;
- the text is set in the family the default theme gives the same text:
  Noto Serif for body text and headings, M+ 1mn for code.

The cost of that is visible. A WASM user of the `base` theme gets the
default theme's fonts, and lines break elsewhere. That is a difference only
in a build without the feature, as the fallback fonts already are. It is
recorded beside "The fallback fonts are not in the WASM module", and put to
the user with the measured size.

**D5. The licence.**

- `LICENSE-stand-ins` keeps the OFL 1.1 and Liberation's copyright notice.
  Its preamble changes: the files are modified versions with all of
  Liberation's glyphs, their hinting removed, the widths of a few
  characters, the kerning and the vertical metrics changed, and they are
  renamed.
- `LICENSING.md` loses "cut down to Windows-1252".
- The reserved names Liberation, Arimo, Tinos and Cousine stay out of every
  name record, and `no_stand_in_bears_a_name_its_licence_reserves` still
  checks it.

**D6. Tests.**

- `each_character_is_exactly_as_wide_as_adobe_says`: the widths, as now, and
  measured by shaping (D2).
- `each_stand_in_sets_every_character_of_windows_1252`: as now.
- `only_adobes_pairs_are_kerned`: a pair that Liberation kerned and Adobe
  does not, such as `T` and `y` in Courier, or a pair of Liberation's that is
  absent from the AFM, is not kerned.
- `greek_and_cyrillic_in_helvetica_are_set_in_its_stand_in`: the PDF's font
  for those glyphs is the stand-in, and nothing is reported.
- `the_base_theme_without_the_stand_ins_is_reported`: a test built without
  the feature, in the feature-combination job of the gate.
- The reference corpus's `stand-ins` document, unchanged.

## Boundaries

- **Determinism.** The fonts are fixed bytes in the repository, built
  reproducibly. Nothing is read from the machine at run time. The feature
  is chosen at build time, not run time.
- **Injection and sandbox.** Neither is touched.
- **Dependencies.** No new crate. fontTools stays a maintainer's tool.

## Risks / Trade-offs

- **About 4 MB more in the command line's binary.**
- **The shaping features could move a glyph.** D2 says how that is caught,
  and the fallback.
- **The WASM build without the stand-ins renders the base theme in other
  fonts.** That is put to the user.
