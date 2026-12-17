# Tasks

## 1. Read every spelling of an inline role

- [x] 1.1 In `crates/adocpdf-asciidoc/src/inline.rs`, build a styled span's
  role list as design §1 describes (block style, then `Styled::roles`, then the
  quoted fallback when both are empty and there is no id; split on whitespace;
  de-duplicated in order), and open one frame per role as today. Add unit
  tests for every row of the design's table, for `[underline]#x#` being
  underlined with nothing reported, and for `[underline big]#x#` carrying both;
  and a test in `tests/parser.rs` showing `Lead [warning]^x^ end.` reports
  `role "warning"` and keeps `x`. Verified by
  `cargo test -p adocpdf-asciidoc --lib inline::` and `--test parser`.

## 2. Restate the survival property

- [x] 2.1 Rewrite `reserved_characters_survive` as design §2 states it, keep the
  counterexample line in `proptest-regressions/inline.txt`, and confirm the
  new property fails on the counterexample with task 1.1 reverted and passes
  with it. Verified by
  `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib properties::`.
  Outcome: all three pass at 50,000 cases (61 s); with 1.1 reverted the new
  property fails at once with "1 of 1 lost without a report". The sibling
  `reserved_characters_create_no_structure` needed the same correction — see
  design §2.

## 3. Run the inline properties deeper

- [x] 3.1 Set `ProptestConfig::with_cases(8192)` on the inline `properties`
  module with the measurement in a comment; time the module under
  `cargo llvm-cov` and lower the count, recording why, if it adds more than a
  minute. Verified by the timings recorded in the comment.
  Outcome: under `cargo llvm-cov` the three properties take 0.39 s at 256
  cases and 10.1 s at 8,192; 8,192 kept. `PROPTEST_CASES` still overrides it
  (checked: 256 brings the run back to 0.39 s).

## 4. Documentation

- [x] 4.1 Add the deep-run rule to AGENTS.md (design §4) and note in
  `docs/asciidoc-support.md`'s Roles section that `[warning]#x#` and
  `[.warning]#x#` are the same role. Verified by `typos` and by reading.

## 5. Gate

- [x] 5.1 Run `scripts/ci/gate.sh`; all jobs pass, coverage at or above 90%.
  Verified by its output.
  Outcome: all 18 jobs pass; line coverage 95.79%.

## Workflow follow-up

- Archive the change once merged.
- Draft, for review before posting, an asciidoc-parser issue: `Styled::roles`
  omits the block-style role the crate's own HTML renderer emits.
