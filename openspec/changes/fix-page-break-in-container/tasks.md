## 1. Page breaks inside containers

- [x] 1.1 Plan a written page break as one owed to what follows, hand one on
      the edge of a group to whatever holds the group, and keep a block's title
      with its block (design D1, D2, D4). Verified by planner tests: a break
      in the middle, at the start and at the end of a group; nested groups; a
      titled block; first, middle and last list items; the contents of a book
      inside a group.
      **Done:** two tests that pinned the old suppression of page breaks in a
      group now pin the new behaviour.
- [x] 1.2 Emit a break inside a group in the form the engine accepts (design
      D3). Verified by layout tests, failing first with the engine's error, of
      a break in every kind of block and list, nested, at either edge, and of
      the page each paragraph is on.
      **Done:** `crates/adocpdf-cli/tests/page_breaks.rs`, ten tests that all
      failed before.
- [x] 1.3 Say in `docs/asciidoc-support.md` what a page break inside a block
      does. Verified by green `support_inventory.rs`.
      **Done.**

## 2. Integration

- [x] 2.1 Compare a document with a break in each kind of block with
      Asciidoctor PDF, page by page.
      **Done:** every paragraph is on the same page, but for an admonition
      whose first line is the break: Asciidoctor PDF leaves its label alone on
      a page, and here the label goes with the text.
- [x] 2.2 Run `scripts/ci/gate.sh`.
      **Done:** green, together with the rest of the branch.
