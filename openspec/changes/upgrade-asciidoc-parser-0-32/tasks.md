# Tasks

## 1. Baseline on 0.31.3

- [ ] 1.1 Add to the characterisation corpus, on the unmodified tree, a
      formatted attribution in each spelling (a `--` line, a single-quoted and
      an unquoted value), an escaped reference and an anchor in an
      attribution line, and counters and footnotes in a list (the four rows of
      the open problem "Counted too often by the parser"). *Verified by:* the
      characterisation test passes on 0.31.3 with the new expected files.

## 2. Build on 0.32.0

- [ ] 2.1 Pin `asciidoc-parser = "=0.32.0"` and move `fuzz/Cargo.lock` to it.
      Migrate `crates/adocpdf-asciidoc` (design §1, §2): the renames, the
      `Document` lifetime, the warning fields, the `PlainTextRenderer`
      signatures and a `render_stem` override, and a wildcard arm on each
      `#[non_exhaustive]` enum that reports what it cannot name. Change no
      workaround yet. *Verified by:* `cargo test -p adocpdf-asciidoc -p
      adocpdf-cli` passes. The corpus is byte-identical except where an
      upstream fix changes it; each such difference is committed on its own
      with its reason, and any that moves away from Asciidoctor PDF is listed
      for the user rather than accepted.

## 3. Remove the workarounds 0.32.0 makes unnecessary

- [ ] 3.1 Map a quote's attribution and citation title from
      `attribution_inlines()` and `citetitle_inlines()` through
      `map_attribution` (design §3). Rewrite
      `every_spelling_of_an_attribution_is_plain_text`,
      `the_plain_text_renderer_writes_no_markup`,
      `an_attribution_shows_what_a_reader_would_see_of_each_construct` and
      `an_anchor_in_an_attribution_disappears_without_a_report` to assert the
      new spec scenarios, including that `*Abraham*` on a `--` line becomes a
      strong span. Rewrite the property
      `a_reference_reads_the_same_in_an_attribution` to compare the tree read
      with the body read. Update `AGENTS.md` ("Structure never travels
      in-band") and the module docs of `inline.rs` and `parser.rs` to name the
      reads that still go through `PlainTextRenderer`. *Verified by:* the
      tests pass; the corpus difference for attributions is committed with
      this change and its reason; `PROPTEST_CASES=50000 cargo test -p
      adocpdf-asciidoc --lib properties::` passes.
- [ ] 3.2 Read inline roles from `Styled::roles` (design §5). *Verified by:*
      `a_role_is_read_however_the_author_spells_it` and the other role tests
      pass unchanged (`git diff` shows no change to them), and the roles
      corpus is byte-identical.
- [ ] 3.3 Delete `[span_slice_debug_assertion]` from
      `fuzz/known-crashes.toml` and expect zero entries in `known_crashes.rs`.
      Rewrite `a_title_that_trips_a_debug_assertion_upstream_does_not_escape`
      to assert that each sample renders and reports the missing attribute at
      the reference's line and column. Update the doc comment on `contain`.
      *Verified by:* `cargo test -p adocpdf-asciidoc` in the debug profile
      and `cargo test -p adocpdf-asciidoc --release --test parser_refusal`.
- [ ] 3.4 Add end-to-end tests for counters in description-list terms and in
      an attached block's title, and footnotes in an attached block's title
      (design §7). *Verified by:* they pass on 0.32.0 and fail on 0.31.3
      (checked by temporarily reverting the pin, not committed).
- [ ] 3.5 Restate the reasons in `numbering.rs` and `watch_numbering` (design
      §4). *Verified by:* `tests/section_numbering.rs` passes unchanged.

## 4. Docs

- [ ] 4.1 Update `docs/asciidoctor-pdf-differences.md`: remove the open
      problems that are fixed (escaped reference in an attribution line,
      memory with many attributes), and reduce "Counted too often by the
      parser" to what is left. Update `docs/asciidoc-support.md` (the parser
      version, roles, the attribution paragraphs, section numbering, the
      abrupt-failure paragraph). *Verified by:* the gate's spelling job, and
      `grep -rn "0\.31\|1479\|1497\|1463" docs/` finds only history.

## 5. Integration

- [ ] 5.1 Run `scripts/ci/gate.sh`. *Verified by:* all 18 jobs pass, with line
      coverage at or above 90%.
- [ ] 5.2 Validate the change: `npx @fission-ai/openspec@2.4.1 validate
      upgrade-asciidoc-parser-0-32 --strict`. *Verified by:* it reports the
      change valid.

## Workflow follow-up

- Run the fuzz target on nightly when available:
  `cargo +nightly fuzz run parse_plan_emit -- -max_total_time=300
  -timeout=10`. Report anything found rather than recording it silently.
- The user decides whether to close #41, #42, #45, #53 and #55.
