This is built before `fix-callouts-and-list-markers` and
`fix-captions-titles-and-outline`, so what needs them waits for them: callouts
and their lists, breaking a run of code wider than its box, numeral styles,
nested bullets, marker glyphs as keys, lists without markers, the bullet of an
unboxed item in a checklist, and numbered captions. The inventory of keys is
`docs/theming.md`, which comes with the rest of `load-theme-files`.

## 1. Boxes

- [x] 1.1 Add these blocks to the reference corpus, over a page's end too, and
      write down how the reference draws a divided box. Verified by the script
      giving the same files twice.
      A divided box: each edge at the division has dashes over it, four times as
      long as they are thick, in the colour behind the box or of its background.
      `tight-lines.adoc` holds a line in each block whose words fit only with
      narrower spaces. The reference never narrows a space, and the engine
      did by up to a third, so a word that goes to the next line there stayed
      on ours. Spaces are now only stretched. Every text the corpus had before
      fitted its lines with room to spare, so nothing showed it.
- [x] 1.2 Add `BoxStyle`, its keys and the function that draws it, for examples
      and sidebars (design D1). Verified by the comparison, by tests of each
      border style, each side and a divided box, and by the inventory of keys.
      Without the inventory of keys.

## 2. Blocks

- [x] 2.1 Arrange admonitions (design D2). Settle first whether the grid and its
      rule divide at a page's end and hold a page break; if not, stop and
      revise the design. Verified by the comparison, a titled one, one with a
      list and an example in it, one over two pages, and the existing tests of
      page breaks in blocks unchanged.
      The grid divides and holds a page break. Its own rule does not end with the
      block, so the rule is the left border of the box the text is in.
      The tests of page breaks in blocks are as they were but for one: a
      quotation that holds only a break now has its rule on the empty page, as
      in the reference, where the old look drew nothing. The plan now says where
      a break closes a block, so that its box reaches the foot of the page.
- [x] 2.2 Style quotations and verses with their attributions. Verified by the
      comparison, and by tests with no attribution and with only a work.
      A work alone is not named, as in the reference: the user decided so on
      2026-12-17. The reference corpus has the case. A double rule beside a
      quotation is one line, and a double rule in an admonition two lines as
      thick as it, both as the reference draws them, measured and decided the
      same day.
- [ ] 2.3 Give code and literal blocks their box and lines (design
      D3). Verified by the comparison, and by a line without a space staying
      inside the box, with a callout at its end.
      Done: the box and the lines. Open: a line without a space, and callouts.
- [x] 2.4 Honour `%autofit` and `autofit-option` (design D4). Verified by the
      three scenarios, the comparison of the size chosen, and the benchmark.
      A listing of 5,000 lines: 3.7 s and 184 MB without the option, 6.5 s and
      254 MB with it, in a release build.

## 3. Lists

- [x] 3.1 Set terms above descriptions, with the horizontal and question forms
      (design D5). Verified by the comparison, several terms for one
      description, an attached block, a term without a description, nesting, and
      a term at the foot of a page.
- [ ] 3.2 Style lists, callout lists and thematic breaks. Verified by the
      comparison for nested lists of mixed kinds, `item_spacing` with simple and
      with compound items, and a callout list after code and after a paragraph.
      Done: lists and thematic breaks. Open: callout lists.

## 4. Records

- [x] 4.1 Update `docs/theming.md`, `docs/asciidoc-support.md` and README's
      pictures. Verified by the inventory tests.
      Done: `docs/asciidoc-support.md`. README has no pictures to update.
      Done, checked on main at e4d4a0e: `docs/theming.md` lists the block
      keys, and `theme_keys.rs` and `support_inventory.rs` pass.
- [x] 4.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and put the approved difference under
      "Kept on purpose". Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
      Done: the approved difference. Open: what it fixes.
      Done with `load-theme-files`: the change's row is gone from "The look
      of the page"; "A box in a box, divided by a page" was already there.
- [x] 4.3 Attach pictures of the corpus from both programs, side by side, to the
      pull request and ask the user about any difference left. Verified by the
      user's answer to each.
      Done: the user decided on 2026-12-20 that the differences recorded
      one by one in `docs/asciidoctor-pdf-differences.md` are enough, with
      no side-by-side corpus page.
- [x] 4.4 Run `scripts/ci/gate.sh`. Verified by it passing.
      Done: all eighteen jobs passed on 2026-12-20 on the last code commit
      of PR #58, at 98.03% line coverage.
