## Why

The weekly `mutants` workflow has failed on every scheduled run since
2026-08-26, seventeen in a row. The last green run, 2026-08-19, predates
`inline.rs` joining the enforced files. Each log GitHub still keeps (from
2026-09-23 on) shows the same four inline-mapper mutants ending in TIMEOUT.
Until 2026-12-09 the same runs also reported 14 MISSED. The run of 2026-12-16,
after #43 and #44, reported 88 mutants: 81 caught, 3 unviable, 4 timeouts,
0 missed. It exited 3 on the timeouts alone.

The investigation found two problems, and fixing only the visible one would
not turn the job green.

**The four timeouts are real infinite loops, not slow tests.**
`Builder::finish` closes leftover frames with
`while self.stack.len() > 1 { close(..) }`, and `close` deliberately does
nothing when one frame is left. Each mutant breaks that loop:

- `> → ==` and `> → >=` make it `while len == 1` or `while len >= 1`. The stack
  always holds exactly one frame there, so `finish` spins on every input.
- `close → ()` and `close`'s `<= → >` leave every span unclosed, so the loop
  never gets down to one frame on any input that has a span.

The CI logs show small example tests such as
`a_hard_line_break_becomes_a_break_node` "running for over 60 seconds" when
the mutant is killed. Locally, with `PROPTEST_CASES=256` (baseline under a
second) and `--timeout 120`, all four still time out. So the 8,192-case
properties from #44 are not the cause, and neither is the timeout length. The
same four mutants also timed out before #43, at `decode_with` and `close` in
the old decoder.

**The "0 missed" of 2026-12-16 is false.** Run with a fixed proptest seed,
the same three files at the same commit give **21 MISSED** (plus the four
timeouts):

- `> → <` in `finish`, which is equivalent;
- the `gt`, `quot` and `apos` arms of `resolve_character_reference`;
- seventeen `PlainTextRenderer` methods.

In CI every one of those 21 was "caught" by the same failure:
`reserved_characters_survive` on the input `"[#\u{fdd0}]~©~"`. That input
fails on unmutated `main` too. The id shorthand takes the character, the id
is dropped without a report, and the property sees a reserved character lost
silently. Here is how one counterexample turned into 21 kills:

1. The property happened to meet the input while testing `> → <`, the first
   of the 21 in source order.
2. proptest wrote the shrunk input to `proptest-regressions/` inside
   cargo-mutants' build directory.
3. Every later mutant replayed it first and failed.

The workspace survey that same day reported `> → <` and several of the others
as MISSED, because it did not meet the input.

A permanently red check is worse than none. A green one built on a leaked
counterexample is worse still.

## What Changes

- **`Builder::finish` stops relying on `close` making progress.** It closes
  leftover frames a fixed number of times, one fewer than the depth it read on
  entry. Mapped output does not change: in the tree walk every `open` is
  paired with a `close`, so the loop never has work to do. On a prototype:
  - the three `>` mutants, including the equivalent `> → <`, are no longer
    generated;
  - `close → ()` and `<= → >` are CAUGHT in about 10 s, because content is
    lost instead of the loop spinning.
- **Each surviving mutant gets an example test that kills it**, in
  `inline.rs`'s own test module. The tests cover the five references XML
  defines, which a body maps to characters, and each `PlainTextRenderer`
  method, reached through a quote's attribution. A mutant shown to be
  equivalent is excluded instead, in `.cargo/mutants.toml`, with the argument
  written beside it. The `image_uri` and `icon_uri` overrides are the likely
  candidates: they exist to keep the parser's defaults off the disk and may
  never be called.
- **The mutants workflow fixes the proptest seed** (`PROPTEST_RNG_SEED`) in
  both jobs. The baseline and every mutant then generate the same inputs:
  - an input that fails on unmutated code fails the baseline, and the job
    stops loudly with exit 4 instead of crediting false kills;
  - a kill credited to a property can be reproduced the next week.
- **Enforcement stays as strict as it is.** A timeout still fails the job, and
  so does a survivor. There is no accept-exit-3 rule, no exclusion of the four
  looping mutants, and no timeout tuning.
- **The workflow's description of itself is corrected.** Its header says
  "Only two files are enforced" and its job is named
  `no survivors in the two enforced files`, but three files have been
  enforced since 2026-08-22. The header also records why a timeout fails the
  job and why the seed is fixed.
- **`AGENTS.md`'s pointer to `.cargo/mutants.toml` is made true.** The table
  "Where each rule is configured" names that file for exclusions, but it has
  never existed. The enforced scope lives in the workflow's `--file` flags, and
  no `exclude_re` or `#[mutants::skip]` exists anywhere. The row is rewritten
  to name the workflow for scope and seed. The file is named for exclusions
  only if this change creates it; otherwise the row says the first exclusion
  goes there.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

None. `skip_specs: true`, like `behavioural-testing` and
`tolerate-known-fuzz-crashes`, which set up and adjusted the scheduled
instruments on the same footing. This change alters what a CI job reports,
how one private function is written, and which tests exist. It does not
change what the renderer does: mapped output is identical on every input. No
requirement describes the mutants workflow, and making one up to satisfy
validation would be worse than declaring the change specless.

## Non-goals

- **Fixing the `"[#\u{fdd0}]~©~"` defect.** It breaks an existing
  `inline-formatting` claim and needs its own change with a spec delta. Until
  then it can also fail the gate's property run by chance. This change only
  stops it from masking survivors. It is recorded in design.md so the follow-up
  has the evidence.
- **Treating a timeout as caught.** It would turn the job green with a
  one-line edit, but cargo-mutants cannot tell a hang from a slow survivor.
  Rejected in design.md D2.
- **Excluding the four looping mutants.** That would take enforcement off the
  code that decides where a span ends. Rejected in D3.
- **The workspace survey's own timeouts**, such as the `refuse_input_*` guards
  in `parser.rs`. Those guards exist to prevent hangs, so removing one is
  expected to hang. The survey stays information only.
- **The gate.** Mutation testing is not one of its eighteen jobs and does not
  become one.

## Impact

**Layers.** `adocpdf-asciidoc` (frameworks ring) only:

- one private method, `Builder::finish`, in
  `crates/adocpdf-asciidoc/src/inline.rs`;
- new tests in the same file.

No dependency changes, so `architecture.toml` and the guard are unaffected.

**Boundaries.** `inline.rs` enforces "structure never travels in-band". This
change does not alter how any node is mapped, only how a frame left open would
be closed, and no input leaves one open today. The new tests assert on the
`PlainTextRenderer` boundary, the one read with no tree upstream. Determinism
is unaffected.

**CI and docs.**

- `.github/workflows/mutants.yml`: the seed, the header and the job name. The
  commands and file list are unchanged.
- `AGENTS.md`: one row.
- `.cargo/mutants.toml`: only if an equivalent mutant needs it.

The job's display name changes, but it is not a required status check:
`quality gate` is the only one.
