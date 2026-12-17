## 1. The mapper cannot hang under mutation

- [x] 1.1 Change `Builder::finish` in `crates/adocpdf-asciidoc/src/inline.rs`
      to close leftover frames a counted number of times, one fewer than the
      depth read on entry, instead of `while self.stack.len() > 1` (design
      D1). Rewrite the comment above it to say why the count is fixed.
      Verified by:
      - `cargo test -p adocpdf-asciidoc` passing unchanged;
      - `cargo mutants --list --file crates/adocpdf-asciidoc/src/inline.rs`
        no longer listing any `Builder::finish` mutant on the `>` operator;
      - `cargo mutants --file crates/adocpdf-asciidoc/src/inline.rs --re 'in close$|replace close with'`
        reporting both `close` mutants CAUGHT, not TIMEOUT.

## 2. Every survivor is killed or argued equivalent

- [x] 2.1 Add one test asserting that a body containing
      `&amp; &lt; &gt; &quot; &apos;` maps to the five characters they name
      (design D5). Verified by the test passing, and by
      `cargo mutants --file crates/adocpdf-asciidoc/src/inline.rs --re resolve_character_reference`
      reporting no MISSED.
- [x] 2.2 Add tests that kill every `PlainTextRenderer` mutant (design D5):
      one reading each construct through a quote attribution, one rendering a
      callout in a listing, and one asking for an image's and an icon's
      address during a parse. Each asserts what a reader sees or what the
      method promises. Verified by the tests passing, and by
      `cargo mutants --file crates/adocpdf-asciidoc/src/inline.rs --re PlainTextRenderer`
      reporting no MISSED and no exclusion in place.
- [x] 2.3 Assert that an entry after a quoted role is still reported, which
      kills the survivor #46 introduced in `span_other_attributes`. Verified
      by the test passing and by 4.1 reporting no MISSED.

## 3. The workflow and the documentation

- [x] 3.1 In `.github/workflows/mutants.yml`, make three changes (design D6,
      D7):
      - set `PROPTEST_RNG_SEED` to a fixed value in both jobs;
      - rename the enforced job to `no survivors in the three enforced files`;
      - correct the header to three files, and add why a timeout fails the
        job and why the seed is fixed.

      Leave the `cargo mutants` invocations and the file list as they are.
      Verified by `actionlint` and `zizmor` passing (the gate's
      workflow-syntax and workflow-security jobs).
- [x] 3.2 Rewrite the mutation-testing row of the "Where each rule is
      configured" table in `AGENTS.md`:
      - the enforced scope and seed point at `.github/workflows/mutants.yml`;
      - the exclusions row says there are none, and that the first goes in
        `.cargo/mutants.toml` with a proof.

      Verified by `test -e` on the workflow path, and by review.

## 4. Verification

- [x] 4.1 Run the enforced job's command locally over the three files with the
      seed from 3.1 set. Verified by cargo-mutants exiting 0, with 0 MISSED
      and 0 TIMEOUT.
- [x] 4.2 Audit that run's `mutants.out/log/`: no single "minimal failing
      input" may be the only failure across unrelated mutants (design D6,
      Risks). Verified by recording the distinct minimal inputs and the
      mutants each killed in the commit message or pull request.
- [x] 4.3 Run `scripts/ci/gate.sh` and hold the 90% coverage floor without
      lowering it. Verified by a green gate across all eighteen jobs.
      Separately, run
      `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`.
      Verified by all three properties passing. Fix any counterexample it
      finds; do not weaken the property.

## Workflow follow-up

- Trigger `mutants` with `workflow_dispatch` on the branch once it is pushed,
  and merge only after a green dispatch.
- Open a separate change for character references in an attribution:
  `-- Ann &#167; Bob` prints `&#167;` as typed (see proposal.md, Non-goals).
