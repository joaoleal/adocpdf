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

**D1. Keep every glyph.** The script no longer subsets characters. It keeps
every glyph a character or a kept feature reaches; about 100 a face that
nothing reaches are dropped by the subsetter, which is the tool that removes
Liberation's kerning lookups. It still drops the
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

**D4. The size, and the WASM build.** The binary was expected to grow by
about 4.1 MB, before what the hinting gives back. Measured: without hinting
the twelve faces are 2.28 MB, and the release binary grew by 2,072,792
bytes, from 51,278,992 to 53,351,784.

The fonts move behind a new cargo feature of `adocpdf-theme`,
`stand-in-fonts`. `adocpdf-cli` turns it on, as it turns on
`fallback-fonts`.

Without the feature:

- `shipped.rs` has no stand-ins;
- a theme that names Helvetica, Times-Roman or Courier without a catalog is
  reported once per family, naming it;
- the text is set in the family the default theme gives the same kind of
  text: Noto Serif for Helvetica and Times-Roman, which themes use for body
  text and headings, and M+ 1mn for Courier, which they use for code. The
  family is replaced whole, whatever text a theme sets in it.

The cost of that is visible. A WASM user of the `base` theme gets the
default theme's fonts, and lines break elsewhere. That is a difference only
in a build without the feature, as the fallback fonts already are. The user
approved keeping the stand-ins out of the WASM build, in principle, on
2026-12-19, and asked what happens when a theme needs them there. D7 is the
answer, approved the same day: the page hands them in. The report and the
default theme's fonts above are what happens until it does, or if it
cannot.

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

**D7. The host hands the stand-ins in.** Approved by the user on
2026-12-19: "The page will fetch fonts when needed". The WASM module does
not carry the stand-ins; its API accepts font files from the page that
hosts it. The page fetches the twelve files only when a
theme names Helvetica, Times-Roman or Courier, so a user of the default
theme downloads nothing more. If the page does not hand them in, or cannot
fetch them, the render goes on as D4 says: the family is reported and the
default theme's fonts are used.

`adocpdf-wasm` is empty today. What this decision settles is the contract
the binding will be written against, not the binding:

- **The request carries them.** `RenderRequest` gains the fonts handed in: a
  domain value of named files, each name one of the twelve stand-in faces,
  validated on construction, so an unknown name cannot be represented. The
  names are the file names the project publishes beside the module. The
  command line hands in none; its build has the stand-ins compiled in.
- **They are checked as a theme's fonts are.** A face handed in is read by
  the same path in `adocpdf-theme` as a font a catalog names. It is held to
  `font-file-size`, counted against `font-total-size`, `font-files` and
  `font-faces` (see `configure-the-limits`), and parsed by the same code.
  Only the faces a theme of the render uses are read and counted; the rest
  are ignored, as "Fonts cost what a document uses" requires.
- **A face that fails a check is as good as not handed in.** A face past
  `font-file-size`, the face that takes the total past `font-total-size`
  and every one after it (Helvetica, Times-Roman, then Courier, each
  regular, bold, italic and bold italic), and bytes that are not a font are
  each refused and reported, naming the face and the limit or the fault.
  Whether bytes are a font is judged by their table directory: a TrueType
  or OpenType signature, a directory inside the file, and the `cmap`,
  `head`, `hhea`, `hmtx` and `maxp` tables. Bytes that pass that and still
  cannot be read stop the render, as a theme's own font does.
  Text that would have used the face is then set as if nothing had been
  handed in: the family is reported and the default theme's fonts are
  used. The render does not stop. That departs from a theme's own font,
  where unreadable bytes stop the render, because the page is not the
  author: bytes it could not fetch whole are a failed fetch, not a mistake
  in the document.
- **Only where the build lacks them.** A build with `stand-in-fonts` ignores
  what is handed in for those names, so the shipped faces cannot be
  replaced.
- **Determinism.** The files handed in are inputs, like the document and the
  date. They are kept in order of their names, never of arrival, so the
  same files give byte-identical output. A build without the feature, handed
  the twelve published files, is expected to give the same bytes as a build
  with it; a test checks it, and any difference is put to the user.
- **What is not checked.** The module cannot tell the published files from
  other fonts under the same names. Output matches the reference only with
  the published files, as a theme with its own fonts matches only with
  those fonts.

The fallback fonts of "The fallback fonts are not in the WASM module" could
come the same way. That is not part of this decision.

Task 1.4 builds the contract in the domain and in `adocpdf-theme`, tested
through the build without the feature. The binding in `adocpdf-wasm` is
left to the change that writes the module.

## Boundaries

- **Determinism.** The fonts are fixed bytes in the repository, built
  reproducibly. Nothing is read from the machine at run time. The feature
  is chosen at build time, not run time.
- **Injection and sandbox.** Neither is touched. Faces handed in are bytes
  in the request, not paths, so nothing is read from a filesystem.
- **Dependencies.** No new crate. fontTools stays a maintainer's tool.

## Risks / Trade-offs

- **About 4 MB more in the command line's binary.**
- **The shaping features could move a glyph.** D2 says how that is caught,
  and the fallback.
- **The WASM build without the stand-ins renders the base theme in other
  fonts** until the page hands them in (D7), or when it cannot.
