## 1. Values

- [ ] 1.1 Add `Color`, `GlyphSet`, `CalloutStyle` and `BulletStyle` to
      `adocpdf-core` and put the last two on `Theme`, with Asciidoctor PDF's
      defaults (design D6). Verified by unit tests: an empty or control
      character glyph is refused, `circled` has 20 glyphs, two themes differing
      only here classify as a change that breaks no page.
- [ ] 1.2 Add `NumeralStyle` and its numerals to `adocpdf-core` (design D4).
      Verified by a table test over every style at 1, 2, 26, 27, the 24th Greek
      letter, 0 and -2, and by a property that the numeral of `n` and `n + 1`
      always differ.

## 2. Text that is lost or run together

- [ ] 2.1 Break runs wider than their line in paragraphs and verbatim blocks,
      wherever those stand (design D8). Verified by a layout test of every place
      listed in design.md that holds one, no glyph outside the margins and the
      extracted text equal to the source's; by the three cases that wrap today
      being unchanged; and by the timing in the risks.
- [ ] 2.2 Do the same in headings, titles, terms and the contents. Settle first
      whether `layout` can stand there. Verified by the remaining places of that
      list, and by a property over runs of any characters, read back from the
      PDF, with 50,000 cases before merging.

- [ ] 2.3 Render a verse with the lines `ab`, tab, `cd` and `*ab*`, tab, `cd` in both
      programs, before any test of it is written. Verified by the reference
      leaving two spaces in the first and one in the second, read from the words'
      positions in its PDF. If it does anything else, stop and report it: the
      user approved a difference from that.
- [ ] 2.4 Keep the lines and indents of a verse (design D9, D10). Verified by
      mapper tests for each row of design.md's table on verses, by a layout test
      of their positions on the page, by paragraphs and `%hardbreaks` unchanged,
      and by a new property: a verse of any lines, each beginning with any kind
      of node, has as many lines as its source. `inline.rs` is one of the files
      whose mutants are enforced, so also by both of these, before merging:
      `cargo mutants --no-shuffle --file crates/adocpdf-asciidoc/src/inline.rs`
      with no survivor, and
      `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`.

## 3. Callouts

- [ ] 3.1 Carry callouts from the parser to the page: `Verbatim` as pieces, the
      mapper reading `ParsedNode::Callout`, the emitter drawing the theme's
      glyph, M+ 1mn Regular embedded with its licence (design D1, D2, D7). Give
      `LICENSING.md` the face. Verified by mapper tests for each comment mark,
      `<.>`, several on a line, an escaped one and one mid-line; by an
      `adocpdf-cli` test reading `①` in the frames, in the theme's colour; and
      by the emitter refusing nothing a document can type. Include a
      callout with spaces after it.
- [ ] 3.2 Set a callout list with the same glyphs, counted from one (design
      D3), reporting a list out of sequence and a number without a glyph.
      Verified by tests for a title, an attached block, `<2>` before `<1>`, and
      21 callouts.

## 4. Lists

- [ ] 4.1 Honour numeral styles, starts, `%reversed` and the styles without a
      numeral. Verified by an end-to-end test of the table in design.md, and by
      the unknown style and the impossible start being reported.
- [ ] 4.2 Choose bullets by the depth of design D5. Verified by tests for four
      depths, a list inside a numbered one, one inside an example inside an
      item, and a declared shape that is not inherited.
- [ ] 4.3 Set `[ordered]` and `[unordered]` description lists as lists, with
      `subject-stop` and `stack`. Verified by tests for each scenario, and for
      a term ending in `?`.

- [ ] 4.4 Give a plain item of a checklist no marker (design D11). Verified by
      tests for both scenarios, compared with the reference's output.

## 5. Records

- [ ] 5.1 Update `docs/asciidoc-support.md` (callouts honoured, list styles) so
      `support_inventory.rs` renders each new claim. Verified by that test.
- [ ] 5.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and add the verse tab, the
      callout list's title, the kerning of split runs and what only adds a report. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
- [ ] 5.3 Render the documents of design.md's table, and a run in each place it
      lists, with both programs and attach the pictures to the pull request.
      Verified by each row agreeing with the reference, the callout list's title apart.
- [ ] 5.4 Run `scripts/ci/gate.sh`, and once more, if `inline.rs` changed after
      task 2.4, its mutation run and its properties at 50,000 cases. Verified by
      all of them passing.
