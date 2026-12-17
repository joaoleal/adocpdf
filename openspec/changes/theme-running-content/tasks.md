## 1. The reference

- [ ] 1.1 Add to the corpus: both headers and footers, a book with parts whose
      sections share pages, contents with a header, columns, side margins, an
      indent, and correct design.md where a render says otherwise. Verified by
      the script giving the same files twice.

## 2. Header and footer

- [ ] 2.1 Parse running text through the parser port and print it with page
      numbers and counts, document titles and attributes (design D1). Verified
      by domain tests with a fake, end-to-end tests for each scenario, the report
      of an attribute that is not set over fifty pages included, hostile
      text, and `include::` in a footer reading nothing.
- [ ] 2.2 Add the titles of parts, chapters and sections, `sectlevels` and
      `title_style` (design D2). Verified by the comparison, by the preamble and
      the contents, and by a test that no layout warning comes with contents
      present.
- [ ] 2.3 Arrange them: columns, rules, heights, margins, background, and
      `noheader` and `pdf-folio-placement` (design D3). Verified by the
      comparison and by the four placements on a book with two pages before its
      body.

## 3. Pages

- [ ] 3.1 Set the body in columns and with side margins (design D4). Settle first
      whether a title spans the columns; if not, stop and revise the design.
      Verified by the comparison and by a section with another number of
      columns.
- [ ] 3.2 Let the theme decide breaks and section indent (design D5). Verified by
      tests for each value, a part followed by text, and existing tests of books
      unchanged.

## 4. Records

- [ ] 4.1 Bring `docs/theming.md` to a state where each key is honoured or names
      the construct it waits for, and update `docs/asciidoc-support.md` and
      README. Verified by the inventory tests.
- [ ] 4.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and add what only adds a
      report and what waits for images and links. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
- [ ] 4.3 Update the port in `docs/architecture/` and the steps of `render`,
      following "Rules for the diagrams" there. Verified by
      `architecture-validate` and by looking at every view in light and in dark.
- [ ] 4.4 Attach pictures of the corpus from both programs, side by side, and ask
      the user about any difference left. Verified by the user's answer to each.
- [ ] 4.5 Run `scripts/ci/gate.sh`. Verified by it passing.
