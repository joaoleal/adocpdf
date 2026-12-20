# Tasks

## 1. Baseline on 0.31.3

- [x] 1.1 Add to the characterisation corpus, on the unmodified tree, a
      formatted attribution in each spelling (a `--` line, a single-quoted and
      an unquoted value), an escaped reference and an anchor in an
      attribution line, and counters and footnotes in a list (the four rows of
      the open problem "Counted too often by the parser"). *Verified by:* the
      characterisation test passes on 0.31.3 with the new expected files.
      *Outcome:* added as `formatted-attributions` and `counters-in-lists`.

## 2. Build on 0.32.0

- [x] 2.1 Pin `asciidoc-parser = "=0.32.0"` and move `fuzz/Cargo.lock` to it.
      Migrate `crates/adocpdf-asciidoc` (design §1, §2): the renames, the
      `Document` lifetime, the warning fields, the `PlainTextRenderer`
      signatures and a `render_stem` override, and a wildcard arm on each
      `#[non_exhaustive]` enum that reports what it cannot name. Change no
      workaround yet. *Verified by:* `cargo test -p adocpdf-asciidoc -p
      adocpdf-cli` passes. The corpus is byte-identical except where an
      upstream fix changes it; each such difference is committed on its own
      with its reason, and any that moves away from Asciidoctor PDF is listed
      for the user rather than accepted.
      *Outcome:* two workarounds failed their tests at the pin and went with
      it, so 3.2 and 3.3 are done in this commit: `span_roles` reported a
      quoted role twice once upstream put it in `Styled::roles`, and the
      known-crash record's sample stopped being refused. The only corpus
      difference is `counters-in-lists`, which is the #1497 fix, explained in
      the same commit; keeping the commit green meant not splitting it out.
      `rpds` 1.2.1, `archery` 1.2.3 and `triomphe` 0.1.17 arrive with
      0.32.0, licensed `MIT`, `MIT` and `MIT OR Apache-2.0`.

## 3. Remove the workarounds 0.32.0 makes unnecessary

- [x] 3.1 Map a quote's attribution and citation title from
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
      *Outcome:* `PlainTextRenderer` could not be deleted: author names and
      addresses, and `:doctitle:`, still come only as rendered strings. The
      renderer tests stay, renamed to say so, and a new test reads each
      construct in an attribution against the same line as a paragraph. The
      corpus shows formatting kept, the escape literal and the anchor
      reported. Before the rebase onto the default look, emphasis in the
      italic attribution line set upright and was listed under "Not decided
      yet"; on main the line is upright and emphasis is italic, as in
      Asciidoctor PDF (design §9). Properties pass at 50,000
      cases in debug and release.
- [x] 3.2 Read inline roles from `Styled::roles` (design §5). *Verified by:*
      `a_role_is_read_however_the_author_spells_it` and the other role tests
      pass unchanged (`git diff` shows no change to them), and the roles
      corpus is byte-identical.
- [x] 3.3 Delete `[span_slice_debug_assertion]` from
      `fuzz/known-crashes.toml` and expect zero entries in `known_crashes.rs`.
      Rewrite `a_title_that_trips_a_debug_assertion_upstream_does_not_escape`
      to assert that each sample renders and reports the missing attribute at
      the reference's line and column. Update the doc comment on `contain`.
      *Verified by:* `cargo test -p adocpdf-asciidoc` in the debug profile
      and `cargo test -p adocpdf-asciidoc --release --test parser_refusal`.
- [x] 3.4 Add tests for counters in description-list terms and in
      an attached block's title, and footnotes in an attached block's title
      (design §7). *Verified by:* they pass on 0.32.0 and fail on 0.31.3
      (checked by temporarily reverting the pin, not committed).
      *Outcome:* written in `adocpdf-asciidoc/tests/item_contents.rs`, beside
      the other counter tests, against the real parser; the outline there is
      what reaches the page. On 0.31.3 they print 2 and 6, `T 2`, and `[2]`
      and `[3]`.
- [x] 3.5 Restate the reasons in `numbering.rs` and `watch_numbering` (design
      §4). *Verified by:* `tests/section_numbering.rs` passes unchanged.

- [x] 3.6 Keep the count in a block's attribute line, approved by the user
      as a difference on 2026-12-19 (design §7): add
      `a_counter_in_a_block_attribute_line_advances_once_for_the_block_and_its_text`
      in `tests/parser.rs`, asserting `Requirement 1`, then `Requirement 2`,
      with the ids `req-1` and `req-2`, and move the entry from the open
      problems to "Kept on purpose". *Verified by:* the test passes.

## 4. Docs

- [x] 4.1 Update `docs/asciidoctor-pdf-differences.md`: remove the open
      problems that are fixed (escaped reference in an attribution line,
      memory with many attributes), and reduce "Counted too often by the
      parser" to what is left. Update `docs/asciidoc-support.md` (the parser
      version, roles, the attribution paragraphs, section numbering, the
      abrupt-failure paragraph). *Verified by:* the gate's spelling job, and
      `grep -rn "0\.31\|1479\|1497\|1463" docs/` finds only history.

## 5. Integration

- [x] 5.1 Run `scripts/ci/gate.sh`. *Verified by:* all 18 jobs pass, with line
      coverage at or above 90%.
      *Outcome:* 18 of 18 jobs pass; line coverage 97.66%.
- [x] 5.2 Validate the change: `npx @fission-ai/openspec@2.4.1 validate
      upgrade-asciidoc-parser-0-32 --strict`. *Verified by:* it reports the
      change valid.

## 6. After the rebase onto main

- [x] 6.1 Rebase onto main (`e4d4a0e`, the default look). Re-record the two
      corpus documents of 1.1 on 0.31.3 with main's look, so each later
      commit shows only what the upgrade changes. *Verified by:* the corpus
      passes at each commit that touches it.
- [x] 6.2 Remove the attribute-entries limit (2,000 entries), which the user
      approved on 2026-12-19 (design §8), with its tests and docs. *Verified
      by:* `cargo test -p adocpdf-asciidoc -p adocpdf-adapters`, and the 21
      `--limit` names unchanged.
- [x] 6.3 Check the attribution and the counter in a block's attribute line
      on main's look. *Verified by:* the corpus and
      `a_counter_in_a_block_attribute_line_advances_once_for_the_block_and_its_text`.
- [x] 6.4 Run `scripts/ci/gate.sh`. *Verified by:* all 18 jobs pass.
      *Outcome:* 18 of 18 pass; line coverage 97.98%.

## 7. On to 0.33.0

- [x] 7.1 Pin `asciidoc-parser = "=0.33.0"` and move `fuzz/Cargo.lock` to
      it. Migrate `crates/adocpdf-asciidoc` (design §10). Change no
      workaround. *Verified by:* `cargo test -p adocpdf-asciidoc -p
      adocpdf-cli` passes, or each failure is traced to an upstream fix and
      handled by 7.2.
      *Outcome:* 23 errors, all fixed as design §10 says; no public enum
      gained a variant. Every test passed unchanged.
- [x] 7.2 Compare every corpus or test difference with Asciidoctor PDF
      2.3.24 on the same input. Commit one that moves to the reference on
      its own, with its reason; leave out one that would add or remove a
      difference and list it for the user. *Verified by:* the corpus passes;
      each changed expected file is named in its commit.
      *Outcome:* the corpus is byte-identical on 0.33.0.
- [x] 7.3 For each parsing fix in design §10 that the corpus does not
      exercise, run a sample through adocpdf on 0.32.0 and 0.33.0 and, where
      they differ, through Asciidoctor PDF. *Verified by:* the samples and
      the outcome are recorded here.
      *Outcome:* samples for each row of the table rendered alike on both,
      except CRLF: a listing's `\r\n` and a verse line's `\r` are gone
      from the markup. The pages are pixel-identical at 100 dpi, because
      the engine read `\r\n` as one line end, so nothing reaches the page
      and nothing is compared with the reference.
- [x] 7.4 Remove `without_blank_ends` only if a test shows 0.33.0 makes it
      redundant and fails on 0.32.0 without it. *Verified by:* that test.
      *Outcome:* `without_blank_ends` goes. Without it three tests fail
      on 0.32.0 (`code_has_no_blank_lines_at_its_ends`, and two where a
      mark leaves a line blank) and none on 0.33.0 (#1595); trailing
      spaces on a last line give the same markup either way. The reading
      was measured too: with it switched off, 70 tests fail on 0.32.0 and
      63 on 0.33.0. Two rules explain the seven. The closing delimiter the
      reading adds after a block left open seemed redundant on 0.33.0
      (#1602): without it five tests fail on 0.32.0 and none on 0.33.0.
      It was removed, and `every_word_is_set_once_or_reported_where_it_is`
      at 50,000 cases then found a block left open inside `ifndef` in an
      example block whose words were lost. The rule stays, and the
      counterexample is kept in `proptest-regressions/kept_words.txt`.
      Fencing a code paragraph (#1577) is still needed: without it four
      tests fail on 0.33.0.
- [x] 7.5 Update `docs/asciidoc-support.md` (the parser version) and
      `docs/asciidoctor-pdf-differences.md` for any difference that
      disappears. *Verified by:* `grep -rn "0\.32" docs/ README.md` finds
      only history.
      *Outcome:* no difference disappears, so the differences document is
      unchanged. #53's remaining difference stands (design §10).
- [x] 7.6 Run `scripts/ci/gate.sh` and `PROPTEST_CASES=50000 cargo test -p
      adocpdf-asciidoc --lib properties::`. *Verified by:* both pass.
      *Outcome:* 18 of 18 jobs pass; line coverage 98.00%. The properties
      pass at 50,000 cases, and `kept_words` at 50,000 three times. The
      first deep run found that `reserved_characters_create_no_structure`
      gave every reserved character the same stand-in, which turns two
      roles into one; it failed on 0.32.0 too, and now gives each its own.

- [x] 7.7 Trim the blank ends of every verbatim block again, after mapping
      and after the reading's marks, keeping a line that held an index term
      or an anchor (design §10, "The blank ends of a verbatim block,
      again"). Write the failing tests first: an indented literal paragraph
      with `{empty}` on its first and last lines, and a listing whose first
      line is `pass:[]`. Check against Asciidoctor PDF 2.3.24, by the height
      of the box, an empty attribute, `{counter2:x}`, an empty `+++…+++`
      and `pass:q[]`, `{sp}`, an inline anchor and `anchor:x[]`,
      `indexterm:[x]`, `indexterm2:[x]` and a footnote on an edge line, and
      add a test for each case settled. Make the emitter draw an empty last
      line at a line's height, for content that ends with one only. *Verified
      by:* those tests, the two
      already on the branch, the gate, and `PROPTEST_CASES=50000 cargo test
      -p adocpdf-asciidoc --lib properties::`.
      *Outcome:* 30 samples, each block between two paragraphs, draw a box
      of the same height as Asciidoctor PDF at 60 dpi. Two more cases
      surfaced and were matched: a line holding only `{nbsp}` stays, and
      an index term or an anchor on the last line keeps an empty line,
      which needed the emitter change. One thing seen and left: in an
      indented literal paragraph `{nbsp}` is set as the text `&#160;`,
      where the reference draws a no-break space; it is not about blank
      ends. 18 of 18 jobs pass; line coverage 97.34%. The properties pass
      at 50,000 cases.

- [x] 7.8 Find the line an index term or an anchor stands on without
      reading back over the text before it. 7.7 counted the line endings in
      everything written so far at each one, so a `[subs=+macros]` listing
      of many `[[a]]` or `(((t)))` lines took time quadratic in its length,
      and nothing in `cost` bounds either. Write a failing timing test
      first, through the public parser, then keep a count of line endings
      as text is gathered, committed and trimmed. *Verified by:* the timing
      test; a test and a property that the kept count agrees with a full
      recount through quotes, passthroughs, character references, hard
      breaks and trailing whitespace; the existing blank-ends tests
      unchanged; the gate, and `PROPTEST_CASES=50000 cargo test -p
      adocpdf-asciidoc --lib properties::`.
      *Outcome:* 20,000 lines of `[[a]]` took 10.6 s in a debug build;
      both listings now take 0.29 s together. The pending text keeps its
      own count, and the builder counts what it commits. The test-only
      recount agrees on the examples and at 50,000 cases. A hard break in
      verbatim text writes a line ending before the typed one, so the
      line after it is two on; that is how it was before, and was left.
      18 of 18 jobs pass; line coverage 98.01%.

- [x] 7.9 Draw a listing whose only line held an index term or an anchor
      as one line, not as an empty box (design §10, "A block of one empty
      line"). Its content is the empty string, as an empty listing's is,
      so the model carries whether the block holds a line at all, set by
      the parser when the trim keeps one, and the emitter's last-line
      rule reads it, in the fitted path too. Write the failing tests
      first: the parser reports one line for `(((term)))` and `[[x]]`
      alone and none for an empty listing; a listing holding only either
      takes a line's height, fitted or not, and an empty listing does not
      move. *Verified by:* those tests; box heights at 60 dpi against
      Asciidoctor PDF 2.3.24 for `(((term)))` alone, `[[x]]` alone,
      `(((a)))` and `(((b)))` on two lines, and an empty listing, and the
      same text from `pdftotext`; the corpus byte-identical; the gate,
      and `PROPTEST_CASES=50000 cargo test -p adocpdf-asciidoc --lib
      properties::`.
      *Outcome:* at 60 dpi the box is 33 px for `(((term)))` alone, for
      `[[x]]` alone and for `(((term)))` alone fitted, 45 px for two held
      lines and 23 px for an empty listing, the same as Asciidoctor PDF
      in each case, and `pdftotext` gives the same text. The corpus is
      unchanged. 18 of 18 jobs pass; line coverage 98.00%. The
      properties pass at 50,000 cases.

## Workflow follow-up

- Archive `settle-the-default-look-review` before this change: the
  `document-rendering` delta modifies and removes requirements it adds.

- Run the fuzz target on nightly when available:
  `cargo +nightly fuzz run parse_plan_emit -- -max_total_time=300
  -timeout=10`. Report anything found rather than recording it silently.
- The user decides whether to close #41, #42, #45, #53 and #55.
