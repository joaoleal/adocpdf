## 1. Report what is not honoured

Comes first so the inventory is true before anything new is honoured, and so
later groups start from a skipped report that already names what they fix.

- [x] 1.1 Report an explicit ID (`attrlist().id()` or `anchor()`, never
      `IsBlock::id()`), every role other than the honoured paragraph roles, and
      every option on any block or section, in `adocpdf-asciidoc`'s mapper
      (design D9). Verified by mapper tests that an explicit section ID, a role
      on an example block and an option on a paragraph are each reported with
      their location and leave the rendered content unchanged, that two
      explicit IDs produce two entries, and that a document with only
      generated section IDs reports nothing about IDs. Any
      option exempted as already applied by the parser is exempted only with a
      test proving the parser applied it.
      **Done:** `tests/unhonoured_attributes.rs`. `%hardbreaks` is the one
      exempt option, on single-paragraph blocks only; a list, a container and
      a `TIP:` paragraph keep their line endings, so it is reported there. The
      document title's own ID and roles are reported too.
- [x] 1.2 Confirm that the separate change `report-span-ids-and-options`,
      which reports an inline span's ID and options, has merged, and rebase
      onto it; do not re-implement it here (design D9). Verified by an
      existing `inline.rs` test showing `[#x]#text#` renders `text` and
      reports `id "x"`. If that change has not merged when this task is
      reached, stop and ask rather than duplicating it.
      **Done:** merged as #46 and in the base; `inline.rs` already tests it.
- [x] 1.3 Move the "Roles, IDs, options" and "Auto and custom IDs" rows in
      `docs/asciidoc-support.md` to tier 3, and record in its prose that IDs,
      unhonoured roles and options are reported, and the embedded-anchor gap
      (design D9). Accept any changed characterisation expected files by hand,
      in the same commit, saying why. Verified by green
      `crates/adocpdf-cli/tests/support_inventory.rs` and
      `characterisation.rs`.
      **Done:** one expected file changed (`xrefs`, a paragraph's `[[target]]`
      is now reported).

## 2. The document header

- [x] 2.1 Add `Author`, `Revision` and the subtitle to `adocpdf-core`'s
      `Document` (design D6). Verified by unit tests that a document carries
      them and that a document without them is unchanged, including
      `is_empty`.
      **Done:** `header.rs` in `adocpdf-core`; `is_empty` now counts any part
      of a header.
- [x] 2.2 Map authors and the revision line with `map_plain_text`. Verified by
      mapper tests over two authors with emails, a revision with number, date
      and remark, a revision with a number only, and an author name containing
      `&` (settles the escaping question in D6).
      **Done:** the parser's strings are already unescaped, because
      `PlainTextRenderer` is installed, so `name()` is used. The revision is
      read from its attributes, so `:revnumber:` works without a line.
- [x] 2.3 Split the subtitle from the title's inline tree, falling back to the
      parser's strings when the two disagree (design D6). Verified by mapper
      tests: a plain subtitle; a bold word in the main title stays bold; a
      separator only inside bold falls back; a document-set `title-separator`
      is honoured; a title without a separator has no subtitle.
      **Done:** the check against the parser's strings became a check that the
      cut is at the last separator (design D6, revised).
- [x] 2.4 Plan and emit the header for an article: subtitle set apart from the
      title, then authors and revision, every field through
      `markup::string_literal`. Verified by a planner test, an emitter test, a
      render-level test that every field reaches the page text and the
      separator does not, and new header cases in
      `crates/adocpdf-typst/tests/injection.rs`.
      **Done:** `document_header.rs` in both `adocpdf-asciidoc` and
      `adocpdf-cli`; one injection case covering all seven fields.
- [x] 2.5 Mark "Subtitle" and "Author and revision lines" `honoured` with
      samples in `docs/asciidoc-support.md`, and update `README.md`'s "What
      works today". Verified by green `support_inventory.rs`.
      **Done.**

## 3. Numbering, appendices and special sections

- [x] 3.1 Add `SectionNumber` (non-empty positive components, optional
      appendix label, validated on construction) and an optional appendix
      caption to `Section` in `adocpdf-core` (design D2, D3). Verified by unit
      tests that an empty or zero-component number cannot be constructed.
      **Done:** `numbering.rs` in `adocpdf-core`. The number prints itself
      (`1.2.`) through `Display`, so the planner can compose headings.
- [x] 3.2 Compute section numbers in `adocpdf-asciidoc` by Asciidoctor PDF's
      rule (design D2): a pure function over the mapped section tree that
      takes the parser's `section_number()` only as the signal that numbering
      is on at that level, leaves special sections and their descendants
      unnumbered unless `sectnums` is `all`, counts only numbered siblings,
      and takes `appendix_letter()` and `caption()` for appendices. Verified
      by unit tests of the function and mapper tests: `:sectnums:` with
      nesting; `:sectnumlevels: 1`; `:sectnums!:` part-way; a discrete heading
      between numbered sections; a `[glossary]` section between two sections
      (`1.`, unnumbered, `2.`); a `[preface]` with a subsection (both
      unnumbered); `:sectnums: all` numbering the glossary; a manpage
      `Synopsis` section unnumbered; `[abstract]` in a book numbered as a
      chapter; two appendices; an appendix subsection under `:sectnums:`
      (`A.1.`); `:appendix-caption: Annex`; `:appendix-caption!:` giving
      `A.`. Each test's expected numbers are the ones Asciidoctor PDF prints.
      **Done:** `numbering.rs` in `adocpdf-asciidoc`, told of each section as
      it is entered and left. Checked against asciidoctor-pdf 2.3.28 on the
      test sources and on 1000 random documents; the differences left are the
      three design D2 names. The manual page's Name section turned out to need
      the same treatment as Synopsis, and `all` is read by position after all.
- [x] 3.3 Plan and emit numbered and captioned headings, the number formatted
      with a trailing period and passed through `markup::string_literal`.
      Verified by an emitter test, a render-level test that the heading text and
      the PDF outline entry both begin with the number or caption, and an
      injection case with a hostile `appendix-caption`.
      **Done.**
- [x] 3.4 Honour `[glossary]` as a description-list style; stop reporting the
      preface, abstract, glossary, colophon, dedication and acknowledgments
      section styles; report `[index]` and `[bibliography]` sections by name
      while keeping their written content. Verified by mapper tests per style
      and an updated `list_presentation.rs` case.
      **Done:** an unrecognised section style is reported as well. The
      glossary-list case is in `section_numbering.rs`.
- [x] 3.5 Mark "Section numbering" `honoured` and "Special sections"
      `partial (tier 5)` with samples, naming bibliography (tier 3) and index
      (tier 5) in the prose. State that numbering follows Asciidoctor PDF
      rather than the parser, and the one known divergence: `sectnums`
      switched between `all` and a plain value part-way is read from its
      final value (design D2). Verified by green `support_inventory.rs`.
      **Done:** the known divergence the task names no longer exists.
- [x] 3.6 Draft an upstream issue for `asciidoc-parser` describing the
      numbering divergence: with plain `sectnums`, special sections are
      numbered and the sections after them count on from them, where
      Asciidoctor (`parser.rb`, `initialize_section`; `abstract_block.rb`,
      `assign_numeral`) leaves them unnumbered and consuming nothing. Include
      a minimal document, the parser's numbers, Asciidoctor's, and the source
      lines. Hand the draft to the user for review; **never post it**.
      Verified by the user having the draft.
      **Done:** `~/.cache/adocpdf-tier2-sample/upstream-issue.md`, not
      posted. The language documentation states the same rule, so the draft
      cites it first.

## 4. Doctype, parts and chapters

- [x] 4.1 Add `Doctype::{Article, Book}` to `Document`, `Block::Part` with an
      optional validated part number and an optional signifier, and an
      optional signifier on `Section`, to `adocpdf-core` (design D4, D8, D10).
      Verified by unit tests, including that a zero part number cannot be
      constructed, and by the workspace compiling with every `Block` match
      exhaustive.
      **Done:** zero is refused by `PartNumber::new`; a signifier is returned
      only beside a number, so an unnumbered heading cannot show one.
- [x] 4.2 Read the doctype in the mapper; under `book` map a level-0 section to
      a `Part` holding its chapters, numbering parts when `partnums` is set;
      give each numbered chapter and numbered part its signifier — the
      attribute's value, `Chapter`/`Part` when unspecified, none when unset
      (design D10); report any doctype other than article and book, and under
      `manpage` each of `manname`, `manpurpose` and `manvolnum` that is set
      (design D8). Verified by mapper tests: a part with two chapters; two
      parts with `:partnums:` and without `:sectnums:` numbered I and II; a
      part without `:partnums:` unnumbered; chapters numbered across parts;
      the default, overridden (`:chapter-signifier: Kapitel`) and unset
      (`:chapter-signifier!:`) chapter signifier, which also pins the
      `has_attribute` reading of an unset attribute; no signifier on an
      appendix, an unnumbered chapter or in an article; a level-0 heading in
      an article still clamped to level 1; `:doctype: manpage` with
      `manname` and `manpurpose` reporting all three and planned as an
      article; `:doctype: inline` reported and planned as an article.
      **Done:** `crates/adocpdf-asciidoc/tests/doctype.rs`. Compared with
      asciidoctor-pdf 2.3.28 on 600 random books: the differences left are
      those recorded in the inventory.
- [x] 4.3 Plan the book layout in `adocpdf-domain`: header as a title page,
      a page break before every part and chapter, merged with a geometry theme
      break at the same point, an outline depth on every heading item offset
      by one when parts exist, and on every heading item both its formal text
      (signifier, number, title) and its table-of-contents form (number,
      title) (design D4, D5, D10). Verified by planner unit tests, including
      `forced_page_breaks()` for a chapter that also changes geometry, the two
      forms of a signified chapter, and that an article plans no extra
      breaks.
      **Done:** the outline depth is offset inside a part only, not in every
      document with parts (design D4, corrected).
- [x] 4.4 Emit the title page, part headings, the depth-offset headings and
      the signifiers, every signifier and part number through
      `markup::string_literal`. Verified by render-level tests in
      `adocpdf-cli/tests` reading the laid-out pages: the title page holds only
      the header, each chapter starts a page, a geometry-changing chapter adds
      no blank page, the PDF outline nests chapters under parts, a chapter
      heading and its outline entry read `Chapter 1. Title`, a numbered part
      reads `Part I: Title`; and by an injection case with a hostile
      `chapter-signifier`.
      **Done:** `crates/adocpdf-cli/tests/document_structure.rs`, the PDF
      outline read back from the file, and the hostile signifiers in
      `injection.rs`.
- [x] 4.5 Mark "Parts and chapters" `honoured` and "Doctype"
      `partial (tier 5)` with samples. Say in the prose that `manpage` is laid
      out as an article with its header attributes reported and its generated
      Name section scheduled for tier 5, and that `inline` is laid out as an
      article by design and never gets special handling (design D8); update
      `README.md`. Verified by green `support_inventory.rs`.
      **Done:** `support_inventory.rs` green.

## 5. Table of contents

- [x] 5.1 Add `Block::Contents` with a title and a validated depth to
      `adocpdf-core` (design D7). Verified by unit tests that a depth outside
      the range `toclevels` allows cannot be constructed.
      **Done:** `ContentsDepth`, 0 to 5, zero being a book's parts alone.
- [x] 5.2 Place it in the mapper per `toc_mode()`, and keep reporting a
      `toc::[]` outside macro placement. Verified by mapper tests for `auto`,
      `left`, `preamble` with a preamble, `preamble` without one (no contents,
      and the request reported), `macro`, a stray macro and `:toc!:`.
      **Done:** `crates/adocpdf-asciidoc/tests/table_of_contents.rs`. Also
      reported: a second macro, what a macro says about its own table, and a
      request in a document with no sections.
- [x] 5.3 Plan and emit it with the engine's `outline`, its title through
      `markup::string_literal`, its depth offset when parts exist, on its own
      page under `book`, each entry showing the heading's table-of-contents
      form. Start with a spike settling how an entry is made to read
      differently from its heading (design D7); if the engine cannot, take
      the fallback and record it in `docs/asciidoc-support.md` as a
      divergence. Verified by render-level tests: entries in order with page
      numbers, `:toclevels: 1` respected, `:toc-title: Contents` used, a
      discrete heading absent, a chapter entry reading `1. Title` and a
      numbered part's `I: Title`; by a byte-identical repeated render of a
      document with a table of contents; and by injection cases with a
      hostile `toc-title` and a hostile `chapter-signifier`.
      **Done:** the spike worked, so there is no fallback and no divergence:
      the entry travels as the heading's `supplement` (design D7). It also
      found that a discrete heading moved the sections after it up the PDF
      outline; fixed and tested.
- [x] 5.4 Mark "Table of contents" `honoured` with a sample and update
      `README.md`. Verified by green `support_inventory.rs`.
      **Done:** `support_inventory.rs` green; the legend says tiers 1 and 2
      are done.

## 6. Integration

- [x] 6.1 Render one document using every construct this change honours —
      a book with numbered parts, numbered chapters, an appendix, a glossary,
      a header with subtitle, authors and revision, and a table of contents —
      and read the pages rather than trusting the suite. Where Asciidoctor PDF
      is available, render the same document with it and compare the headings,
      numbers and contents entries. Verified by the title page, contents page
      numbers, part and chapter breaks, `Chapter N.` headings with
      signifier-free contents entries, an unnumbered glossary, and the
      appendix caption appearing as the specs describe, with nothing in the
      skipped report but what is deliberately unhonoured.
      **Done:** a ten-page book rendered here and by asciidoctor-pdf
      2.3.28. Every heading and every contents entry has the same text, and
      the same thing is on each page. What differs is the theme's: emails on
      the title page, page numbers counted from the first page, and how a
      description list is laid out. Nothing was reported as skipped.
- [x] 6.2 Run `scripts/ci/gate.sh`, holding the 90% coverage floor without
      lowering it. Verified by a green gate across all eighteen jobs.
      **Done:** all eighteen jobs green, 97.16% line coverage.

## 7. The header and the page count, from the review

- [x] 7.1 Read what the header fixes from the header's own entries and what a
      heading depends on where it stands, report a body entry that can no
      longer act, and compare names without case (design D13). Verified by
      mapper tests with each attribute set again in the body, `:Toc: macro`,
      `toc-title` set in the body, and `partnums`, a signifier and
      `appendix-caption` changed between two headings.
      **Done:** `attributes.rs` and `tests/attribute_entries.rs`, every case
      rendered with asciidoctor-pdf 2.3.24 as well.
- [x] 7.2 Count appendix letters on from the last one issued (design D14).
      Verified by a book with `appendix-number` and an appendix beside its
      parts, lettered D, E, F.
      **Done:** the parser's letter is used until it misses an appendix.
- [x] 7.3 Take `toclevels` as Asciidoctor PDF does (`abc` is 1), and judge
      whether there is a part to list by the level a section really has.
      Verified by mapper tests.
      **Done:** a value is read by the digits it begins with.
- [x] 7.4 Report the ID, roles and options of a list item, in every kind of
      list, and the anchor at the end of a section's title; correct the
      inventory about the document title (design D9). Verified by mapper tests.
- [x] 7.5 Give a heading the outline depth its nesting says (design D4).
      Verified by the PDF outline of a document opening with a skipped level
      and of an article with a level-0 heading.
      **Done:** the contents nests the same way.
- [x] 7.6 Join long sequences in groups (design D17). Verified by rendering
      20,000 spans and 5,000 authors.
      **Done:** `markup.rs` is untouched, and shorter sequences are written as
      they were.
- [x] 7.7 Cover the raised section's siblings, with and without a theme, and
      tighten the inventory's tier rule.
      **Done:** both in place; the raised section needed no fix.

- [x] 7.8 Put a numbered part's numeral in front of the sections directly
      under it (design D2). Verified by mapper tests, deeper levels and an
      unnumbered part included, and by the heading, contents entry and outline
      on the page.
      **Done.**
- [x] 7.9 Report a section title out of sequence where Asciidoctor warns
      (design D16). Verified by mapper tests whose expected reports are
      Asciidoctor's own output for the same source.
      **Done:** `tests/section_sequence.rs`. The parser's own warning was
      tried and does not match (design D16).

## 8. Settings

- [x] 8.1 Add `DocumentSettings`, `Setting` and their value objects to
      `adocpdf-core`, held by `Theme` with Asciidoctor PDF's defaults and
      overridden by `Document` (design D11). Verified by unit tests of the
      defaults, of each refusal and of a transition between themes that differ
      only here.
      **Done:** nine settings with Asciidoctor PDF's defaults, held by
      `Theme`; a theme that differs only in them causes no transition.
- [x] 8.2 Read the overrides in the mapper, reporting an invalid value, and
      `notitle`. Verified by mapper tests for every attribute in D11's table.
      **Done:** `adocpdf-asciidoc/src/settings.rs` reads the whole of D11's
      table. An entry after the header is reported as too late, like `toc`.
- [x] 8.3 Keep the whole title beside its parts (design D6, D15), and plan the
      header for an article and for a title page from the settings. Verified by
      planner tests and by reading the laid-out pages, with a hostile template
      in `injection.rs`.
      **Done:** an article prints its whole title and nothing else; a title
      page prints the parts, composed in the planner. Two sources of text
      joined the hostile-text tests: templates and delimiters.
- [x] 8.4 Plan where the count and the footer start, emit the footer and the
      contents' page numbers from one function, and label the PDF's pages
      (design D12). Verified by planner tests of every start with and without a
      title page and contents, by layout tests of the footer's side and
      absence, and by the labels read back from the PDF.
      **Done:** labels, footer and contents agree for every start, in a book
      and in an article. Until the first page of the body a book's pages are
      roman, so the recorded page numbers in two older contents tests changed
      on purpose.

## 9. Constructs that were neither honoured nor reported

- [x] 9.1 Set a book's preamble as a preface under `preface-title`, and report
      one that heads nothing. Verified by mapper and layout tests.
      **Done:** an unnumbered chapter, as there. Its title is plain text,
      being an attribute's value. `toc: preamble` then has no preamble to
      follow and is reported.
- [x] 9.2 Divide a section's title where a separator is named (design D15).
      Verified by mapper tests and a layout test of both lines and the outline.
      **Done:** `[separator=…]` wins over `title-separator`, which is read
      where the section stands. A separator named above the document's title,
      and a `title` attribute over the title line, turned out to be read
      wrongly too and are fixed with it.
- [x] 9.3 Report the presentation attributes in this area that nothing acts on.
      Verified by a mapper test of each.
      **Done:** twelve names and seven families of them, wherever the entry
      stands. `media: screen` asks for nothing and is not reported.

## 10. Integration of the review

- [x] 10.1 List the attributes and their defaults in
      `docs/asciidoc-support.md`, saying that a theme file will expose the
      theme side once there is one; update `README.md` and the architecture
      model. Verified by green `support_inventory.rs` and
      `make -C docs/architecture architecture-validate`.
      **Done:** a table of every attribute, its theme setting, default and
      values. Four rows joined the inventory, each with a sample that renders
      without a report.
- [x] 10.2 Render the sample book and an article using the new settings here
      and with Asciidoctor PDF, and compare the pages.
      **Done:** the same pages, numbers and sides, with the settings given to
      Asciidoctor PDF through a theme. The differences are its typography, and
      an appendix caption it divides at a `:` separator.
- [x] 10.3 Run `scripts/ci/gate.sh`, and the enforced mutation check if an
      enforced file changed.
      **Done:** all eighteen jobs green on the branch rebased onto `main`; 97%
      of lines covered. No enforced file changed, so no mutation run was due.

## 11. Second review, rendered against Asciidoctor PDF

- [x] 11.1 Start the page count and the footer where Asciidoctor PDF does, for
      contents placed by macro as the first thing in the body, `title` without
      a title page, and a footer from the `cover` (design D7, D12). Verified by
      comparing pages, labels and footers for every pair of the two settings
      in documents with and without a title page and contents.
      **Done:** 360 combinations, all the same. One pinned case,
      `title` without a title page, was wrong and is corrected.
- [x] 11.2 End the preamble at the first section only, give an untitled book
      one, and set a preface before a part beside the parts (design D7).
      Verified by mapper tests.
      **Done.**
- [x] 11.3 Settle signifiers and `sectnumlevels` where the contents is placed,
      and the appendix caption where the appendix ends; keep an article's
      abstract section out of the contents (design D2, D3, D7). Verified by
      mapper tests.
      **Done:** whether a section is numbered no longer comes from the parser,
      which used the depth the document ends with.
- [x] 11.4 Divide a title inside a span, and after its number or caption;
      divide nothing at an empty separator (design D6, D15). Verified by unit
      and mapper tests, with a divided hostile title in `injection.rs`.
      **Done.**
- [x] 11.5 Begin a list where a title or attributes stand after a blank line,
      whatever the item before ends with (design D18). Verified by
      `list_boundaries.rs`.
      **Done.**
- [x] 11.6 Read `nofooter` and `pagenums` where the document ends (design D13).
      Verified by a mapper test of entries in the header and in the body.
      **Done.**
- [x] 11.7 Read an author template with many unclosed braces in linear time.
      Verified by a unit test.
      **Done.**
- [x] 11.8 Draw the new modules in the architecture views by the rules in
      `docs/architecture/README.md`, and run `scripts/ci/gate.sh`. Verified by
      `architecture-validate` and by looking at the views in light and dark.
      **Done:** the saved layout of `asciidoc` is updated; no other view moves.
      No mutation-enforced file changed.

## 12. The user's decisions of 2026-12-17

- [x] 12.1 Set what follows a literal or code paragraph in a list item where
      Asciidoctor does (design D18). Verified by `attached_paragraphs.rs`, and
      by rendering with asciidoctor-pdf: nine attached blocks, seven forms of
      title and attributes, bulleted and numbered lists.
      **Done:** for `[source]` the reference does not nest the items and
      prints `[square]` as code, so this does too. Of 126 combinations 112
      have the same text; the other 14 all hold an admonition and differ in
      where its label is.
- [x] 12.2 Report `[abstract]` on a paragraph or an open block (design D9).
      Verified by a mapper test.
      **Done.** Its styling is a later change.
- [x] 12.3 Record the five approved differences in the inventory and design
      D19, each pinned by a test.
      **Done:** `section_numbering.rs`, `list_boundaries.rs`,
      `document_header.rs` and `page_breaks.rs`.
- [x] 12.4 Run `scripts/ci/gate.sh`.
      **Done:** no mutation-enforced file changed.

## 13. Third review: lists read in one parse

- [x] 13.1 Correct the source before one parse instead of parsing parts of it
      again (design D18). Verified by `item_contents.rs`, with every input of
      the review checked against asciidoctor-pdf 2.3.24.
      **Done:** replaces the reading of 12.1. It settles lost text, comments
      taken for terms, built-in attributes, counters, footnotes, `subs` on
      code, and the limit of 16 readings.
- [x] 13.2 Keep a description list together after an indented paragraph, and
      correct the test and the sentences that said otherwise. Verified by
      `attached_paragraphs.rs`.
      **Done:** after a code paragraph the reference does divide the list.
- [x] 13.3 Match the remaining differences found in lists: verse with lines like
      attributes or items, blank lines in a nested list, a list after an
      attached paragraph, and a `+` with nothing to attach. Verified by
      `item_contents.rs`.
      **Done.**
- [x] 13.4 Test that every word is set once or reported, and that counters and
      footnotes go on. Verified by the properties in `kept_words.rs`.
      **Done:** run with 50,000 cases and more.
- [x] 13.5 Compare with the reference on random documents before and after.
      **Done:** 162,000 documents; 69,582 had the same structure before and
      159,508 have it now, with none that had it losing it.
- [x] 13.6 Make the time grow with the document and no faster, also for a title
      after a page break.
      **Done:** 4000 attributes with 4000 items take 0.33 s, and 16,000 items
      1.4 s.
- [x] 13.7 Report every block style that nothing acts on. Verified by
      `unhonoured_attributes.rs`.
      **Done.**
- [x] 13.8 Keep the title of an article's abstract on one line, and count every
      section before a part (design D2, D15). Verified by `section_titles.rs`
      and `doctype.rs`.
      **Done.**
- [x] 13.9 Draw the new module in the architecture views, and run
      `scripts/ci/gate.sh`.
      **Done:** no mutation-enforced file changed.

## 14. Fourth review: text that could still be lost

- [x] 14.1 Read every document to its end, whatever its lines are: `:::`, `;;;`,
      `a::::: x`. Verified by `block_boundaries.rs` and a property with a time
      limit.
      **Done:** one function says where the terms of a line end, and every loop
      of the reading advances.
- [x] 14.2 Add only fences that the source has no line like. Verified by tests of
      a verse, a code paragraph and a group inside blocks of the same kind.
      **Done.**
- [x] 14.3 End a `[comment]` paragraph at an attribute list and a delimiter, and
      correct D18, which said no text could be lost. Verified by
      `block_boundaries.rs`.
      **Done:** in and outside lists.
- [x] 14.4 Print nothing that was added: no `{plus}`, `{empty}`, backslash or
      `|===`. Verified by tests with `subs` that leave attributes out.
      **Done:** the mark is an attribute that the source does not name.
- [x] 14.5 Read a document that begins with a byte order mark. Verified by a
      mapper test.
      **Done.**
- [x] 14.6 Report each thing once, on the line that asks for it, also after
      conditionals. Verified by `block_boundaries.rs` and
      `unhonoured_attributes.rs`.
      **Done:** one pinned line changed on purpose, a style under a title, which
      was reported on the line of the title.
- [x] 14.7 Settle conditionals as Asciidoctor does around comments, code and
      attribute entries (design D18). Verified by `block_boundaries.rs` and by
      two properties in `kept_words.rs`: what a condition leaves out is never set,
      and changes nothing around it.
      **Done:** the step is repeated until it changes nothing.
- [x] 14.8 Print a comment line where Asciidoctor PDF prints one, and nowhere
      else. Verified by a test of both sides, with 35 forms rendered in both.
      **Done.**
- [x] 14.9 Extend `kept_words.rs` with quotations, `[comment]`, `[pass]`, `subs`,
      runs of `:` and `;`, a byte order mark, conditionals, and blocks left open
      or nested; check the line of every report. Compare with the reference on
      random documents that have the same.
      **Done:** 60,000 cases of each property; 170,000 documents, see D18.
- [x] 14.10 Run the fuzzer on the inputs of the review, and
      `scripts/ci/gate.sh`.
      **Done:** 15 minutes and 512,000 documents without a crash, a timeout or a
      lack of memory. A run before it met the known panic of
      `fuzz/known-crashes.toml`. No mutation-enforced file changed.
- [x] 14.11 Keep every difference from Asciidoctor PDF in
      `docs/asciidoctor-pdf-differences.md` and nowhere else (design D19), each
      rendered in both programs and each approved one pinned by a test. Verified
      by reading the references in the inventory, the README and D19.
      **Done:** five had no test and have one now: the date of the document, a
      `[sect1]` chapter, a tenth list held in place, an attribute in an
      attribution, and an escape inside `pass:[]`. The user decided the 19 that
      were open on 2026-12-17: seven are kept, and twelve are open problems, to
      be corrected in later changes.

## 15. Fifth review: conditionals around comments in lists

- [x] 15.1 Settle every conditional in a comment that is in an item, however the
      comment ends, and in the items after it (design D18). Verified by
      `block_boundaries.rs`, each case seen to fail first.
      **Done:** what is open in an item ends with it, and no comment in an item or
      a block is shown to the parser while it settles conditionals.
- [x] 15.2 Set an attribute under any item, not only the first, where Asciidoctor
      does. Verified by `block_boundaries.rs`.
      **Done:** by the same rule.
- [x] 15.3 Compare with the reference on random documents of lists, comments and
      conditionals, and correct every cause that is left. Verified by
      `block_boundaries.rs` and a new property in `kept_words.rs`: what a condition
      near a comment leaves out is never set.
      **Done:** 96,000 documents, see D18. Corrected with it: text after a comment
      under an item, a `[comment]` above a list, a title under a comment, a `+` that
      was printed, and a term in a verse with `subs`.
- [x] 15.4 Check the earlier random documents again, the properties with 50,000
      cases each, and `scripts/ci/gate.sh`.
      **Done:** no document that matched before this change stopped matching,
      apart from the two in D18. The open problem "Conditionals inside a comment"
      is solved and no longer in `docs/asciidoctor-pdf-differences.md`.
- [x] 15.5 Keep a note, a quotation or a section after a comment in an item what
      it is, and compare structure and not only words (design D18). Verified by
      `block_boundaries.rs`, each case seen to fail first.
      **Done:** 15.3 had made item text of a note after a comment, put what comes
      after a term in it where the comment was two blank lines below, and set an
      attribute that is part of a comment. Every kind of item, comment and block
      after it was compared, with up to two blank lines and a `+` between them.

## Workflow follow-up

- Hand the upstream issue drafted in 3.6 to the user; posting it is their
  decision.
- Archive the change once implemented and reviewed.
