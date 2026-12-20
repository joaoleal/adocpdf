The default theme and its fonts come first, from `load-theme-files`, because
everything here reads them. Lists, boxes, quotes and code keep their old shapes
until `match-default-blocks`.

## 1. Ways to compare

- [x] 1.1 Give the stored expected files one shared preamble file (design D7).
      Verified by the bodies being unchanged and the test failing when either
      part is edited.
      The recorded layouts all changed with the look, so it was checked that each
      still has the same texts in the same order and the same report.
- [x] 1.2 Add the reference corpus, its script and the comparing test, with the
      documents of design.md (design D6), marked with what is known to differ
      until its task is done. Verified by running the script twice with the same
      result, and by the test failing when a stored number is moved by a point.

## 2. Text

- [x] 2.1 Add `TextStyle` and its emission, and the base, page and paragraph
      keys, with the line height of D3. Verified by the comparison for a page of
      paragraphs, by the pitch with and without inline code, and by the
      inventory of keys.
      Open: the inventory of keys, which is `docs/theming.md`.
      Done, checked on main at e4d4a0e: `docs/theming.md` lists every key
      under "Every key", and `theme_keys.rs`
      (`every_key_called_honoured_changes_what_is_set`) keeps it true. The
      keys it marks "not yet", such as `base_line_height_length`, are
      reported to the author.
- [ ] 2.2 Style headings, inline code, marks and roles, with letter case and
      decoration (design D4), removing the matching constants. Verified by the
      comparison for six heading levels and by a test for each scenario of roles.
      Open: a role that only a theme styles is set as it asks, and is still
      reported, because the parser reports it before any theme is read.
- [x] 2.3 Honour `heading_min_height_after` (design D5). Verified by a document
      whose heading falls on either side of the limit, compared with the page
      the reference puts it on.
- [x] 2.4 Style captions, the lead paragraph and the abstract with its first
      line. Verified by the comparison, and by tests for an abstract of one
      word, one line, one unbreakable word wider than the page, and formatting
      across the first line's end.
      The first paragraph of a preamble is a lead paragraph without saying so
      only with `fix-captions-titles-and-outline`.
      `[abstract]` on one paragraph is an abstract too, as in the reference,
      and neither it nor the open block is reported any more: checked against
      the reference after tier 2 was merged.

## 3. Pages

- [x] 3.1 Style the title page. Verified by the comparison for a book with every
      part and for one with a title alone.
- [x] 3.2 Style the contents. Verified by the comparison for three levels, and by
      a test for an entry longer than a line.
- [x] 3.3 Draw the footer from the theme. Verified by the comparison for an odd
      and an even page.
- [x] 3.4 Honour the four page attributes (design D8). Verified by tests for a
      name, two lengths, a layout, one to four margins, each invalid form, and a
      section with a theme of its own.

## 4. The default

- [x] 4.1 Make the reference's default theme ours: remove the old values, and
      every DejaVu face but Sans Regular, which becomes the last resort. Verified
      by `★ שלום 😀` printing and no other character using that face, by the comparison
      with no known difference left for what this change covers, and by the
      size of the program before and after in the pull request.
      Open: the size of the program, and what waits for the two changes above.
      Done, checked on main at e4d4a0e: DejaVuSans.ttf is the only DejaVu
      face left; `characters_the_theme_s_typeface_lacks_come_from_the_last_resort`
      prints `★ שלום 😀`; `reference.rs` compares the corpus with no list of
      known differences; PR #58 gives the binary's growth, about 2.9 MB.

## 5. Records

- [ ] 5.1 Update `docs/theming.md`, `docs/asciidoc-support.md`, `LICENSING.md`,
      README and its pictures, and the sentence in AGENTS.md and the diagrams on
      embedded fonts, following "Rules for the diagrams" in
      `docs/architecture/README.md`. Verified by the inventory tests and by
      looking at every view in light and in dark.
      Done, checked on main at e4d4a0e: `docs/theming.md`,
      `docs/asciidoc-support.md`, `LICENSING.md`, README and AGENTS.md.
      Open: the diagrams. `docs/architecture/model.c4` still says the
      built-in themes sit behind the engine wall to check font families,
      and the user has put the diagrams on hold until the theme crate is
      split.
- [x] 5.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and add the characters
      Noto Serif lacks. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
      After the rebase onto the branch that has that file: put there, under "Kept
      on purpose", the four differences the user approved on 2026-12-17.
      Done: the four approved differences, three of them with a test that pins
      them. Open: the rest of the list.
      Done with `load-theme-files`: the change's row is gone from "The look
      of the page", and "Characters a typeface lacks are printed" has Noto
      Serif's case, rendered in both programs: the reference prints a box
      for `★`. The four approved differences were already there.
- [x] 5.3 Attach pictures of the corpus from both programs, side by side, to the
      pull request and ask the user about any difference left. Verified by the
      user's answer to each.
      Done: the user decided on 2026-12-20 that the differences recorded
      one by one in `docs/asciidoctor-pdf-differences.md` are enough, with
      no side-by-side corpus page.
- [x] 5.4 Run `scripts/ci/gate.sh`. Verified by it passing.
      Done: all eighteen jobs passed on 2026-12-20 on the last code commit
      of PR #58, at 98.03% line coverage.
