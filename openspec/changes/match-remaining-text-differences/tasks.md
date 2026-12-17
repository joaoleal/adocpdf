## 1. References

- [ ] 1.1 Let our renderer write typed `&`, `<` and `>` as references, and give the
      parser's strings a type that only the decoder opens (design D1). Verified
      by every existing test passing unchanged, by tests that a title, a name, a
      caption and a separator with `A & B <c>` print so, and by no string of the
      parser's being read elsewhere, which then does not compile.
- [ ] 1.2 Read a reference by what the value says instead of by the attribute's
      name (design D2). Verified by tests for cases 10, 11 and 12, for the mixed
      value, for `\&a1;`, and by the existing table of `subs` values.
- [ ] 1.3 Read attributions in their three spellings, and attributes that are printed
      by themselves (design D2). Verified by tests for case 16, for `+&#167;+` and
      `+++&#167;+++`, for `[quote, Ann {co}]` still printing `§`, and for each
      attribute the spec names, with and without a backslash.
- [ ] 1.4 Add `&nbsp;` to the names that are read. Verified by tests for case 9 in
      each place the spec names, and by a line not ending there.
- [ ] 1.5 Extend the module `properties` to the decoder: each reference is read
      once, and none becomes structure. Verified by
      `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`, and
      by `cargo mutants` on `inline.rs` with no survivor.

## 2. Runs of marks

- [ ] 2.1 Print every run of underscores that stands alone, or is of five or more
      (design D3). Verified by a table of every run of 1 to 24 underscores alone,
      touching a letter on either side or both, between words, in brackets, in
      bold, in code, in a title, a list item, a link's text and an attribution,
      and by the lines with several runs in the spec.
- [ ] 2.2 Do the same for `*`, `#`, backticks, `^` and `~`. Verified by the same table
      for each, and by `___a___`, `**a**`, `##a##`, ``` ``a`` ```, `^a^` and `~a~` being
      what they are today.
- [ ] 2.3 State it as a property: for text of words, spaces, punctuation and runs
      of each mark that stand alone, the page has the text as typed; and for any
      text, the step leaves every character that is not a marker. Verified as in
      1.5.

## 3. The title

- [ ] 3.1 Read a title set by `:doctitle:` as a title line (design D6). Verified by
      tests for cases 19 to 21, for each kind of formatting, for an attribute in
      it, a value over two lines, `:!doctitle:`, an entry below the header and one
      in a conditional, and by whole documents in both spellings giving the same
      model and the same source locations in the report.
- [ ] 3.2 Pin text between plus signs in each place the spec names. Verified by one
      test for each; all but `doctitle` pass before the change.
- [ ] 3.3 Write the title into the PDF's properties (design D7). Verified by `pdfinfo`
      giving the same for both programs in each scenario, by hostile text coming
      back as typed through the real engine, and by `pdftotext` finding the pages
      unchanged.

## 4. Attributions and lists

- [ ] 4.1 Show a cross-reference in an attribution as the reference does (design
      D4). Verified by tests for case 17, `<<#bio>>`, `xref:bio[Her life]` and
      `xref:other.adoc[]`, compared with the reference.
- [ ] 4.2 Keep the backslash of an escaped directive after a description's
      attributes (design D5). Verified by tests for the nine shapes compared on
      2026-12-17: an id, a role, a title, a blank line before or instead of the
      id, a bulleted list, `include`, a line that only resembles a directive, and
      an attached block.

## 5. Third round

These build on `render-document-structure`, whose `reading/` module they change.

- [ ] 5.1 Read a raw passthrough's codes (design D9). Verified by a test for each
      row of D9's table, and for a `++++` block, in a paragraph, a title line, a section title, a caption,
      an item and a term, compared with the reference, and by the module
      `properties` showing that a raw passthrough of any text creates no structure
      and is decoded once, run with `PROPTEST_CASES=50000`.
- [ ] 5.2 Put the title's tree in place of `{doctitle}` (design D10). Verified by
      tests for each scenario of the requirement, for italics, code and a link,
      for a title set by `:doctitle:`, and for `:a: {doctitle}` staying plain text,
      the open problem.
- [ ] 5.3 Leave `{title}` unreplaced in the body (design D11). Verified by tests for
      both scenarios, for the document's title staying `Ann § Bob`, and for the
      locations in the report not moving.
- [ ] 5.4 Give a reported construct an optional reason, and print it after the
      location. Verified by `report_wording.rs` pinning a report with and without
      one, word for word.
- [ ] 5.5 Report each block title, attribute line and attribute entry that is not
      shown with its reason (design D12). Verified by `report_wording.rs` pinning
      every row of D12's table, and by no report for a title that is shown.
- [ ] 5.6 Report a two-line heading (design D13). Verified by a test that renders
      every row of D13's table, and a generated list of line pairs, in both
      programs, and requires a report exactly where the reference reads a
      heading, with the proposed `=`s matching its level.
- [ ] 5.7 Keep text after an attribution line (design D14). Verified by tests for
      the scenarios, compared with the reference, and by the locations of a
      report on that line not moving.
- [ ] 5.8 Attach a block after a term's text (design D15). Verified by tests for
      the scenarios and for a nested description, compared with the reference.
- [ ] 5.9 Show escaped conditionals in a conditional left out (design D16).
      Verified by tests for `ifdef`, `ifndef`, `ifeval` and `endif` escaped there,
      for an escaped `include`, and for a conditional that holds, compared with
      the reference.

## 6. Waiting for the parser

Each starts when a release of `asciidoc-parser` has the fix (design D8).

- [ ] 6.1 Take the release, and read an admonition's `subs` in the mapper as a
      paragraph's is read. Verified by tests for case 13 with `none`, `attributes`,
      `quotes` and an unknown name.
- [ ] 6.2 Verify the division of an attribution line with that release. Verified by
      tests for case 15, for both kinds of comma and for `<<bio,Her life>>`.
- [ ] 6.3 Verify attributes' values with that release. Verified by tests for case 22 in
      a paragraph, an item, a title and a listing, and for `$$…$$`, `+++…+++` and
      `pass:[…]` inside a value and as a whole one.

## 7. Records

- [ ] 7.1 Update `docs/asciidoc-support.md`: take out the limit on escapes in an
      attribution and the cases of `subs=attributes` that no longer differ; add
      the run of underscores and `&nbsp;`; say that a code in `+++…+++` or
      `pass:[…]` gives its character, where it now says `+++&lt;+++` prints
      `&lt;`. Verified by `support_inventory.rs`.
- [ ] 7.2 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences and the user's answers. The four approved ones go into "Kept on
      purpose", formatting beside a run into "Open problems". Verified by
      rendering each of the fifteen cases and of the third round's in both programs and finding what the
      file says, and by nothing under "Open problems" that this change fixes.
- [ ] 7.3 Compare every expected file that changed with the reference's output.
      Verified by the pull request naming each with the case that changed it.
- [ ] 7.4 Run `scripts/ci/gate.sh`. Verified by it passing.
