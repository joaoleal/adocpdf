# Tasks

## 1. Baseline on 0.29

- [x] 1.1 Add the characterisation corpus and its test (design §5) under
      `crates/adocpdf-cli/tests/characterisation/`, on the unmodified tree
      (`asciidoc-parser` 0.29.20). One input per inline node kind in the design
      §2 table, including `image:x.png[]` with no alt, each `Ui` form, each
      `CharRef` kind and both curly-quote kinds, plus the three
      `tests/fixtures/*.adoc`, a verbatim block, a verse and a list term. Store
      the emitted Typst markup and the skip report for each, and compare with
      `std` only. *Verified by:* the test passes on the unmodified tree. Then
      temporarily change the ellipsis that `render_character_replacement`
      emits, watch it fail and write a `*.actual` file, and revert.

## 2. Newly admitted characters reach the page

- [x] 2.1 Add an end-to-end test in `crates/adocpdf-cli/tests/` that builds a
      model paragraph (no parser involved) containing U+FDD0, U+FDEF,
      U+E000–U+E003, U+000B and U+000C, emits it, compiles it with the real
      engine and extracts the PDF text. *Verified by:* compilation succeeds;
      each character appears unchanged inside the emitted string literal; the
      text around it survives in the extracted PDF text. The PDF is not
      expected to contain the character itself: the embedded fonts have no
      glyph for these code points, so the engine draws nothing for them, as it
      already does for U+E004 today. If Typst rejects any of them, stop and
      raise it with the user before group 4: the spec then needs a bounded
      refusal for that character (design, Risks).

## 3. Read the inline tree

- [x] 3.1 Pin `asciidoc-parser = "=0.31.3"`. Replace `TypesetRenderer` and
      `decode*` with the tree mapper (design §1, §2), matching `InlineNode`
      exhaustively with no wildcard arm, and stripping U+200B from
      replacements. Switch every inline read in `parser.rs` to its tree:
      `Content::inlines()` for bodies and list terms, `title_content()` for
      block titles, `section_title_inlines()` for headings, and
      `Header::title_inlines()` for the document title. Read quote attribution
      and citation title as design §7 decides. Remove
      `with_inline_substitution_renderer`. Leave the
      three input guards and their range predicates in place. Re-express each
      `inline.rs` unit test that fed `decode` an encoded string as the same
      claim over source text; none is dropped. In `AGENTS.md`, remove the
      "special characters must be rendered as `&lt;`…" paragraph, whose reason
      (0.29's regexes) is gone. *Verified by:* the characterisation corpus is
      byte-identical, or each difference is committed separately with its
      reason, per design §5. `cargo test -p adocpdf-asciidoc -p adocpdf-cli`
      passes, with the refusal tests unchanged and still green.
      *Outcome:* 22 of 23 corpus documents are byte-identical. The one
      difference, `passthrough-with-subs`, is the change 3.2 specifies. The
      refusal tests could not stay green unchanged: 0.31.3 fixed both
      panics, so the five panic-family tests and `known_crashes.rs` failed at
      the pin itself and were rewritten under 4.3, as planned there.
- [x] 3.2 Map a `Raw` node carrying `source_text` to an unsupported
      "passthrough with substitutions" with the author's text (design §3).
      Add the `inline-formatting` scenarios as tests: `pass:q[*bold*
      <b>tag</b>]` renders its bracket text literally and is reported with its
      location; `pass:[*x*]` and `+++*x*+++` render literally and report
      nothing. Add `pass:q[image:/etc/passwd[]]`: its bracket text renders
      literally and no image construct is reported. The design's Sandbox note
      records why no file can be read. *Verified by:* those tests pass.
- [x] 3.3 Move the `properties` module to the mapper (design §6): widen the
      strategy to include U+FDD0–U+FDEF and U+E000–U+E003, and add the three
      properties. These drive `asciidoc_parser::Parser` directly, so the
      still-present guard does not mask them. Keep
      `proptest-regressions/inline.txt` intact. Reword the `inline.rs`
      rationale comment in `.github/workflows/mutants.yml`. *Verified by:* the
      properties pass at the default case count, all six saved seeds replay
      (`cargo test -p adocpdf-asciidoc properties`), and `actionlint` passes.

## 4. Withdraw the refusals the upgrade makes unnecessary

- [x] 4.1 Delete `refuse_input_that_could_forge_structure`,
      `is_reserved_marker`, `is_parser_sentinel`, the range constants, and the
      range check in `numeric_character_reference`. Rewrite each
      `tests/parser_refusal.rs` test that asserted one of those refusals so it
      asserts the "Source text is content only" scenario instead: the document
      renders, each character reaches the model text, and no structure
      results. Cover lone characters and the former placeholder shapes
      (`\u{e000}0\u{e001}`, `\u{e002}…\u{e003}`). Replace the `AGENTS.md`
      rule "Structure is spelled in an alphabet the document cannot type" with
      "Structure never travels in-band", naming the property tests from 3.3 as
      its enforcement. Update the reserved-characters paragraph of
      `docs/asciidoc-support.md`. *Verified by:* `cargo test -p
      adocpdf-asciidoc`, and `grep -rn "U+FDD0\|forge_structure"
      crates/ AGENTS.md docs/` finds only the new wording.
- [x] 4.2 Delete `refuse_input_that_would_not_terminate`,
      `CHARACTERS_UPSTREAM_CANNOT_PARSE` and
      `refuse_input_with_an_unterminating_carriage_return`. Extend
      `tests/termination_sweeps.rs` to the 2,801-input alphabet in the
      "Rendering returns on every input" scenario, asserting each returns
      within its existing time bound. Rewrite the VT/FF and CR refusal tests to
      assert that the documents render. Leave `adocpdf-cli/tests/hang_regressions.rs`
      unchanged: it was written to pass once the defect is gone. Update the
      termination paragraph of `docs/asciidoc-support.md`. *Verified by:*
      `cargo test -p adocpdf-asciidoc -p adocpdf-cli`, with `hang_regressions`
      green and unmodified (`git diff --stat` shows no change to it).
- [x] 4.3 Extract the `catch_unwind` in `parse_without_letting_a_panic_escape`
      into a generic `contain` (design §4), rewrite its error message to name
      no specific upstream defect, and unit-test it with a closure that
      panics. Remove both entries from `fuzz/known-crashes.toml` and move
      `known_crashes.rs`'s count assertion from 2 to 0, with its message
      reworded. Turn the `image:[alt]` refusal tests, including the one built
      by attribute substitution, into tests that it renders with its text as
      written and nothing reported. Update the abrupt-failure paragraph of
      `docs/asciidoc-support.md`. *Verified by:* those tests pass, and
      `scripts/ci/known-crashes.sh` run on an empty log with the empty record
      exits 0.

## 5. Integration

- [x] 5.1 Run `scripts/ci/gate.sh`. *Verified by:* all 18 jobs pass, with line
      coverage at or above 90%.
- [x] 5.2 Run the fuzz target on nightly against the result:
      `cargo +nightly fuzz run parse_plan_emit -- -max_total_time=300
      -timeout=10`. *Verified by:* no crash or timeout artifact in
      `fuzz/artifacts/`. Report anything found rather than adding it to the
      record silently.
      *Outcome:* `fuzz/Cargo.lock` still pinned 0.29.19 and was moved to
      0.31.3 first. The run found one new upstream defect: a `debug_assert!`
      at `span/slice.rs:17`, tripped by a document title with non-ASCII text
      before an unset attribute (`= Café {version}`). It was reported to the
      user. With their decision, it is recorded in `fuzz/known-crashes.toml`
      (count 0→1), pinned by a regression test in `parser_refusal.rs`, and
      drafted as an upstream issue for their review. A debug build refuses
      the document through `contain`; release renders it.
- [x] 5.3 Validate the change: `npx @fission-ai/openspec@2.4.1 validate
      upgrade-asciidoc-parser-0-31 --strict`. *Verified by:* it reports the
      change valid.

## Workflow follow-up

- Open the PR, noting that it supersedes Dependabot's #24. Close #24 with a
  pointer once this merges.
- Archive the change after review, then confirm that `openspec validate --all`
  still passes.
