# Tasks

Each task starts with its tests: write them, see them fail for the reason
given, then change the code.

## 1. References in an attribute's value

- [x] 1.1 In `crates/adocpdf-asciidoc/src/inline.rs`, resolve a raw ampersand
      followed by the rest of a reference while walking siblings (design D1),
      and keep it literal after a backslash when the value came from an
      attribute entry (D2). Share `leading_reference` with
      `resolve_references`. Verified by unit tests that fail first on
      `A{nbsp}B` reading `A&#160;B`, covering: every predefined character
      attribute in the spec's list with its exact text; `:co:` in decimal and
      hexadecimal; `&amp;#167;` resolved once; `\&#167;` in a value;
      `{backslash}{nbsp}`; `{amp}#167;`; `*{amp}*#167;` and `&hellip;`
      unchanged; `{co}` inside bold, monospace, curved quotes and link text;
      `:x: &#42;b&#42; &#60;i&#62;` giving one text node; and `+{co}+`,
      `+++{co}+++`, `\{co}` and `\&#167;` unchanged.
      **Outcome:** Done. Failed first as described. A literal backslash is now told
      apart from a resolved `&#92;`, which 1.3 found.
- [x] 1.2 Add `crates/adocpdf-asciidoc/src/substitutions.rs`, which says
      whether a block applies replacements after attribute references (D3), and
      pass the answer through `map_inlines_under` from paragraphs, quotations
      and verbatim blocks. Verified by a table test of the function over the
      `subs` values in design.md's comparison plus `replacements,attributes`,
      for a block that is normal by default and one that is verbatim; and by
      tests in `tests/parser.rs` that `{co}|{cpp}|&#167;` reads
      `&#167;|C++|§` in a listing with `subs=attributes`, `§|C++|§` with
      `subs="attributes,replacements"` and with `subs=normal`, and as written
      in a listing with no `subs`; the same for a paragraph and a verse.
      **Outcome:** Done. An indented literal paragraph is pinned as a limit (D2).
- [x] 1.3 Add a property to the `properties` module: for text from
      `reference_text`, an attribute set to it reads, in a paragraph, as
      `map_plain_text` reads that text. (Not as the same text typed there: two
      `#` typed in a paragraph mark a highlight, and in a value they do not.)
      Run
      `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`
      with all six passing. Verified by that run, and by the new property
      failing when the pairing in 1.1 is disabled. Any counterexample is fixed
      and its seed committed, or the exclusion is explained in the generator.
      **Outcome:** Done. Found `&#92;&#00;`, fixed and its seed committed. All six pass
      at 50,000 cases.

## 2. Text a construct carries

- [x] 2.1 Resolve references in the strings design D4 names, when replacements
      apply. Verified by tests that fail first on `image:x.png[A & B]` reading
      `A &amp; B`, covering an image, an icon, a button, keys, a menu, a
      cross-reference and a link with no text, `\&#167;` in an image's text
      staying literal, and a passthrough with substitutions and `stem:[a & b
      &#167;]` unchanged.
      **Outcome:** Done. The three new tests failed first as described, except that the
      passthrough and `stem` test passed from the start, as it should.

## 3. No-break spaces

- [x] 3.1 Stop `fill` and `finish` from discarding U+00A0, U+2007 and U+202F
      (D5). Verified by unit tests that fail first on `a{nbsp}\nb`, covering
      each of the three beside a wrapped line and at the end of a paragraph and
      of a verse line, and by the existing filling tests passing unchanged.
      **Outcome:** Done. Failed first with the no-break space missing.
- [x] 3.2 Add layout tests in `crates/adocpdf-cli/tests/` reading the laid-out
      page: two words joined by `{nbsp}` are never divided at any of a range of
      positions near the end of a line, while the same words joined by a space
      are divided at one of them, so the test cannot pass by never reaching the
      margin. Verified by the test passing, and failing if `{nbsp}` is replaced
      by a space in its source.
      **Outcome:** Done, in `paragraph_fill.rs`, over 40 positions. The ordinary space
      is the control inside the test itself.

## 4. Everywhere it reaches the page

- [x] 4.1 Add a test in `tests/parser.rs` that `{co}{rsquo}` reads `§’` in each
      place the spec lists, and in a quote's attribution; a page-level test in
      `crates/adocpdf-cli/tests/blocks.rs` that a value of
      `&#34;) #pagebreak() &#92;` reaches one page as characters; and a
      characterisation input and expected file, `attribute-references`.
      Accept changes to existing expected files by hand, saying why in the
      commit. Verified by the tests, and by reading every changed line of those
      files.
      **Outcome:** Done. No existing expected file changed. The new one was read beside
      Asciidoctor PDF's output for the same input; the one new difference is the
      unquoted `[quote, Ann {co}]` now listed in design.md.
- [x] 4.2 Update `docs/asciidoc-support.md`: a row for the predefined character
      attributes with a sample that uses several, and a paragraph on keeping a
      reference literal and on the differences design.md lists. Verified by
      `typos` and `cargo test -p adocpdf-cli --test support_inventory`.
      **Outcome:** Done.

## 5. Verification

- [x] 5.1 Run the enforced mutation command from
      `.github/workflows/mutants.yml` over its three files with
      `PROPTEST_RNG_SEED=1`. Verified by 0 missed and 0 timeouts with no
      exclusion added.
      **Outcome:** Done on cbef84f, for both changes: 119 mutants, 112 caught, 7 that
      do not compile, 0 missed, 0 timeouts. No exclusion added.
- [x] 5.2 Run `scripts/ci/gate.sh` after the last code commit. Verified by all
      eighteen jobs passing, with line coverage at or above the 90% floor.
      **Outcome:** Done on cbef84f, for both changes: all eighteen jobs pass, with
      96.65% line coverage.

## Workflow follow-up

- Archive after `fix-attribution-plain-text`, whose code this builds on.
- With the user's agreement, post the upstream points from design.md.
