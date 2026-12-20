## Why

Rendering published themes and documents beside Asciidoctor PDF found three
places where our pages differ from the reference's, none of them a choice
anyone made:

- `ifdef::backend-pdf[]` drops its content. The parser converts for HTML
  unless told otherwise, so a document that keeps text for print loses it,
  and silently. Published documents rely on the condition, Asciidoctor PDF's
  own `chronicles` example among them.
- A footer that the theme centres or puts at the bottom is lower than the
  reference's: 4.5 points under the base theme, 1.3 under a default theme
  with `footer: vertical-align: middle`.
- Two middle dots side by side are narrower than one each: the layout engine
  takes `·` for Chinese and Japanese punctuation and narrows each of a pair.
  Five dots are 10.9 points wide in Helvetica at 12 points, not 16.7.

## What Changes

- **The document is converted for PDF**, as Asciidoctor PDF converts it:
  `backend` is `pdf`, with `backend-pdf`, `filetype` `pdf` and `filetype-pdf`,
  `basebackend-html` and `htmlsyntax` `html`, the flags that join them to the
  doctype, and `outfilesuffix` `.pdf`. `backend` and `outfilesuffix` are fixed,
  as there; a document may unset or change the others, as there.
- **A centred or bottom footer stands where the reference puts it.** Its text
  is placed in the room the reference gives it: the footer's height less its
  padding, its rule, and the room above and below a line of the document's
  base text at the footer's line height.
- **Middle dots side by side keep their width.**

## Non-goals

- What the parser derives itself: `{basebackend}` reads `pdf` here and `html`
  there, and a document cannot change `filetype`. Both are fixed in
  `asciidoc-parser`, which derives them from `backend` and lets nothing else
  set them; they are recorded as open problems.
- Other punctuation of Chinese and Japanese that the engine narrows in pairs,
  such as `」「`: that is text in those languages, where the narrowing is the
  typesetting their rules ask for, and is not asked for here.
- A header: there is none yet (`theme-running-content`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `document-rendering`: the backend's attributes; the footer's place.
- `inline-formatting`: middle dots.

## Impact

- `adocpdf-asciidoc` (frameworks): the parser's attributes, in `parser.rs`.
- `adocpdf-typst` (frameworks): the footer in `page.rs`; the text of a run in
  the inline emitter.
- No new dependency, no change to the domain or the model.
