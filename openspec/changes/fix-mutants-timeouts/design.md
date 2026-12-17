## Context

See proposal.md for the failure and why it matters. Items 1 to 6 below were
observed on commit `a371390` (`origin/main`, 2026-12-16), and item 7 on
`01ccca8`, after #46. All used cargo-mutants
27.1.0 (MIT, already pinned in the workflow) and proptest 1.12.0 (MIT OR
Apache-2.0, already a dev-dependency). No new crate is involved.

**What the workflow does.** The `enforced` job runs `cargo mutants
--no-shuffle` over `markup.rs`, `inline.rs` and `sandbox.rs`, with no other
flags, and the step fails on any non-zero exit. The `survey` job runs the whole
workspace and swallows the exit status. Nothing configures cargo-mutants
anywhere else: there is no `.cargo/mutants.toml` in any commit
(`git log --all -- .cargo/mutants.toml` is empty), no `exclude_re`, and no
`#[mutants::skip]`. `behavioural-testing` D8 chose that file for exclusions,
but no exclusion was ever needed, so it was never created. `AGENTS.md` still
points at it.

**Exit codes** (mutants.rs, "Exit codes"): 2 means a mutant was missed, 3
means "Some tests timed out: possibly the mutations caused an infinite loop,
or the timeout is too low", and 4 means the baseline failed. The page does not
say which code wins when a run has both missed and timed-out mutants; item 7's
run had both and exited 3. The
test timeout is auto-set to five times the baseline test time, with a
20-second minimum. In CI that came to 67 s (baseline 13 s); locally it was
54 s or 63 s.

**Evidence, in order of discovery.**

1. CI history. `gh run list --workflow mutants.yml` lists eighteen scheduled
   runs. The only success is 2026-08-19, before #2 added `inline.rs` to the
   enforced list on 2026-08-22. The seventeen since are failures. Job logs
   before 2026-09-23 have expired (HTTP 410). Every log still kept shows the
   same four TIMEOUT lines:
   - at `decode_with` and `close` before #43;
   - at `Builder::finish:354` and `close:415` after it.

   The 14 MISSED lines appear up to 2026-12-09.
2. What hangs. In the 2026-12-16 artifact (`mutants-enforced`,
   `log/…line_354_col_32.log`), the tests still running at 60 s were example
   tests such as `a_hard_line_break_becomes_a_break_node` and
   `a_bare_role_list_is_several_roles`, not the property tests.
3. The case count is not the cause. Running
   `PROPTEST_CASES=256 cargo mutants --no-shuffle --file crates/adocpdf-asciidoc/src/inline.rs --re 'Builder::finish|in close$|replace close with' --timeout 120`
   gave a 0 s baseline test and still timed out all four mutants at 120 s
   (8 min 10 s wall). At the default 8,192 cases the suite takes 10.0 s, and
   at 256 cases 0.35 s (`cargo test -p adocpdf-asciidoc --lib`).
4. Why it hangs. Every `Builder::open` is paired with a `Builder::close`
   (`styled`, `unsupported_text`, `unsupported_nodes`), so `finish` always
   sees exactly one frame. `close` returns early at one frame. A loop
   conditioned on depth, calling a step that may not reduce depth, is the
   whole defect.
5. The false "0 missed". In the 2026-12-16 enforced artifact, 21 "caught"
   logs have `reserved_characters_survive` as their only failing test, each
   with the minimal input `"[#\u{fdd0}]~©~"`. The first is `> → <` in
   `finish`; the rest are every later mutant in source order that nothing
   else kills. A probe on unmutated `a371390` maps
   `Lead [#\u{fdd0}]~©~ end.` to `Lead `, `Subscript[©]`, ` end.` and reports
   nothing, so U+FDD0 vanishes unreported and the property fails without any
   mutant. (#46 fixed this; see item 7.) A local run of the three files with `PROPTEST_RNG_SEED=1` and
   `-j 6` completed 87 of 88 mutants before `/tmp` hit its quota. It
   reported exactly those 21 as MISSED, plus the four timeouts.
6. The fix, prototyped. Replacing the `while` with a bounded `for` in a
   scratch copy, then running `cargo mutants -j 4` on `inline.rs`, took
   3 min 47 s for 71 mutants, with 0 timeouts:
   - the three `>` mutants were no longer generated;
   - both `close` mutants were CAUGHT in 10.3 s and 10.6 s, failing tests
     such as `an_unsupported_construct_is_named_and_its_text_kept`.
7. After #46. The same source now reports `id "\u{fdd0}"`, held by
   `a_once_reserved_character_in_an_id_is_reported_with_it`, and the CI
   counterexample is committed to `proptest-regressions/`. The three files now
   yield 96 mutants. A run of the unmodified code with `PROPTEST_RNG_SEED=1`
   gave 66 caught, 22 missed, 4 timeouts and 4 unviable. Those are the same
   21 survivors and four timeouts at new line numbers, plus one new survivor:
   the guard in `span_other_attributes` that says which entry is the first.
8. The result. The enforced job's exact command with `PROPTEST_RNG_SEED=1`:
   93 mutants in 14 min 34 s, 89 caught, 4 unviable, 0 missed, 0 timeouts,
   exit 0. In the log audit, every one of the 89 fails at least one example
   test. No mutant is killed by a property alone, so no leaked counterexample
   can be hiding a survivor.

## Goals / Non-Goals

**Goals:**

- No enforced mutant can hang, so a timeout once again means something new.
- The enforced job's verdict is reproducible: the same commit gives the same
  caught and missed sets, and no kill depends on what an earlier mutant left
  behind.
- Every survivor in the three enforced files is either killed by a test that
  describes behaviour or excluded with a written argument that it is
  equivalent.

**Non-Goals:**

- Raising the mutation score anywhere outside the three enforced files.
- Changing what the renderer produces for any input.

## Decisions

### D1 — `finish` closes a counted number of frames, not "until one is left"

`finish` reads the stack depth once and calls `close` that many times minus
one, for example `for _ in 1..self.stack.len()`. The defensive intent is kept:
an unbalanced stack, if one were ever possible, would still have its content
folded into the bottom frame rather than dropped. But the loop can no longer
outlive a `close` that fails to make progress.

Why this kills the mutants rather than moving them:

- cargo-mutants generates no mutant for a range bound written this way. The
  prototype's `--list` shows the three `>` mutants gone and nothing new in
  `finish`.
- A `close` that does nothing now leaves its frames unfolded. `finish` then
  takes only the innermost frame's nodes, so the text before the first span is
  missing. Thirty-odd existing example tests notice in seconds.

Alternatives considered:

- **Make `close` report progress and loop `while close(..)`.** This moves the
  hazard instead of removing it: cargo-mutants would generate
  `replace close -> bool with true`, which hangs again.
- **Delete the loop.** The invariant that makes it dead code (every `open` has
  a `close`) holds by inspection, not by construction. Deleting the defence
  makes a future unpaired `open` drop text silently rather than keep it.
- **Restructure so balance holds by construction**, for example a
  `framed(frame, |builder| …)` helper. Sound, but it is a refactor of the
  mapper's shape to fix a CI symptom. The counted loop is a one-line change
  with the same effect on mutants.

### D2 — A timeout keeps failing the job

The cheapest green is to accept exit 3 in the enforced step. That is rejected,
and the rejection is the point of this design. cargo-mutants cannot
distinguish "the mutant made the code loop", which is effectively caught, from
"the mutant made the code slow and the tests would have passed", which is a
survivor. Accepting exit 3 would credit both as caught. It also cannot be
scoped: the step does not see which mutant timed out, only the code. A hang
under mutation is better fixed in the code, as D1 does, so that the mutant
fails an assertion.

The header comment in `mutants.yml` gains one sentence saying so, so the next
timeout is not "fixed" by accepting exit 3.

### D3 — The four looping mutants are not excluded

An `exclude_re` for `Builder::finish` or `close` would turn the job green, and
it would also stop checking the function that decides where a styled span ends.
That is the reason `inline.rs` is enforced at all. Exclusion is for equivalent
mutants (D5), and none of these four is equivalent: each one changes the
output, by not terminating.

### D4 — No timeout tuning and no lower case count for mutants

`--timeout`, `--timeout-multiplier` and `--minimum-test-timeout` only change
how long cargo-mutants waits before declaring a hang. Evidence item 3 shows
the hang outlasting 120 s with a sub-second suite, so no setting makes these
mutants finish. Setting `PROPTEST_CASES` low in the workflow would shorten
the run (about 10 s a mutant against 0.35 s), but it is not needed for this
fix. It would also weaken the property-based kills the enforced files rely
on. The run time today, about 18 minutes for 88 mutants, sits well inside the
job's 60-minute limit.

### D5 — Survivors are killed by example tests, and only proven-equivalent ones are excluded

With the masking gone, the enforced set has 22 survivors. `> → <` disappears
with D1. Each of the other 21 is handled the same way, in `inline.rs`'s own
`tests` module:

- **Character references.** One test maps `&amp; &lt; &gt; &quot; &apos;` in
  body text and asserts the five characters. Today only `&lt;` is asserted.
- **The first entry of a span's attribute list.** `["q",y]#z#` must report
  `y`: only the quoted entry is a role.
- **`PlainTextRenderer`, through an attribution.** One table-driven test reads
  a quote attribution holding each construct and asserts the exact text a
  reader sees: a replacement, a line break, an image, an icon, a link, an
  anchor, a cross-reference, an index term, a button, a keyboard shortcut, a
  menu and a footnote.
- **Callouts.** The normal substitutions an attribution gets do not include
  callouts, so that test renders a listing block instead.
- **`image_uri` and `icon_uri`.** The proposal expected these to be equivalent,
  because the parser calls them only from defaults that `PlainTextRenderer`
  overrides. They are not: both are public methods with a contract, that the
  target comes back as written and nothing is read. The test uses a small
  renderer that asks them during a real parse, with `data-uri`, `imagesdir`,
  `iconsdir` and a counting file handler all set up to expose the inherited
  behaviour.

So nothing is excluded, and `.cargo/mutants.toml` is still not created. If an
equivalent mutant ever appears, it goes there as an anchored `exclude_re` with
its proof, as `behavioural-testing` D8 decided.

Test names describe behaviour, per `AGENTS.md`, not the mutant they kill.

Rejected: **a property over attributions.** It would kill these mutants only
probabilistically, which is the failure mode this change exists to remove.

### D6 — The mutants workflow fixes the proptest seed

Both jobs set `PROPTEST_RNG_SEED` (proptest 1.12.0 reads it in
`test_runner/config.rs`; the value is a `u64`). proptest's generators do not
depend on the code under test, so the baseline and every mutant then see the
same generated inputs. Two things follow:

- **A defect in unmutated code fails the baseline**, and cargo-mutants stops
  with exit 4, a loud and specific failure. It is not discovered by chance
  partway through and credited as kills.
- **Kills credited to a property are reproducible.** On 2026-12-16 the
  enforced job and the survey disagreed about the same mutants on the same
  commit, purely by luck.

The cost: the weekly job no longer explores fresh inputs. That is not its
job. Exploration belongs to the gate's random-seed run and to the deep
`PROPTEST_CASES=50000` run that `AGENTS.md` requires before a property
merges.

Rejected: **`PROPTEST_DISABLE_FAILURE_PERSISTENCE`.** It also stops proptest
reading the committed `proptest-regressions/` files, so mutants killed today
by a recorded counterexample would start surviving, and each counterexample
was recorded because it was hard to find.

Residual, recorded rather than solved: a mutant's failing input is shrunk,
and the shrunk input is persisted in the build directory and replayed by
later mutants. If that shrunk input also failed on unmutated code, it would
mask survivors as before. The fixed seed makes this much rarer, because the
baseline has passed every *generated* input. It does not make it impossible,
because shrunk inputs are new. See Risks.

### D7 — The documentation says what is true

- `mutants.yml`: the header's "Only two files are enforced" becomes three, and
  the job is renamed `no survivors in the three enforced files`. The header
  records D2 (timeouts fail the job) and D6 (the seed is fixed, and why).
- `AGENTS.md`, the "Where each rule is configured" table: a row for the
  enforced scope and seed pointing at `.github/workflows/mutants.yml`, and a
  row saying there are no exclusions and that the first goes in
  `.cargo/mutants.toml` with a proof.

### Dependency direction and boundaries

Nothing new crosses a crate boundary, so `architecture.toml` and the guard see
no change. `inline.rs` is on the "structure never travels in-band" boundary.
D1 changes only how a frame left open is closed, which no input produces
today. D5 adds tests and no production path. Neither touches the injection
boundary in `markup.rs`, the sandbox, or determinism.

## Risks / Trade-offs

- [A shrunk counterexample from one mutant reveals a real defect and masks
  later survivors, as before.] → The fixed seed removes the generated-input
  case. For the shrunk-input case, every caught mutant's log names its failing
  tests. Implementation task 4.2 checks the final run's logs for one minimal
  input recurring across unrelated mutants. That check is a one-time manual
  audit, not a new job ("Do not write a checker").
- [The seed generates an input that exposes a defect in unmutated code, so the
  baseline fails every week until it is fixed.] → That is what D6 is for. Fix
  the defect; do not pick another seed to dodge it.
- [The prototype measured `inline.rs` alone.] → Implementation task 4.1 runs
  all three files, as CI does, and must report 0 missed and 0 timeouts.

## Migration Plan

None. Run the workflow on the branch with `workflow_dispatch` before merging,
and merge after a green dispatch. Rollback is reverting the commit.
