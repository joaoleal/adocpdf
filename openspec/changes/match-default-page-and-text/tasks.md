## 1. Ways to compare

- [ ] 1.1 Give the stored expected files one shared preamble file (design D7).
      Verified by the bodies being unchanged and the test failing when either
      part is edited.
- [ ] 1.2 Add the reference corpus, its script and the comparing test, with the
      documents of design.md (design D6), marked with what is known to differ
      until its task is done. Verified by running the script twice with the same
      result, and by the test failing when a stored number is moved by a point.

## 2. Text

- [ ] 2.1 Add `TextStyle` and its emission, and the base, page and paragraph
      keys, with the line height of D3. Verified by the comparison for a page of
      paragraphs, by the pitch with and without inline code, and by the
      inventory of keys.
- [ ] 2.2 Style headings, inline code, marks and roles, with letter case and
      decoration (design D4), removing the matching constants. Verified by the
      comparison for six heading levels and by a test for each scenario of roles.
- [ ] 2.3 Honour `heading_min_height_after` (design D5). Verified by a document
      whose heading falls on either side of the limit, compared with the page
      the reference puts it on.
- [ ] 2.4 Style captions, the lead paragraph and the abstract with its first
      line. Verified by the comparison, and by tests for an abstract of one
      word, one line, one unbreakable word wider than the page, and formatting
      across the first line's end.

## 3. Pages

- [ ] 3.1 Style the title page. Verified by the comparison for a book with every
      part and for one with a title alone.
- [ ] 3.2 Style the contents. Verified by the comparison for three levels, and by
      a test for an entry longer than a line.
- [ ] 3.3 Draw the footer from the theme. Verified by the comparison for an odd
      and an even page.
- [ ] 3.4 Honour the four page attributes (design D8). Verified by tests for a
      name, two lengths, a layout, one to four margins, each invalid form, and a
      section with a theme of its own.

## 4. The default

- [ ] 4.1 Make the reference's default theme ours: remove the old values, and
      every DejaVu face but Sans Regular, which becomes the last resort. Verified
      by `★ שלום 😀` printing and no other character using that face, by the comparison
      with no known difference left for what this change covers, and by the
      size of the program before and after in the pull request.

## 5. Records

- [ ] 5.1 Update `docs/theming.md`, `docs/asciidoc-support.md`, `LICENSING.md`,
      README and its pictures, and the sentence in AGENTS.md and the diagrams on
      embedded fonts, following "Rules for the diagrams" in
      `docs/architecture/README.md`. Verified by the inventory tests and by
      looking at every view in light and in dark.
- [ ] 5.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and add the characters
      Noto Serif lacks. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
- [ ] 5.3 Attach pictures of the corpus from both programs, side by side, to the
      pull request and ask the user about any difference left. Verified by the
      user's answer to each.
- [ ] 5.4 Run `scripts/ci/gate.sh`. Verified by it passing.
