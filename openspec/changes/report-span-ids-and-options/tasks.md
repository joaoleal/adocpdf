# Tasks

## 1. Report every part of a span's attribute list

- [x] 1.1 Append the CI counterexample
  (`cc 79d0a62f… # shrinks to text = "[#\u{fdd0}]`©`"`) to
  `crates/adocpdf-asciidoc/proptest-regressions/inline.txt`, keeping every
  existing line. Verified by `reserved_characters_survive` failing on it
  before 1.2 and passing after.
  Outcome: failed with "1 of 1 lost without a report" before 1.2, passes
  after.
- [x] 1.2 In `crates/adocpdf-asciidoc/src/inline.rs`, report a styled span's
  ids, options and remaining attributes as design §1–§3 describe, with unit
  tests for every row of the design's table, for `["q",role=r]`, for a
  second `#` shorthand, for an id beside an honoured role, and for a
  prefixed passthrough; and a test in `tests/parser.rs` showing
  `Lead [#here]#x# end.` keeps `x` and reports `id "here"`. Update the
  existing test row that expects `[#i]`, `[%o]` to report nothing. Verified
  by `cargo test -p adocpdf-asciidoc`.
  Outcome: also reports a second `role=`, `opts=` or `options=` entry as
  an `attribute`, since upstream reads only the first of each; tested.
- [x] 1.3 Say in `docs/asciidoc-support.md`'s Roles section that an id,
  option or other attribute on a span is reported, not honoured. Verified by
  `typos` and the support inventory test
  (`cargo test -p adocpdf-cli --test support_inventory`).

## 2. Deep property run

- [x] 2.1 Run `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib
  properties::`. Any new counterexample is fixed under the same rule and its
  seed committed. Verified by the run passing; the outcome is recorded here.
  Outcome: all three properties pass at 50,000 cases, on two separate runs
  (about 60 s each). No new counterexample.

## 3. Gate

- [x] 3.1 Run `scripts/ci/gate.sh`; all jobs pass, coverage at or above 90%.
  Verified by its output.
  Outcome: all 18 jobs pass; 545 tests; line coverage 96.15%.

## Workflow follow-up

- Archive the change once merged.
