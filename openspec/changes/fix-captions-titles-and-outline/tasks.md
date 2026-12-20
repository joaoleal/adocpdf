## 1. Captions

- [ ] 1.1 Carry the parser's caption to the page (design D1). Verified by an
      end-to-end test of the first seven rows of design.md's table, a caption
      holding the engine's syntax, and replaced expected files that change only
      by their captions.

## 2. Titles

- [ ] 2.1 Make the preface's title and the contents' title inline content
      (design D3), and find out why a reference defined later in the header
      resolves in Asciidoctor PDF and not here. Verified by tests for bold,
      italic, a replacement, an attribute defined before and one defined after,
      hostile text, and the plain text in the outline.
- [ ] 2.2 Set the first paragraph of a preamble as a lead paragraph (design D2).
      Verified by tests for a role, a title on the paragraph, a list first, no
      sections, and a book with a preface title; each was rendered in the
      reference first.

## 3. The outline

- [ ] 3.1 Decide entries by depth in the planner, with `outline`,
      `outlinelevels` on the document and on a section, and the fallback to
      `toclevels` (design D4, D6). Take both attributes off the list of
      unhonoured ones. Verified by tests that read the outline of the finished
      PDF for each scenario.
- [ ] 3.2 Put the document's title, or `outline-title`, first. Verified by tests
      for an article, a book, formatting in the title, `notitle`, and a page
      count and layout unchanged by the hidden heading.
- [ ] 3.3 Add `pdf_view` (design D5), with the theme's values and
      `pdf-page-mode`. Verified by tests that parse the finished file, find the
      page mode, the action and each entry's state, and compare the extracted
      text and page count with the file before the step; by a test that a file
      of another form is refused; and by rendering twice.

## 4. Records

- [ ] 4.1 Update `docs/asciidoc-support.md` and README. Verified by
      `support_inventory.rs`.
- [ ] 4.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and add what only adds a
      report. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
- [ ] 4.3 Update `docs/architecture/` (the `typst` view gains `pdf_view`, the
      `render` sequence its step), following "Rules for the diagrams" there.
      Verified by `architecture-validate`, and by looking at every view in light
      and in dark.
- [ ] 4.4 Open the PDF and the reference's in two viewers and attach pictures of
      both to the pull request. Verified by the same panel, entries and fit.
- [ ] 4.5 Run `scripts/ci/gate.sh`. Verified by it passing.
