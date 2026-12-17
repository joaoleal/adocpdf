## 1. Page breaks inside containers

- [ ] 1.1 Plan a written page break as one owed to what follows, hand one on
      the edge of a group to whatever holds the group, and keep a block's title
      with its block (design D1, D2, D4). Verified by planner tests: a break
      in the middle, at the start and at the end of a group; nested groups; a
      titled block; first, middle and last list items; the contents of a book
      inside a group.
- [ ] 1.2 Emit a break inside a group in the form the engine accepts (design
      D3). Verified by layout tests, failing first with the engine's error, of
      a break in every kind of block and list, nested, at either edge, and of
      the page each paragraph is on.
- [ ] 1.3 Say in `docs/asciidoc-support.md` what a page break inside a block
      does. Verified by green `support_inventory.rs`.

## 2. Integration

- [ ] 2.1 Compare a document with a break in each kind of block with
      Asciidoctor PDF, page by page.
- [ ] 2.2 Run `scripts/ci/gate.sh`.
