# Licensing

`adocpdf` is licensed **Apache-2.0**. The full text is in [`LICENSE`](LICENSE)
at the repository root.

That choice is constrained rather than free, and it is worth stating plainly so
it is not discovered later by someone preparing a release.

## The engine forces Apache-2.0

The layout engine is embedded, not shelled out to, so its licence applies to
anything distributed containing it:

| Crate | Version | Licence |
|---|---|---|
| `typst` | 0.15.1 | **Apache-2.0** |
| `typst-layout` | 0.15.1 | **Apache-2.0** |
| `typst-pdf` | 0.15.1 | **Apache-2.0** |

These are Apache-2.0 **only** — not the MIT/Apache dual licence common
elsewhere in the Rust ecosystem. Anyone redistributing `adocpdf`, in source or
binary form, inherits Apache-2.0 obligations from the engine. Relicensing
`adocpdf` under anything incompatible would mean replacing the engine.

## Other dependencies

Permissively licensed and compatible:

| Crate | Version | Licence | Where |
|---|---|---|---|
| `asciidoc-parser` | 0.29.19 | MIT OR Apache-2.0 | `adocpdf-asciidoc` |
| `clap` | 4.6.6 | MIT OR Apache-2.0 | `adocpdf-cli` |
| `thiserror` | 2.0.20 | MIT OR Apache-2.0 | `adocpdf-domain` |
| `toml` | 1.1.4 | MIT OR Apache-2.0 | `xtask` (tooling) |
| `saphyr-parser` | 0.4.1 | MIT OR Apache-2.0 | `adocpdf-theme` |
| `pdf-extract` | 0.12.0 | MIT | `adocpdf-cli` (tests only) |

`adocpdf-core` has no third-party dependencies at all.

## The bundled themes and their fonts

`crates/adocpdf-theme/assets/` holds Asciidoctor PDF's own theme files,
taken unchanged from version 2.3.24, and the fonts its default theme uses,
taken from the same version and modified as described below. They are
compiled into the binary, so they are redistributed with every copy.

| Files | Licence | Full text, in `crates/adocpdf-theme/assets/` |
|---|---|---|
| `themes/*-theme.yml`, but for our `wide` and `large-print` | MIT | `themes/LICENSE-asciidoctor-pdf` |
| `fonts/notoserif-*`, `fonts/notosans-*` | Apache-2.0, or the SIL Open Font License 1.1 their files name | `fonts/LICENSE-noto`, `fonts/LICENSE-noto-ofl` |
| `fonts/mplus1mn-*` | the M+ licence: free to use, copy and distribute, modified or not | `fonts/LICENSE-mplus` |
| `fonts/mplus1p-regular-fallback.ttf` | the M+ licence | `fonts/LICENSE-mplus` |
| `fonts/notoemoji-subset.ttf` | Apache-2.0, as Asciidoctor PDF's `NOTICE.adoc` gives it, or the SIL Open Font License 1.1 its file names | `fonts/LICENSE-noto`, `fonts/LICENSE-noto-ofl` |
| `fonts/adocpdf-sans-*`, `fonts/adocpdf-serif-*`, `fonts/adocpdf-mono-*` | SIL Open Font License 1.1 | `fonts/LICENSE-stand-ins` |

The Noto and M+ fonts are subsets that the Asciidoctor PDF project cut; each
`ABOUT-` file beside them says how.

**We modify them.** `scripts/fonts/rescale-like-prawn.py` draws each Noto face
and the emoji face again at 16,000 units per em, and gives every glyph the
width Prawn measures it by, cut down to a whole thousandth of an em, so that
text breaks where it breaks in Asciidoctor PDF. It sets their ascender,
descender and line gap the same way, and keeps their kerning, scaled. The M+
faces keep their outlines and widths; only the ascender, descender and line
gap their `hhea` table gives are made the ones their OS/2 table gives. The
script checks each original against a pinned SHA-256, and the `ABOUT-` files
say so beside the fonts.

- **Noto, Noto Emoji:** Asciidoctor PDF's `NOTICE.adoc` gives them as
  Apache-2.0, and `LICENSE-noto` holds that text; the files themselves say,
  in their name table, that they are under the SIL Open Font License 1.1,
  and `LICENSE-noto-ofl` holds that text with their copyright notices. Both
  texts ship, so either reading is met. Both permit modified versions. Apache-2.0 asks that a modified file carry
  a prominent notice that it was changed: this section, and the line in each
  `ABOUT-` file, are that notice. The OFL asks that a modified version stay
  under the OFL, not be sold by itself, and not use a Reserved Font Name.
  No Reserved Font Name is declared: the copyright notice in each file,
  "Copyright 2012 Google Inc. All Rights Reserved." (2013 for the emoji),
  names none. Each file also says "Noto is a trademark of Google Inc."; the
  files keep their names, as Asciidoctor PDF's own modified subsets do.
- **M+:** the M+ licence permits use, copying and distribution, modified or
  not, and reserves no name.

Their licence texts and notices are kept unchanged beside them.

`mplus1p-regular-fallback.ttf` and `notoemoji-subset.ttf` are the fonts that
`default-with-font-fallbacks` names. They are compiled in only with the
`fallback-fonts` feature of `adocpdf-theme`, which the command-line program
turns on; a build without it does not carry them.

The `adocpdf-*` fonts stand in for Helvetica, Times-Roman and Courier, which a
theme may name without a catalog. They are Modified Versions of Liberation Sans,
Serif and Mono 2.1.5, with every character Liberation has, made by
`scripts/fonts/cut-stand-ins.py` and renamed,
because the licence reserves the names Liberation, Arimo, Tinos and Cousine
for the originals. The OFL lets them be bundled and sold with software, as here,
but never sold alone, and requires the copyright notice and the licence to go
with every copy: `LICENSE-stand-ins` holds both.

Their widths, kerning and line heights are not Liberation's but Adobe's, read
from the Core 14 AFM files that the Prawn gem ships, so that text breaks as it
does in Asciidoctor PDF. Adobe's notice lets those files be used "for any
purpose and without charge, with or without modification". No AFM file is in
this repository or in a build: the fonts carry the numbers, and
`crates/adocpdf-theme/reference/stand-in-widths.txt` lists the widths a test
holds them to. Liberation's own kerning is removed; its other layout features,
which compose and place accents, are kept. They are drawn at 16,000 units per
em, where Adobe's thousandths are exact, or at 1,000 for the two bold Sans
faces, where one of Liberation's anchors would not fit 16,000.

They are compiled in only with the `stand-in-fonts` feature of
`adocpdf-theme`, which the command-line program turns on. A build without it,
as the WASM module is to be, does not carry them; the page that hosts it may
fetch them and hand them in, and then they travel with that page, under the
same licence.

## The font of last resort

`crates/adocpdf-typst/assets/fonts/DejaVuSans.ttf` is compiled into the binary,
so it is redistributed with every copy. It sets the characters a theme's own
fonts lack.

- **Licence:** Bitstream Vera (DejaVu changes are public domain).
- **Full text:** `crates/adocpdf-typst/assets/fonts/LICENSE-DejaVu.txt`.

The licence requires that **the copyright and permission notice be included with
every copy of the font software**. Because the font is embedded in the binary,
this means `LICENSE-DejaVu.txt` must be distributed alongside any build of
`adocpdf` — including binary-only releases.

It also forbids using the names "Bitstream" or "Vera" in the names of modified
versions of the font. We do not modify the font, so this does not currently
apply, but subsetting or renaming it later would need care.

## The policy is enforced, not just described

Everything above is checked mechanically by `cargo deny check licenses`, a job
in `scripts/ci/gate.sh`. The allow-list lives in [`deny.toml`](deny.toml) and is
exhaustive: a dependency whose licence is not on it fails the build, so adding
one is a deliberate, reviewed edit rather than something that arrives with a
transitive version bump.

Strong copyleft — GPL, AGPL, LGPL, MPL — is absent from the list by
construction. Two crates in the tree do name a copyleft licence, and both are
disjunctions offering a permissive alternative that the allow-list selects:

| Crate | Licence | Reached via |
|---|---|---|
| `self_cell` | `Apache-2.0 OR GPL-2.0-only` | `asciidoc-parser` |
| `r-efi` | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | UEFI targets only |

Neither obliges this project to anything copyleft. They are recorded so a future
reader does not rediscover them and assume something is wrong.

The allow-list was derived from a survey of the actual dependency tree, not from
expectation — which is how `Unicode-3.0` (27 crates, via the ICU stack the
layout engine pulls in for text segmentation) came to be on it.

## Before releasing

- Ship `LICENSE-DejaVu.txt`, `LICENSE-asciidoctor-pdf`, `LICENSE-noto`,
  `LICENSE-noto-ofl`, `LICENSE-mplus` and `LICENSE-stand-ins` with every
  binary artefact. `crates/adocpdf-cli/tests/licences.rs` checks that
  each of them exists.
- Ship [`LICENSE`](LICENSE), the Apache-2.0 text, and a NOTICE file if one is
  added.
- Re-check this file whenever a dependency is added — `architecture.toml` makes
  every new dependency an explicit edit, and `deny.toml` will reject an
  unfamiliar licence outright. Both are moments to record the change here.
