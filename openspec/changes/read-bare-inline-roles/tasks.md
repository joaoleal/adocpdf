# Tasks

## 1. Read every spelling of an inline role

- [ ] 1.1 In `crates/adocpdf-asciidoc/src/inline.rs`, build a styled span's
  role list as design §1 describes (block style, then `Styled::roles`, then the
  quoted fallback when both are empty and there is no id; split on whitespace;
  de-duplicated in order), and open one frame per role as today. Add unit
  tests for every row of the design's table, for `[underline]#x#` being
  underlined with nothing reported, and for `[underline big]#x#` carrying both;
  and a test in `tests/parser.rs` showing `Lead [warning]^x^ end.` reports
  `role "warning"` and keeps `x`. Verified by
  `cargo test -p adocpdf-asciidoc --lib inline::` and `--test parser`.

## 2. Restate the survival property

- [ ] 2.1 Rewrite `reserved_characters_survive` as design §2 states it, keep the
  counterexample line in `proptest-regressions/inline.txt`, and confirm the
  new property fails on the counterexample with task 1.1 reverted and passes
  with it. Verified by
  `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`.

## 3. Run the inline properties deeper

- [ ] 3.1 Set `ProptestConfig::with_cases(8192)` on the inline `properties`
  module with the measurement in a comment; time the module under
  `cargo llvm-cov` and lower the count, recording why, if it adds more than a
  minute. Verified by the timings recorded in the comment.

## 4. Documentation

- [ ] 4.1 Add the deep-run rule to AGENTS.md (design §4) and note in
  `docs/asciidoc-support.md`'s Roles section that `[warning]#x#` and
  `[.warning]#x#` are the same role. Verified by `typos` and by reading.

## 5. Gate

- [ ] 5.1 Run `scripts/ci/gate.sh`; all jobs pass, coverage at or above 90%.
  Verified by its output.

## Workflow follow-up

- Archive the change once merged.
- Draft, for review before posting, an asciidoc-parser issue: `Styled::roles`
  omits the block-style role the crate's own HTML renderer emits.
