## Why

A callout is printed as a plain digit inside the code (`puts 1 # <1>` becomes
`puts 1 1`), and the list that explains it has bullets. A reader cannot tell
the digit from the code, nor match it to its explanation, and nothing is
reported. Numbered lists print `1.` at every depth and drop `[upperroman]` and
its kin, so "see step 2.b" has nothing to point at. All of this is content, not
looks, so it comes first.

So does text that is lost. A run of characters with no place to break, such as a
key or a hash, goes off the edge of the page when it is wider than its line,
and what is off the page cannot be read. Code shows it most, but paragraphs,
headings, titles, lists and the contents do the same.

A verse loses its shape: where a line begins with formatting, it is joined to the
one before ("Roses are redViolets are blue"), and its indents are dropped.

## What Changes

- **Callouts** print as circled numbers, in the code and in the list below it,
  as in Asciidoctor PDF. The comment mark that hides a callout from a compiler
  (`#`, `//`, `--`, `;;`, `<!--N-->`) is removed with it. The list counts its
  own items from 1. Its title is still printed, a difference the user has
  already approved.
- **Numbered lists** change numeral with depth: `1.`, `a.`, `i.`, `A.`, `I.`.
  `[decimal]` (prints `01.`), `[loweralpha]`, `[upperalpha]`, `[lowerroman]`,
  `[upperroman]` and `[lowergreek]` are honoured, so are negative starts and
  `%reversed`, and `[none]`, `[unstyled]`, `[unnumbered]` and `[no-bullet]`
  leave the numeral out.
- **Bullets** follow Asciidoctor PDF by depth: a disc, a circle, then squares.
  The depth counts numbered lists too.
- **Description lists** declared `[ordered]` or `[unordered]` are set as such
  lists, with the term in bold before its text.
- **A run of characters wider than its line goes on in the next line**, in code
  and everywhere else, as in Asciidoctor PDF. Lines with spaces already wrap,
  and do not change.
- **A verse keeps its lines and indents**, whatever a line begins with.
- **All of it comes from the theme.** The callout glyphs, their colour and
  typeface, and the characters used as bullets are theme values from the first
  commit. The theme file that lets an author change them arrives with
  `load-theme-files`; nothing here has to move when it does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `document-rendering`: no text is set outside the page because it cannot be
  broken.
- `block-constructs`: a verse's lines and indents; new requirements for callouts, numeral styles and bullets
  by depth. "Lists render with their structure" lets a list ask for no marker.
  Its text is longer than validation accepts for a changed requirement, so three
  of its rules move, word for word, to requirements of their own; none changes
  meaning, and every scenario stays.
- `theming`: a theme carries the callout and bullet styles.

## Non-goals

- `%autofit`, which makes code smaller instead of breaking it, the box around
  code, its typeface and the callout list's spacing:
  `match-default-blocks`.
- Reading the new values from a theme file: `load-theme-files`.
- Links from a callout to its explanation. Asciidoctor PDF makes none.
- `icons` and callout images. Asciidoctor PDF's callouts are glyphs whatever
  `icons` says.
- No recorded decision is reopened.

## Impact

**Layers.** `adocpdf-core`: a callout in verbatim content, callout lists, a
numeral style, a colour value, and callout and bullet styles on `Theme`.
`adocpdf-domain`: the depth of a list is carried in the plan.
`adocpdf-asciidoc`: the mapper keeps callouts, list styles and the lines
of a verse.
`adocpdf-typst`: emits both, breaks runs that are too wide, and embeds one more face. `adocpdf-cli`: tests.

**Fonts.** M+ 1mn Regular, Asciidoctor PDF's subset: 63,040 bytes, M+ licence
(free use, copying and distribution, modified or not). It is the face the
reference takes these glyphs from; DejaVu Sans has only 1 to 10 and DejaVu Sans
Mono none.

**Documentation.** `docs/asciidoc-support.md`: the callout rows become
`honoured`; the list rows gain their styles. `LICENSING.md`: the new face.

**Dependencies.** None; `architecture.toml` is unchanged.

**Order.** First of eight. Builds on `render-document-structure`.
