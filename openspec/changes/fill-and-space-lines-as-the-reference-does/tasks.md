## 1. Breaking

- [ ] 1.1 Ask the engine for the greedy breaker (design D1). Replace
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
- [ ] 1.2 Match the reference's break opportunities (design D2). Set a corpus
      of URLs, paths, dashes, `?` and `!` between words, CJK text and a word
      longer than a line in both programs. Hold text together, or add a
      break, where they differ. Verified by that corpus added to the
      reference corpus with the reference's lines, and by a test for each
      scenario of "Lines are filled in turn, as the reference fills them".
      What cannot be matched is written under *Not decided yet* in
      `docs/asciidoctor-pdf-differences.md` with its example, and put to the
      user.

## 2. Spacing

- [ ] 2.1 Give each run its own edges, against the paragraph's deepest descent
      (design D3, D4). Replace `larger_text_in_a_line_leaves_the_lines_evenly_apart`
      with these tests:
      - `a_line_with_larger_text_is_as_far_from_the_one_above_as_the_reference_puts_it`;
      - `a_line_with_smaller_text_leaves_the_lines_evenly_apart`;
      - `a_line_of_nothing_but_code_stands_where_the_reference_puts_it`.

      Add the documents to the reference corpus, measured in the reference
      program. Measure the first-line and last-line differences of design
      D3 for code, `big` and `small` under the default and base themes, and
      record them in the design. Verified by those tests, by a
      characterisation test that a paragraph of one face is byte-identical
      to before, and by the reference corpus.

## 3. Records

- [ ] 3.1 Update `docs/asciidoctor-pdf-differences.md`:
      - remove "Lines are broken by looking at the whole paragraph", "Larger
        or smaller text in a line leaves the lines evenly apart" and "A line
        of nothing but code is as far from the next as any";
      - add the first-line and last-line difference of design D3, with the
        measurements of 2.1 and the three remedies, under *Not decided yet*;
      - correct the count at the top.

      Update `openspec/config.yaml`'s context: lines are broken as the
      reference breaks them, and pages by the engine's penalties. Verified by
      every test the file cites existing, and by
      `openspec validate --all --strict`.
- [ ] 3.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.
