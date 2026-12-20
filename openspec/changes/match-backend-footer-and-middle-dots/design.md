## Context

Measured with Asciidoctor PDF 2.3.24 in the pinned container, by printing the
attributes of a converted document and by instrumenting the converter.

## Decisions

**D1. The backend's attributes are set when the parser is built.** The
reference defines, for an article: `backend` `pdf`, `backend-pdf`,
`backend-pdf-doctype-article`, `basebackend` `html`, `basebackend-html`,
`basebackend-html-doctype-article`, `filetype` `pdf`, `filetype-pdf`,
`htmlsyntax` `html`, `outfilesuffix` `.pdf`; for a book, the same with
`-doctype-book`. A document's `:backend: html5` and `:outfilesuffix: .x` change
nothing there. Everything else may be changed or unset, in the header and in
the body: `:backend-pdf!:` hides `ifdef::backend-pdf[]` content, and
`:filetype: html` reads back as `html`.

`asciidoc-parser` 0.31.3 derives `basebackend`, `filetype` and the flags from
`backend`, and treats the flags as read-only: a document's assignment to one is
ignored. So `backend` is set to `pdf` through the API, locked, and
`outfilesuffix` likewise; each flag the reference defines is set as an
attribute of its own that the document may change, which the parser reads
before what it derives; the flags it derives that the reference does not have
(`basebackend-pdf` and `basebackend-pdf-doctype-*`) are set as unset. The
doctype-joined flags need the doctype, which only the header knows: where the
source mentions `-doctype-` at all, the header is read first for it.

Left as they are, because the parser derives them before it reads anything
set: `{basebackend}` is `pdf`, not `html`, and `filetype` cannot be changed by
the document. Unverified whether upstream would take a change; no issue is
filed from here.

The rounds in which conditionals are settled use the same parser, so they see
the same attributes. Nothing here reads a file or the clock; the sandbox and
determinism are untouched.

**D2. The footer's text is placed as the reference places it.** Instrumented:
the converter computes the line's metrics once, with the document's base font
at its base size (`calc_line_metrics`): the leading is the footer's line
height times that size less the size, and the room above a line is half the
leading and the font's line gap, below it half the leading. The text box
starts at the footer's top, below its padding and half its rule, and is as
tall as the footer less its padding, half its rule and those two rooms. In the
box the line is `ascender + descender` of the footer's own font tall, at the
top, centred or at the bottom. The converter raises a centred box by half the
descender and Prawn lowers it by as much, so the two cancel.

Ours added the leading of the footer's own size above the line, counted the
line gap in the line's height, and lowered a centred line by half its
descender. Under the default theme (top, line height 1, no line gap) the two
agree, which is why the corpus never showed it. Measured, the page number of
the base theme: reference 827.28 from the top, ours 831.75; a default theme
centring its footer: 833.44 and 834.76.

**D3. A run of middle dots is set in the Taiwan style of Chinese
punctuation.** Typst 0.15.1 narrows each of two neighbouring characters it
takes for Chinese or Japanese punctuation, U+00B7 among them, in every
language but traditional Chinese of Taiwan and Hong Kong
(`calculate_adjustability`, `cjk_punct_style`). No text setting turns it off.
So a run of two or more `·` is set with `lang: "zh", region: "TW"`. What else
that changes, checked in the engine's source: line breaking follows the
paragraph's language, not the run's; hyphenation does not touch a dot; the
dot is not of Chinese script, so no space is added beside it; the fonts have
nothing for that language that would change the shape. The wrapper is built
from no source text: the dots still go through `string_literal`, so the
injection boundary is unchanged.

## Risks / Trade-offs

- [The parser's own derivation changes] → a test pins each attribute, so an
  upgrade that changes what is derived fails it.
- [A later Typst narrows dots in the Taiwan style too] → the reference
  document measures five dots.
