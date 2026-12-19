## 1. Breaking

- [x] 1.1 Ask the engine for the greedy breaker (design D1). Replace
      `the_emitter_asks_for_optimal_line_breaking` and
      `optimal_breaking_actually_changes_where_the_lines_break` with these
      tests:
      - `the_emitter_asks_for_greedy_line_breaking`;
      - `greedy_breaking_actually_changes_where_the_lines_break`, the same
        paragraph set both ways;
      - `a_paragraph_is_filled_line_by_line_as_in_the_reference`, the "quick
        brown fox" paragraph, whose second line ends with `in a room with
        no`, justified and ragged-right.

      Add a reference document of paragraphs that the two breakers set
      differently, measured in the reference program, to the reference
      corpus. Update the characterisation expectations. Verified by those
      tests, and by `everything_on_the_page_is_where_the_reference_has_it`.

      Outcome: the page asks for `linebreaks: "simple"`. The fox paragraph
      no longer tells the breakers apart once the stand-in fonts are whole,
      so the test also sets a second paragraph, whose first line the
      optimal breaker ends a word early; it fails under that breaker.
      `filled-lines.adoc`, six paragraphs the breakers set differently and
      the fox, is in the reference corpus and matches. `long-text` is now
      compared whole and matches too.
- [x] 1.2 Match the reference's break opportunities (design D2). Set a corpus
      of URLs, paths, dashes, `?` and `!` between words, CJK text and a word
      longer than a line in both programs. Hold text together, or add a
      break, where they differ. Verified by that corpus added to the
      reference corpus with the reference's lines, and by a test for each
      scenario of "Lines are filled in turn, as the reference fills them".
      What cannot be matched is written under *Not decided yet* in
      `docs/asciidoctor-pdf-differences.md` with its example, and put to the
      user.

      Outcome: `breaks.rs` holds or opens each pair of characters where the
      engine and Prawn disagree, and divides a word wider than the page's
      text. The parser adapter keeps the U+200B the reference puts after a
      replaced `--` and `...` and inside a bare link's address. Verified by
      `line_ends.rs` (2,400 pairs, and a test for each scenario) and by
      `line-ends.adoc` in the reference corpus. Four differences remain,
      written under *Not decided yet* and put to the user.

## 2. Spacing

- [x] 2.1 Give every run of a paragraph the paragraph's deepest descent as its
      lower edge, and its own height less that, plus half the leading, as
      its upper edge (design D3, D4). One pass of layout; no markers, no
      second pass. Replace `larger_text_in_a_line_leaves_the_lines_evenly_apart`
      with these tests:
      - `a_line_with_larger_text_is_as_far_from_the_one_above_as_the_reference_puts_it`;
      - `larger_text_on_the_first_line_is_as_far_from_the_paragraph_above_as_the_reference_puts_it`;
      - `a_line_with_smaller_and_larger_text_is_as_far_from_the_one_above_as_the_reference_puts_it`;
      - `a_line_with_smaller_text_leaves_the_lines_evenly_apart`;
      - `inline_code_in_a_line_of_prose_leaves_every_baseline_where_the_reference_has_it`;
      - `a_paragraph_of_nothing_but_code_is_a_little_further_from_the_one_above_than_the_reference_puts_it`,
        0.95 pt within 0.02 pt, and the next paragraph as far from it as in
        the reference;
      - `the_paragraph_after_larger_text_starts_a_little_lower_than_the_reference_puts_it`,
        0.61 pt within 0.02 pt;
      - `a_paragraph_with_larger_text_on_its_last_line_starts_a_little_higher_than_the_reference_puts_it`,
        0.61 pt within 0.02 pt.

      Add the documents to the reference corpus, measured in the reference
      program. Measure the first-line and last-line differences under the
      base theme as well, and record them in the design (the default
      theme's are there). Verified by those tests, by a characterisation
      test that a paragraph of one face is byte-identical to before, and by
      the reference corpus.

      Outcome: `Inline::write` writes a paragraph once to learn its faces
      and, where they differ in reach, again with each run's edges. The
      eight tests are in `themed_text.rs`, with
      `base_theme_first_lines_are_as_far_down_as_the_specification_puts_them`
      for the base theme; `line-spacing.adoc` is in the reference corpus,
      and `text.adoc` is compared whole again. `stand-ins.adoc` is compared
      whole too: each bold Helvetica first line, which sits 0.40 points
      lower, is asserted to be 0.40 points further from the line above,
      within 0.02, its next line as far from it as in the reference, and
      everything below it on its page that much lower. A multi-line bold
      paragraph was added to show lines 2 and on gain nothing. The
      characterisation
      corpus is unchanged for every paragraph in one face.

## 3. Records

- [x] 3.1 Update `docs/asciidoctor-pdf-differences.md`:
      - remove "Lines are broken by looking at the whole paragraph", "Larger
        or smaller text in a line leaves the lines evenly apart" and "A line
        of nothing but code is as far from the next as any";
      - in the approved entry "The first and last lines of a paragraph that
        mixes faces", already added with this plan, add the base theme's
        measurements of 2.1 and replace its planned test names with the
        tests as written;
      - correct the counts at the top.

      Update `openspec/config.yaml`'s context: lines are broken as the
      reference breaks them, and pages by the engine's penalties. Verified by
      every test the file cites existing, and by
      `openspec validate --all --strict`.

      Outcome: the three entries are gone, the approved entry carries the
      base theme's measurements and the tests as written, and the four
      differences 1.2 left are the only ones not decided. Every one of the
      33 tests the file cites exists. The change and every other change
      validate; `openspec validate --all --strict` also fails five main
      specs, untouched here, on long requirements, as it did before.
- [x] 3.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.

      Outcome: the gate passed at the end of the branch, with all eighteen
      jobs green and 98.00% line coverage.
