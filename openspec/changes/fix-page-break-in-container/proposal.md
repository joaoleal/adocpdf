## Why

A page break inside a delimited block stops the whole render. `<<<` in an
example, a sidebar, a quote, an open block, an admonition or a list item makes
the layout engine answer "pagebreaks are not allowed inside of containers", and
no PDF is written. Asciidoctor PDF renders every one of them.

## What Changes

- A page break inside a block ends the page there. What follows it continues
  on the next page, inside the same block, with the block's rule or background
  drawn on both pages.
- A break that opens a block moves the whole block, its title included, to the
  next page, and one that closes a block moves what follows the block. Neither
  leaves an empty piece of the block behind.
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
- **Matching the space Asciidoctor PDF leaves** around the two pieces.

## Impact

- `adocpdf-domain`: the planner treats a written page break as it treats the
  break before a chapter, as something owed to what follows, and moves one that
  opens or closes a group out of it.
- `adocpdf-typst`: a break inside a group is emitted in the form the engine
  accepts there.
- `adocpdf-cli`: layout tests. No other crate changes, and no dependency is
  added.
- `docs/asciidoc-support.md`: the page break row gains a sentence.
