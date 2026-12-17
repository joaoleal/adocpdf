## Why

A page break inside a delimited block stops the whole render. `<<<` in an
example, a sidebar, a quote, an open block, an admonition or a list item makes
the layout engine answer "pagebreaks are not allowed inside of containers", and
no PDF is written. Asciidoctor PDF renders every one of them.

## What Changes

- A page break inside a block ends the page there. What follows it continues
  on the next page, inside the same block, with the block's rule or background
  drawn on both pages.
- A break that opens a block is made twice, as in Asciidoctor PDF: the block
  begins on a new page, and goes on on the one after that. A block holding a
  break and nothing else therefore has a page to itself, with its title and its
  empty box on it. One that closes a block moves what follows the block.
- A divided block is drawn down to the foot of every page it goes on from.
- The table of contents of a book, placed by a macro inside a block, gets pages
  of its own there as it does anywhere else.
- No page break can fail a render.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `block-constructs`: "Breaks are honoured" covers a page break inside another
  block.

## Non-goals

- **Breaking a page by itself** differently from now: how the engine divides a
  long block is unchanged.
- **The space above and below the text** inside a piece of a block, which is
  the engine's.

## Impact

- `adocpdf-domain`: the planner treats a written page break as it treats the
  break before a chapter, as something owed to what follows, moves one that
  closes a group out of it, and makes one that opens a group before it too.
- `adocpdf-typst`: a break inside a group is emitted in the form the engine
  accepts there.
- `adocpdf-cli`: layout tests. No other crate changes, and no dependency is
  added.
- `docs/asciidoc-support.md`: the page break row gains a sentence.
