## 1. Boxes

- [ ] 1.1 Add these blocks to the reference corpus, over a page's end too, and
      write down how the reference draws a divided box. Verified by the script
      giving the same files twice.
- [ ] 1.2 Add `BoxStyle`, its keys and the function that draws it, for examples
      and sidebars (design D1). Verified by the comparison, by tests of each
      border style, each side and a divided box, and by the inventory of keys.

## 2. Blocks

- [ ] 2.1 Arrange admonitions (design D2). Settle first whether the grid and its
      rule divide at a page's end and hold a page break; if not, stop and
      revise the design. Verified by the comparison, a titled one, one with a
      list and an example in it, one over two pages, and the existing tests of
      page breaks in blocks unchanged.
- [ ] 2.2 Style quotations and verses with their attributions. Verified by the
      comparison, and by tests with no attribution and with only a work.
- [ ] 2.3 Give code and literal blocks their box and lines (design
      D3). Verified by the comparison, and by a line without a space staying
      inside the box, with a callout at its end.
- [ ] 2.4 Honour `%autofit` and `autofit-option` (design D4). Verified by the
      three scenarios, the comparison of the size chosen, and the benchmark.

## 3. Lists

- [ ] 3.1 Set terms above descriptions, with the horizontal and question forms
      (design D5). Verified by the comparison, several terms for one
      description, an attached block, a term without a description, nesting, and
      a term at the foot of a page.
- [ ] 3.2 Style lists, callout lists and thematic breaks. Verified by the
      comparison for nested lists of mixed kinds, `item_spacing` with simple and
      with compound items, and a callout list after code and after a paragraph.

## 4. Records

- [ ] 4.1 Update `docs/theming.md`, `docs/asciidoc-support.md` and README's
      pictures. Verified by the inventory tests.
- [ ] 4.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
- [ ] 4.3 Attach pictures of the corpus from both programs, side by side, to the
      pull request and ask the user about any difference left. Verified by the
      user's answer to each.
- [ ] 4.4 Run `scripts/ci/gate.sh`. Verified by it passing.
