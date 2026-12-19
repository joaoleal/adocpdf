## Context

Checked on 2026-12-17: Asciidoctor PDF 2.3.24 (its theme loader, its themes and
its theming guide), our branch at `939d3f6`, Typst 0.15.1.

### The theme language

Keys are flattened with `_`; a hyphen is an underscore, except in a role's name.
The theming guide documents **566** keys. Sorted by what it takes to honour each:

| Class | Keys | What they are |
|---|---|---|
| Can be honoured with what we render | 418 | text, boxes, spacing, page, title page, contents, header and footer text |
| Can be honoured, by a detour in Typst | 19 | see below |
| Waits for a construct we do not render | 129 | tables 45, images 18, buttons, keys and menus 25, links 9, footnotes 6, admonition icons 4, pictures in the header, footer and page, logo, covers, index, highlighting, rotated pages |
| Cannot be honoured | 0 | |

Families (`heading_h1_…`, `role_NAME_…`, `admonition_label_TYPE_…`) are counted
as the guide writes them, by example; the key table holds them as patterns. The
converter also reads some the guide does not list (`extends`, `quotes`,
`callout_list_*`, title page side margins and others); they are in the table too.

The 19 by a detour: the two `abstract_first_line_*` keys (Typst selects no first
line: the words that fit are measured, and the line broken there);
`heading_min_height_after`; `base_font_size_min`; thirteen border and rule
styles, of which `double` is two boxes; `page_mode` and `page_initial_zoom`
(written after layout, by `fix-captions-titles-and-outline`).

No key is out of reach, but two values are: the PDF's built-in Helvetica, Times
and Courier, which a PDF may name without holding them and Typst cannot
(D11 stands in for them), and WOFF or collection fonts, which the reference refuses too.

### Can existing themes be loaded unchanged?

Yes, and they should be. The language is small (about 300 lines of Ruby), its
corners are known, and the alternatives are worse: a format of our own would
need a converter and would lose every theme that exists, and "nearly the same"
would break them one by one. What a user loses is visible: 129 keys that wait
and are reported. The bundled `default` theme is the reference's own file, so
`$base_font_size` and the rest resolve to the same numbers.

**Rendered in the reference:**

| Theme | Reference |
|---|---|
| does not exist | logs an error, default theme, exit 0 |
| broken YAML | the same |
| `font-family: Nope` | stops: "Nope (normal) is not a known font" |
| `base: {font-size: abc}` | no warning; **all body text disappears** |
| `quote: {font-size: $nope * 2}` | warns of the unknown variable |
| `base: {font-colr: ff0000}`, `foo: {bar: 3}` | silent |
| extends nothing, `font-family: Helvetica` | plain Helvetica, nothing embedded |

### The YAML parser

| Crate | Version | Licence | Notes |
|---|---|---|---|
| **`saphyr-parser`** | 0.4.1 | MIT OR Apache-2.0 | events, released 2026-11, MSRV 1.85 |
| `saphyr` | 0.4.1 | MIT OR Apache-2.0 | resolves values its own way |
| `yaml-rust2` | 0.13.2 | MIT OR Apache-2.0 | the same, older line |
| `serde-saphyr` | 3.1.0 | MIT OR Apache-2.0 | needs `serde`, resolves values |
| `serde_yaml` | 0.9.34 | MIT OR Apache-2.0 | deprecated; in our lock file through Typst |

Verified with `saphyr-parser` 0.4.1: reads the reference's `base` and `default`
themes without an error; builds for `wasm32-unknown-unknown` and with Rust 1.92;
`cargo deny check licenses bans sources` passes with our `deny.toml`. It brings
`arraydeque` 0.5.1 (MIT OR Apache-2.0) and `thiserror`, which we have.

## Goals / Non-Goals

**Goals.** One theme language, the reference's. Every value checked before it is
used, every unused key reported, every file confined.

**Non-Goals.** See the proposal.

## Decisions

**D1. A crate of its own, `adocpdf-theme`, in the frameworks ring.** It depends
on `adocpdf-core` and `adocpdf-domain`, names `saphyr-parser`, and implements
`ThemeRepository`. `architecture.toml` confines the parser to it as it does
Typst and `asciidoc-parser`. Putting it in `adocpdf-typst` would tie the
language to the engine; in `adocpdf-host`, to the filesystem, which WASM lacks.
It has no file access of its own (D3). `adocpdf-cli` and `adocpdf-wasm` may
depend on it.

**D2. Events, not values.** A value parser decides that `000000` is the number
zero, `1e1e10` infinite and `no` false, and Ruby's Psych and a YAML 1.2 crate
disagree. With events we see the text and whether it was quoted, and apply
Psych's rules ourselves, after the same quoting of bare colours the reference
does to a user's file. Positions come with the events, which the report needs.

**D3. The domain hands the repository confined reading.** The port becomes
`load(&ThemeRequest, &ThemeFiles) -> Result<LoadedThemes, DomainError>`.
`ThemeRequest` is the document's theme, both directories and the names its
sections use. `ThemeFiles` is a domain service over the root, `PathResolver` and
`SourceStore`: it takes a path as written and its base, makes a `SandboxedPath`,
and reads. `SourceStore` gains `read_bytes` with a size limit. The adapter never
sees a path it could open itself. `LoadedThemes` has the `ThemeSet`, the fonts
and the report. `RenderDocument` calls it after parsing, as now.

**D4. A table drives everything.** One row for each key or pattern: name, kind
of value, and state (honoured, waits for a construct, no effect). The loader
reads by it, the report is made from it, and `docs/theming.md`'s inventory is
checked against it. A key is honoured only when a setter on the core model
exists for it.

**D5. From keys to the model.** Evaluation produces flat values; a second step
builds `Theme`, whose types validate. A value the model refuses is reported and
the inherited value stands: the loader keeps, for each key, the value before the
author's file. Geometry with no printable area is the exception, since no single
key is to blame, and stops the render.

**D6. Fonts.** `LoadedThemes` carries `FontCatalog`: family and style to face
bytes. `GEM_FONTS_DIR` means what ships with us. The typst crate adds the faces
to its book under the catalog's name, verified by the spike: a face's entry in
`FontBook` can be given another family, weight and style. Every face a catalog
names is read when the theme is loaded, as the reference checks that every one
exists then. A file that is not a font is set aside, and refused only where text
is set in it, as there, where a face is parsed only when it is used. The check
that a family has a face moves from `themes.rs` to the renderer, before layout,
and extends to the style a document uses. A family a key names that no catalog
has stops the render only where text is set in it, as in the reference, and the
refusal names the key and its line.

**D7. Failing as the reference does.** The document's theme missing or broken:
reported, default theme. A font missing: stop. Two departures: an escaping path
stops (the sandbox's existing rule), and a section's unknown theme stops (an
existing requirement; the reference has no such thing).

**D8. Today's default stays for a document that names no theme,** kept as a set
of values beside the bundled files until `match-default-page-and-text` removes
it. A document that names `default` gets the reference's file, as far as keys
are honoured.

**D9. Limits.** 1 MiB for a theme file, 32 files, 100,000 events after aliases,
64 levels, 32 MiB for a font, 128 MiB for all. Arithmetic works on finite
numbers; anything else is a value that means nothing.

**D10. `SkippedConstruct` gains an optional file name,** printed as
`adocpdf: skipped theme key "base_font_colr", which is not known at
themes/my-theme.yml line 3`.

**D11. The three built-in families.** Catalog entries for Helvetica, Times-Roman
and Courier ship with the themes, as the reference has them without any. Its
text in them is limited to the Windows-1252 characters, 218 of them, so that is
the cut. Measured on the twelve faces of Debian's `fonts-liberation`:

| | Bytes |
|---|---|
| whole | 4,360,440 |
| glyphs of the 218 characters | 474,292 |
| the faces' `kern` tables, whole | 41,490 |

So about 520 KB, plus character maps and names; the cut files themselves are made
in task 3.3. No character is missing in any face, and the advance widths of the
93 printable ASCII characters compared equal Adobe's metrics in all twelve.
Licence OFL-1.1 with the reserved names Liberation, Arimo, Tinos and Cousine: **a
cut font is a modified one and must not carry a reserved name**, so the files are
renamed, the licence text ships beside them, and the script that cuts them is
checked in. `deny.toml` is about crates and does not change.

Measured when the files were cut: Liberation's widths differ from Adobe's in
five characters of Helvetica (`¯ ± µ · ÷`) and in three to five of Times, its
kerning is not Adobe's, and its lines are taller than Prawn makes Adobe's. The
reference kerns with the AFM's pairs, except a pair with a space, and takes a
line's height from the AFM's ascender, descender and bounding box. So the cut
takes all three from Adobe's metrics, which the Prawn gem in the reference's
container ships: those five glyphs are narrowed or centred to Adobe's width,
Liberation's kerning is replaced by Adobe's pairs, and the vertical metrics
are Adobe's. The shapes stay Liberation's.

The PDF's other two built-in families, Symbol and ZapfDingbats, have no stand-in.
The loader knows both names: without a catalog entry for it, such a value is one
that means nothing (D5), reported with the inherited family kept. Any other
family nobody provides still stops the render, as in the reference (D7).

**D12. Fallback fonts are a feature of `adocpdf-theme`,** `fallback-fonts`, on in
`adocpdf-cli` and off in `adocpdf-wasm`; the gate's job for feature combinations
covers both. Where it is off, a theme whose fallback list names them loads
without them and reports it, and a host that supplies the files gets them.

**D13. The last resort.** DejaVu Sans Regular stands behind every typeface and
every fallback list. It is embedded today; this change keeps all six DejaVu
faces, because documents that name no theme still use them, and
`match-default-page-and-text` later removes the other five and not this one. The
emitter names it last in each font list, and the engine's own search through
every face it holds is turned off, so no other face can step in. What no face in
the list has is found by looking the document's characters up in the faces, in
the renderer, which returns them with the PDF for the report, sorted by code
point.

**D14. A theme's date and time.** Five keys in a group of their own, in the order
that `render-date-and-time` settles: below the command line and the document, above
`SOURCE_DATE_EPOCH` and the clock.

| Key | Written as | Example | Overridden by the header's |
|---|---|---|---|
| `render: date` | `--date` | `'2026-08-16'` | `localdate`, `docdate` |
| `render: time` | `--time` | `'14:30:00+02:00'` | `localtime`, `doctime` |
| `render: timezone` | `--timezone` | `Europe/Lisbon` | `render-timezone` |
| `render: date-format` | `--date-format` | `'%-d %B %Y'` | `render-date-format` |
| `render: time-format` | `--time-format` | `'%H:%M'` | `render-time-format` |

What each means, a date alone being midnight included, is in that change. A value
that means nothing, such as a zone the machine does not know, is reported and the
inherited one kept (D5). Rendered in the reference:

| Theme | Reference |
|---|---|
| `render: {date: '2026-08-16', time: '14:30:00 +0200'}` | ignored without a word, the theme works |
| `render: {date: 2026-08-16}` | "unspecified class: Date": **the whole theme is refused** |

We read the text of the value, with or without quotes (D2), so the second works
here; the guide for authors tells them to quote it. An offset such as `+02:00` and
a time need them for the same reason: YAML reads a number.

Attributes are resolved while the document is parsed, and its theme is known only
after. `render-date-and-time` parses once more where the header's settings ask for
it (its D8); the theme's are looked at in the same place, so there are two parses
at most. The theme is the first parse's. A theme that only a section names gives
none of the five: they are reported. The PDF's dates follow.

## Boundaries

- **Dependency direction.** `adocpdf-theme` → domain, core. The guard gains a
  table for it, and `saphyr-parser` nowhere else.
- **Injection.** Theme text is as hostile as a document's. Text goes through
  `string_literal`; lengths, colours and enumerations are printed from checked
  values. A property, as in `markup.rs`, sets every text key to arbitrary text
  and reads it back from the PDF.
- **Sandbox.** D3. Judged by where a path resolves. Reading between check and
  use has the same exposure as source files today.
- **Determinism.** A theme's date and time are part of what is given. Maps are ordered; no machine font is read; the working
  directory is not consulted, since a path is relative to the document or to the
  file that names it.

## Risks / Trade-offs

- [Asciidoctor PDF resolves a theme file against the working directory] → for
  `--theme` we do too, at the command line, where the input path is treated
  alike; in a document the base is the document's directory. Where the two
  differ, the file is reported missing.
- [The program and the WASM module grow] → see Fonts in the proposal; DejaVu goes or
  shrinks when the default changes.
- [Interim reports are long for a rich theme] → each line is true, and the list
  shrinks with each change.
- [A font is parsed by Typst's parser on an author's bytes] → the existing
  containment of a component's failure covers a crash. Whether it can be made to
  hang is **unverified**, so the fuzz target of task 5.1 feeds it fonts too.

## Migration Plan

One branch. `wide` and `large-print` keep their names and effect. Undone by
reverting; no document needs an edit either way.

## Approved by the user

On 2026-12-17, each a difference from the reference or a choice it does not make:

1. **A value that means nothing is reported, and the inherited value kept.**
   Example: `base: {font-size: abc}`. The reference says nothing and prints a
   page with no body text. We report the key and set 10.5 points.
2. **Keys that are unknown, or wait for a construct, are reported.** Example:
   `base: {font-colr: ff0000}`. The reference is silent.
3. **Helvetica, Times and Courier are Liberation Sans, Serif and Mono, cut
   down** to the characters the reference can print with them. Example:
   `base: {font-family: Helvetica}` without a catalog (D11).
4. **The fallback fonts are in the program and not in the WASM module.** Example:
   with `pdf-theme: default-with-font-fallbacks`, `日本` prints where the
   default theme prints boxes (D12).
5. **Characters that Helvetica, Times and Courier lack come from DejaVu Sans
   Regular.** Example: `→ ✓ ★` with `font-family: Helvetica`. The reference
   prints `¬` for each and logs a warning; we print the characters (D13).

6. **A theme file is looked for beside the document.** Example: `sub/book.adoc`
   says `:pdf-theme: red-theme.yml`, without a themes directory. The reference,
   run from the directory above, takes the file there (rendered); we take
   `sub/red-theme.yml`, so that the result does not depend on where the program is
   run from.
7. **A theme or font outside the project root stops the render.** Example:
   `:pdf-themesdir: /usr/share/x`. The reference reads it. `--project-root` widens
   the root.
8. **Symbol and ZapfDingbats are reported, and the inherited family kept.**
   Example: `base: {font-family: Symbol}`. The reference sets the text in the
   PDF's built-in Symbol (rendered; ZapfDingbats was not tried). We report the
   key, as for any value that means nothing, and go on (D11).
9. **Theme files and fonts have size limits.** Example: a theme file over 1 MiB
   stops the render (D9). The reference has none.
10. **The keys `render: date` and `render: time`**, which the reference does not
    have, accepted without quotes too; zone and format join them in the same group
    (D14).

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems":** no theme files, no fonts of an author's, the
  attributes that choose a theme.
- **Into "Kept on purpose":** a theme value that means nothing, a variable that
  does not exist included, keeps the inherited value; Helvetica, Times and
  Courier are embedded stand-ins of the same widths; characters they lack come
  from DejaVu Sans; Symbol and ZapfDingbats keep the inherited family; a theme file
  is looked for beside the document; a theme or font outside the project root
  stops the render; files have size limits. The fallback fonts are not in the WASM module, which is a
  difference of that build only.
- **The PDF is the same, we only report more:** theme keys that are unknown or wait
  for a construct; a character no typeface has.
- **Into "Open problems":** the keys that wait for a construct, by construct, with
  a link to the inventory in `docs/theming.md`.
- **Not a difference, but ours alone:** a section with a theme of its own; the group
  `render` with its five keys.

## Open Questions

None.
