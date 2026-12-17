## Why

With the default look in place, what a theme of Asciidoctor PDF can do and ours
cannot is mostly in the margins: the words in the header and footer. House
styles are made of them, a document title at the left and "Page 3 of 12" at the
right. The user's minimum is everything Asciidoctor PDF's themes offer for what
we render; this change closes the list.

## What Changes

- **Headers and footers with content**: left, centre and right, for right-hand
  and left-hand pages, with page numbers and counts, the titles of the document,
  part, chapter and section, and any attribute of the document.
- **Their layout**: columns, rules between them, height, margins, padding,
  background and vertical place.
- **`noheader`** beside `nofooter`, and `pdf-folio-placement`.
- **Pages in columns** (`page: columns`), side margins for print
  (`margin-inner`, `margin-outer` with `media=prepress`), indented sections.
- **Breaks before chapters and parts** as the theme says
  (`heading: chapter-break-before` and its kin).

By default nothing changes: there is no header, and the footer has the page
number.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `document-rendering`: what headers and footers say and on which pages.
- `theming`: columns, side margins, section indent, breaks.

## Non-goals

- Pictures in headers, footers and page backgrounds, and covers: they wait for
  images (tier 3).
- Any other AsciiDoc macro in a header's text: links and images are reported.
- Two sections on one page with a header each.
- No recorded decision is reopened.

## Impact

**Layers.** `adocpdf-core`: the content of headers and footers as a checked
template, page columns. `adocpdf-domain`: attributes a template uses are
resolved. `adocpdf-asciidoc`: turns a template's text into inline content, and
`noheader`. `adocpdf-theme`: rows of the key table. `adocpdf-typst`: emission.

**Dependencies.** None.

**Documentation.** `docs/theming.md`: after this, every key is honoured or waits
for a named construct. `docs/asciidoc-support.md`, README.

**Order.** Last of eight. Needs `load-theme-files` and, for the footer's style,
`match-default-page-and-text`; independent of `match-default-blocks`, and may be
done before it.
