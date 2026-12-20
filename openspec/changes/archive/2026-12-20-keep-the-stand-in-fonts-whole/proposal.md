## Why

A theme may name Helvetica, Times-Roman or Courier without a catalog, as the
base theme does. Asciidoctor PDF names those fonts in the PDF without
embedding them, and prints `¬` for any character outside Windows-1252, Greek
and Cyrillic included. The coordinator checked this with asciidoctor-pdf
2.3.24.

The layout engine sets only text whose font it holds, so adocpdf embeds
stand-ins: Liberation Sans, Serif and Mono 2.1.5, with Adobe's widths,
kerning and line heights. Today they are cut down to Windows-1252's 218
characters.

The user does not want partial fonts shipped. On 2026-12-19 they chose
option A: whole Liberation fonts, with Adobe's numbers applied as today. The
coordinator confirmed the licence allows it. Liberation is under the SIL OFL
1.1, which lets a modified version be bundled with software if it does not
use the reserved names Liberation, Arimo, Tinos and Cousine, and if the
copyright notice and the licence go with every copy.

## What Changes

- **The stand-ins keep every glyph of Liberation 2.1.5**, about 2,300
  characters a face, Greek, Cyrillic and Hebrew included.
- **The same numbers as today are applied:**
  - Adobe's widths for the 218 characters of Windows-1252, with the 3 to 5
    glyphs a face that differ narrowed or centred, as now;
  - Adobe's kerning, without pairs with a space;
  - Adobe's ascender, descender and line gap.
- **Layout features stay, except Liberation's own kerning.** Liberation's
  `kern` lookups and its legacy `kern` table are removed, because they would
  add to Adobe's pairs. The other features, such as composing and placing
  accents, stay so that the added scripts set correctly.
- **The names stay `adocpdf-*`,** as the OFL requires of a modified version.
- **Characters beyond Windows-1252 come from the stand-in itself**, no longer
  from DejaVu Sans, where Liberation has them.
- **The fonts stay out of the WASM build where that is practical.** A cargo
  feature, on for the command line, carries them. Without it, a theme naming
  one of the three is reported and its text is set in the default theme's
  families. The user approved this in principle on 2026-12-19.
- **The page hands the stand-ins in.** Approved on 2026-12-19: the WASM API
  accepts the stand-ins from the page that hosts it, fetched only when a
  theme names one of the three, and checked against the same font limits
  as a theme's fonts. Until the page hands them in, or if it cannot, the
  family is reported and the default theme's fonts are used (design D7).
- **`LICENSING.md`** says the files are no longer cut to Windows-1252.
- **`docs/asciidoctor-pdf-differences.md`** records the approval of
  2026-12-19. The reference prints `¬` outside Windows-1252; ours prints the
  character itself.

## Non-goals

- Any change to a width, a kerning pair or a line height. Text breaks and
  stands where it does now.
- Symbol and ZapfDingbats, which stay reported.
- Fonts read from the machine the program runs on.

## Layers touched

- `adocpdf-theme`: the font files, the list of shipped fonts and the new
  feature.
- `adocpdf-cli`: the feature and tests.
- `adocpdf-domain`: the request carries the faces handed in (design D7).
- `adocpdf-theme`: it reads and checks them. The binding in `adocpdf-wasm`,
  empty today, is left to the change that writes the module.
- `scripts/fonts`, `LICENSING.md` and documentation.

## Capabilities

### Modified Capabilities

- `theming`: the fonts that stand in for Helvetica, Times and Courier are
  whole fonts.
