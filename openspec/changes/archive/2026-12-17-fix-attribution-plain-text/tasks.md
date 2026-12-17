# Tasks

Each task starts with its tests: write them, see them fail for the reason
given, then change the code.

## 1. Character references in text that arrives as a string

- [x] 1.1 In `crates/adocpdf-asciidoc/src/inline.rs`, make `map_plain_text`
      resolve character references in one pass over `split('&')`, sharing a new
      `referenced_character(name) -> Option<char>` with
      `resolve_character_reference`, and make `numeric_character_reference`
      accept only the parser's pattern (design D1, D3). Update the rustdoc of
      `map_plain_text` and the module's "Where a renderer is still involved"
      section to say what is resolved, and that an escape is lost (D2).
      Verified by a table test over `map_plain_text` that fails first on
      `a &#167; b` and covers:
      - `&#167;`, `&#xA7;`, `&#xa7;`, the five named references, `&hellip;`;
      - both sides of each length limit: `&#9;`, `&#33;`, `&#99999;`,
        `&#100000;`, `&#x9;`, `&#x21;`, `&#x1F600;`, `&#x01F600;`;
      - `&#XA7;`, `&#A7;`, `&#+167;`, `&#x+A7;`, `&#xD800;`, `&#1114112;`,
        `&#;`, `&;`, `&#167` unterminated, a lone `&`, the empty string;
      - `&amp;#167;`, `&#38;lt;`, `&&#167;;`, `a & b; c`;
      - `&#60;b&#62; &#42;x&#42;` giving exactly one text node and no report.
      Outcome: split into four tests (what resolves, what does not, once only, text
      only). Three failed before the change on an unresolved reference; the one
      over near-references passed before and after, as it should.
- [x] 1.2 Add the two properties of design D5 to the `properties` module, with
      a comment giving the reason for each exclusion in the generator. Verified
      by both passing with 1.1, and by the comparison with body text failing
      when the call to the resolver is removed for the check. Then run
      `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`
      with all five passing. Fix any counterexample and commit its seed; do not
      narrow the generator to avoid one without recording why.
      Outcome: both failed without the resolver (minimal inputs `&amp;` and `&`) and
      pass with it. All five pass at 50,000 cases; no new seed.
- [x] 1.3 Add tests through `AsciidocParser` in
      `crates/adocpdf-asciidoc/tests/parser.rs`: a reference in the attribution
      and in the citation title in all three spellings (a `--` line, a quoted
      value, an unquoted value); one in `:doctitle:`; one in a verse's
      attribution; and `\&#167;` resolving in an attribution while staying
      literal in a paragraph, with a comment pointing to design D2. Add to
      `crates/adocpdf-cli/tests/blocks.rs` a test that an attribution of
      `&#34;) #pagebreak() &#92; &#60;b&#62;` reaches the page text as
      `") #pagebreak() \ <b>` on one page. Add a characterisation input and
      expected file, `attributions`, with one quote per case. Verified by the
      tests passing, and by the new expected file being read line by line
      before it is accepted.
      Outcome: before the change the page test read
      `&#34;) #pagebreak() &#92; &#60;b&#62;` as typed. The new expected file was
      read line by line.
- [x] 1.4 Update `docs/asciidoc-support.md`: say under "Inline" that a
      reference in an attribution or citation title is resolved even when
      escaped or in a passthrough, and why; and replace the paragraph claiming
      that `+++&lt;+++` decodes in body text, which has not been true since the
      tree is read, correcting that row's status and tier if nothing else
      keeps it `partial`. Verified by `typos`, by
      `cargo test -p adocpdf-cli --test support_inventory`, and by the 1.3
      tests covering each claim made.
      Outcome: the passthrough row stays `partial`, now for the reason that is true:
      a passthrough naming its substitutions does not have them applied.

## 2. Inline anchors

- [x] 2.1 In `crates/adocpdf-asciidoc/src/inline.rs`, make an anchor add no text
      in either path, and name it `anchor "<id>"` in the report for body text
      (design D4). Tests first:
      - change the `[[ann]]Ann` row of
        `an_attribution_shows_what_a_reader_would_see_of_each_construct` from
        `annAnn` to `Ann`, and add an `anchor:ann[Ann Smith]Bob` row showing
        `Bob`;
      - move the anchor out of `unsupported_constructs()`, whose tests would
        pass trivially for an empty text, into a test of its own asserting both
        the exact text and the exact report for `[[ann]]Ann`,
        `anchor:ann[]Ann`, `[[ann,Ann Smith]]Ann` and
        `anchor:ann[Ann *Smith*]Bob`;
      - in `tests/parser.rs`, a bibliography item `[[[ann]]] Ann Smith` reading
        `[ann] Ann Smith` and reporting `anchor "ann"`.

      Replace `characterisation/expected/anchors.expected` by hand, in the same
      commit, saying why. Verified by those tests failing before the change and
      passing after, and by the only difference in that file being the removed
      ids and reference text and the three report entries that now name an id.
      Outcome: as described. Before the change the new tests read `annAnn` and
      `[ann][ann] Ann Smith`. A further test pins the accepted limit, that an
      anchor in an attribution is not reported.
- [x] 2.2 Say in the "References" section of `docs/asciidoc-support.md` that an
      anchor prints nothing and is reported with its id in body text, and is
      not reported in an attribution or citation title, along with the other
      constructs lost there without a report (roles, ids, links, images,
      footnotes). Verified by `typos` and
      `cargo test -p adocpdf-cli --test support_inventory`.
      Outcome: done; the paragraph covers `:doctitle:` titles as well.

## 3. Verification

- [x] 3.1 Run the enforced mutation command with the workflow's seed:
      `PROPTEST_RNG_SEED=1 cargo mutants --no-shuffle --file crates/adocpdf-asciidoc/src/inline.rs`.
      Verified by 0 missed and 0 timeouts with no exclusion added. A survivor is
      killed by a test, not excluded.
      **Outcome:** Done on cbef84f, for both changes: 119 mutants, 112 caught, 7 that
      do not compile, 0 missed, 0 timeouts. No exclusion added.
- [x] 3.2 Run `scripts/ci/gate.sh` after the last commit. Verified by all
      eighteen jobs passing, with line coverage at or above the 90% floor.
      **Outcome:** Done on cbef84f, for both changes: all eighteen jobs pass, with
      96.65% line coverage.

## Workflow follow-up

- Archive the change once merged.
- If `render-document-structure` has merged or is about to, check its subtitle
  comparison as design.md describes.
- With the user's agreement, post the three upstream points from design.md.
- Propose the body-text follow-ups from design.md as their own change, starting
  with references that arrive through an attribute.
