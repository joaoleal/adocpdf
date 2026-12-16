## 1. Report what is not honoured

Comes first so the inventory is true before anything new is honoured, and so
later groups start from a skipped report that already names what they fix.

- [ ] 1.1 Report an explicit ID (`attrlist().id()` or `anchor()`, never
      `IsBlock::id()`), every role other than the honoured paragraph roles, and
      every option on any block or section, in `adocpdf-asciidoc`'s mapper
      (design D9). Verified by mapper tests that an explicit section ID, a role
      on an example block and an option on a paragraph are each reported with
      their location and leave the rendered content unchanged, and that a
      document with only generated section IDs reports nothing about IDs. Any
      option exempted as already applied by the parser is exempted only with a
      test proving the parser applied it.
- [ ] 1.2 Report an inline span's `Styled::id` through `Frame::Unsupported`
      instead of dropping it, keeping its text. Verified by an `inline.rs` test
      that `[#x]#text#` renders `text` and reports `id "x"`, by the `properties`
      module still passing, and by
      `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`.
- [ ] 1.3 Move the "Roles, IDs, options" and "Auto and custom IDs" rows in
      `docs/asciidoc-support.md` to tier 3, and record in its prose that IDs,
      unhonoured roles and options are reported, and the embedded-anchor gap
      (design D9). Accept any changed characterisation expected files by hand,
      in the same commit, saying why. Verified by green
      `crates/adocpdf-cli/tests/support_inventory.rs` and
      `characterisation.rs`.

## 2. The document header

- [ ] 2.1 Add `Author`, `Revision` and the subtitle to `adocpdf-core`'s
      `Document` (design D6). Verified by unit tests that a document carries
      them and that a document without them is unchanged, including
      `is_empty`.
- [ ] 2.2 Map authors and the revision line with `map_plain_text`. Verified by
      mapper tests over two authors with emails, a revision with number, date
      and remark, a revision with a number only, and an author name containing
      `&` (settles the escaping question in D6).
- [ ] 2.3 Split the subtitle from the title's inline tree, falling back to the
      parser's strings when the two disagree (design D6). Verified by mapper
      tests: a plain subtitle; a bold word in the main title stays bold; a
      separator only inside bold falls back; a document-set `title-separator`
      is honoured; a title without a separator has no subtitle.
- [ ] 2.4 Plan and emit the header for an article: subtitle set apart from the
      title, then authors and revision, every field through
      `markup::string_literal`. Verified by a planner test, an emitter test, a
      render-level test that every field reaches the page text and the
      separator does not, and new header cases in
      `crates/adocpdf-typst/tests/injection.rs`.
- [ ] 2.5 Mark "Subtitle" and "Author and revision lines" `honoured` with
      samples in `docs/asciidoc-support.md`, and update `README.md`'s "What
      works today". Verified by green `support_inventory.rs`.

## 3. Numbering, appendices and special sections

- [ ] 3.1 Add `SectionNumber` (non-empty positive components, optional
      appendix label, validated on construction) and an optional appendix
      caption to `Section` in `adocpdf-core` (design D2, D3). Verified by unit
      tests that an empty or zero-component number cannot be constructed.
- [ ] 3.2 Map `section_number()`, `appendix_letter()` and the appendix
      `caption()` in the mapper. Verified by mapper tests: `:sectnums:` with
      nesting; `:sectnumlevels: 1`; `:sectnums!:` part-way; a discrete heading
      between numbered sections; two appendices; an appendix subsection under
      `:sectnums:`; `:appendix-caption: Annex`.
- [ ] 3.3 Plan and emit numbered and captioned headings, the number formatted
      with a trailing period and passed through `markup::string_literal`.
      Verified by an emitter test, a render-level test that the heading text and
      the PDF outline entry both begin with the number or caption, and an
      injection case with a hostile `appendix-caption`.
- [ ] 3.4 Honour `[glossary]` as a description-list style; stop reporting the
      preface, abstract, glossary, colophon, dedication and acknowledgments
      section styles; report `[index]` and `[bibliography]` sections by name
      while keeping their written content. Verified by mapper tests per style
      and an updated `list_presentation.rs` case.
- [ ] 3.5 Mark "Section numbering" `honoured` and "Special sections"
      `partial (tier 5)` with samples, naming bibliography (tier 3) and index
      (tier 5) in the prose. Verified by green `support_inventory.rs`.

## 4. Doctype, parts and chapters

- [ ] 4.1 Add `Doctype::{Article, Book}` to `Document` and `Block::Part` to
      `adocpdf-core` (design D4, D8). Verified by unit tests, and by the
      workspace compiling with every `Block` match exhaustive.
- [ ] 4.2 Read the doctype in the mapper; under `book` map a level-0 section to
      a `Part` holding its chapters; report any doctype other than article and
      book. Verified by mapper tests: a part with two chapters; a level-0
      heading in an article still clamped to level 1; `:doctype: manpage`
      reported and planned as an article.
- [ ] 4.3 Plan the book layout in `adocpdf-domain`: header as a title page,
      a page break before every part and chapter, merged with a geometry theme
      break at the same point, and an outline depth on every heading item
      offset by one when parts exist (design D4, D5). Verified by planner unit
      tests, including `forced_page_breaks()` for a chapter that also changes
      geometry, and that an article plans no extra breaks.
- [ ] 4.4 Emit the title page, part headings and the depth-offset headings.
      Verified by render-level tests in `adocpdf-cli/tests` reading the laid-out
      pages: the title page holds only the header, each chapter starts a page,
      a geometry-changing chapter adds no blank page, and the PDF outline nests
      chapters under parts.
- [ ] 4.5 Mark "Parts and chapters" `honoured` and "Doctype"
      `partial (tier 5)` with samples, and say in the prose what `manpage` and
      `inline` do; update `README.md`. Verified by green
      `support_inventory.rs`.

## 5. Table of contents

- [ ] 5.1 Add `Block::Contents` with a title and a validated depth to
      `adocpdf-core` (design D7). Verified by unit tests that a depth outside
      the range `toclevels` allows cannot be constructed.
- [ ] 5.2 Place it in the mapper per `toc_mode()`, and keep reporting a
      `toc::[]` outside macro placement. Verified by mapper tests for `auto`,
      `left`, `preamble` (with and without a preamble), `macro`, a stray macro
      and `:toc!:`.
- [ ] 5.3 Plan and emit it with the engine's `outline`, its title through
      `markup::string_literal`, its depth offset when parts exist, on its own
      page under `book`. Verified by render-level tests: entries in order with
      page numbers, `:toclevels: 1` respected, `:toc-title: Contents` used, a
      discrete heading absent; by a byte-identical repeated render of a
      document with a table of contents; and by an injection case with a
      hostile `toc-title`.
- [ ] 5.4 Mark "Table of contents" `honoured` with a sample and update
      `README.md`. Verified by green `support_inventory.rs`.

## 6. Integration

- [ ] 6.1 Render one document using every construct this change honours —
      a book with parts, numbered chapters, an appendix, a glossary, a header
      with subtitle, authors and revision, and a table of contents — and read
      the pages rather than trusting the suite. Verified by the title page,
      contents page numbers, part and chapter breaks, and the appendix caption
      appearing as the specs describe, with nothing in the skipped report but
      what is deliberately unhonoured.
- [ ] 6.2 Run `scripts/ci/gate.sh`, holding the 90% coverage floor without
      lowering it. Verified by a green gate across all eighteen jobs.

## Workflow follow-up

- Answer design.md's open questions before 3.2 (numbering of special
  sections), 1.1 (reporting explicit IDs) and 4.5 (the Doctype row's status);
  the tasks follow each question's stated default otherwise.
- Archive the change once implemented and reviewed.
