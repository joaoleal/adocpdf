## 1. The mapper cannot hang under mutation

- [ ] 1.1 Change `Builder::finish` in `crates/adocpdf-asciidoc/src/inline.rs`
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

- [ ] 2.1 Add one test asserting that a body containing
      `&amp; &lt; &gt; &quot; &apos;` maps to the five characters they name
      (design D5). Verified by the test passing, and by
      `cargo mutants --file crates/adocpdf-asciidoc/src/inline.rs --re resolve_character_reference`
      reporting no MISSED.
- [ ] 2.2 Add a test, reached through a quote attribution, for each
      construct `PlainTextRenderer` renders: typographic replacement, line
      break, inline image, icon, link, anchor, cross-reference, index term,
      button, keyboard, menu, numbered footnote, and a callout if an
      attribution can carry one (design D5). Each test asserts the plain text
      a reader sees and is named for that behaviour. Verified by the tests
      passing, and by
      `cargo mutants --file crates/adocpdf-asciidoc/src/inline.rs --re PlainTextRenderer`
      reporting MISSED only for methods that task 2.3 argues equivalent.
- [ ] 2.3 For each `PlainTextRenderer` mutant still MISSED after 2.2, either
      write the test that reaches it or show that no source can reach the
      method. Each one shown unreachable gets an anchored `exclude_re` entry
      in a new `.cargo/mutants.toml`, with a comment giving the argument
      (design D5). Skip this task's file creation if nothing is left.
      Verified by a run over `inline.rs` with 0 MISSED, and by review of each
      argument.

## 3. The workflow and the documentation

- [ ] 3.1 In `.github/workflows/mutants.yml`, make three changes (design D6,
      D7):
      - set `PROPTEST_RNG_SEED` to a fixed value in both jobs;
      - rename the enforced job to `no survivors in the three enforced files`;
      - correct the header to three files, and add why a timeout fails the
        job and why the seed is fixed.

      Leave the `cargo mutants` invocations and the file list as they are.
      Verified by `actionlint` and `zizmor` passing (the gate's
      workflow-syntax and workflow-security jobs).
- [ ] 3.2 Rewrite the mutation-testing row of the "Where each rule is
      configured" table in `AGENTS.md`:
      - the enforced scope and seed point at `.github/workflows/mutants.yml`;
      - exclusions point at `.cargo/mutants.toml` only if task 2.3 created it,
        and otherwise the row says there are none yet and where the first one
        goes.

      Verified by `test -e` on every path the table names.

## 4. Verification

- [ ] 4.1 Run the enforced job's command locally over the three files with the
      seed from 3.1 set. Verified by cargo-mutants exiting 0, with 0 MISSED
      and 0 TIMEOUT.
- [ ] 4.2 Audit that run's `mutants.out/log/`: no single "minimal failing
      input" may be the only failure across unrelated mutants (design D6,
      Risks). Verified by recording the distinct minimal inputs and the
      mutants each killed in the commit message or pull request.
- [ ] 4.3 Run `scripts/ci/gate.sh` and hold the 90% coverage floor without
      lowering it. Verified by a green gate across all eighteen jobs.
      Separately, run
      `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`.
      If it meets the known `"[#\u{fdd0}]~©~"` defect, record that and leave
      the property as it is; the defect has its own follow-up.

## Workflow follow-up

- After merge consent: trigger `mutants` with `workflow_dispatch` on the
  branch, and merge only after a green dispatch.
- Open a separate change against `inline-formatting` for the id-shorthand
  defect (`"[#\u{fdd0}]~©~"` loses a reserved character without a report),
  starting from the probe recorded in design.md.
