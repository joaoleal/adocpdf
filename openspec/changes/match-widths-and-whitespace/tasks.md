## 1. The widths

- [ ] 1.1 Add `scripts/fonts/gem-fonts.sh`, `scripts/fonts/prawn-metrics.sh`
      and `scripts/fonts/rescale-like-prawn.py` (design D2, D4, D5). Write
      Prawn's metrics for every shipped Noto, emoji and M+ face to
      `crates/adocpdf-theme/reference/prawn-metrics/`. Regenerate the Noto
      and emoji faces at 16,000 units per em, and check that the M+ faces
      are left byte-identical. Measure:
      - the release binary before and after;
      - whether any line of the reference corpus moves vertically (D4).

      Verified by:
      - `every_advance_of_a_shipped_face_is_prawns`, failing first;
      - `every_pair_the_reference_kerns_is_kerned_as_prawn_kerns_it`;
      - `each_shipped_face_reaches_as_far_as_prawn_says`;
      - two runs of the scripts writing identical files;
      - a changed input being refused.
- [ ] 1.2 Build the stand-ins at 16,000 units per em in `cut-stand-ins.py`,
      with Liberation's inputs pinned by SHA-256 (design D5). Verified by the
      stand-in width tests held to exact widths rather than half a
      thousandth, and by `only_adobes_pairs_are_kerned` held exactly.
- [ ] 1.3 Keep both of Noto's kerning subtables, and test them (design D3).
      Measure the worst case per line of what rounding leaves, over the
      reference corpus, and record it in the design. Verified by:
      - `a_curly_apostrophe_before_s_is_kerned_by_the_fonts_amount`;
      - `a_vietnamese_pair_of_the_second_subtable_is_kerned`;
      - `a_line_the_reference_fills_to_within_half_a_point_is_one_line`,
        failing first;
      - the reference corpus.

      Line-end tests change only where a pair of a second subtable occurs,
      each with a comment pointing to the differences entry.

## 2. The text

- [ ] 2.1 Collapse whitespace in prose where the reference normalizes it, and
      keep it where it does not (design D9). Add a reference document of
      the cases. Verified by:
      - `runs_of_spaces_in_prose_are_set_as_one`;
      - `a_tab_in_prose_is_a_space_a_line_may_end_at`;
      - `no_break_spaces_are_not_collapsed`;
      - `verbatim_text_keeps_every_space`;
      - `an_attribution_keeps_its_spaces`;
      - the new reference document, each failing first where it can.
- [ ] 2.2 Write a soft hyphen in a run of its own (design D8). Verified by:
      - `a_soft_hyphen_inside_a_line_is_not_copied`;
      - `a_line_ending_at_a_soft_hyphen_copies_one`, each failing first;
      - the line-end tests unchanged;
      - the inline property tests at `PROPTEST_CASES=50000` if their
        generator changes.
- [ ] 2.3 Carry each place's width to the inline writer: list items at every
      level, boxes, admonitions and horizontal descriptions. Measure a word
      continued across formatting whole (design D7). Add a reference
      document of the places. Verified by:
      - `a_word_wider_than_a_list_item_is_divided_at_its_edge`;
      - `a_word_wider_than_an_admonitions_text_is_divided_at_its_edge`;
      - `a_word_continued_across_formatting_is_measured_whole`, each failing
        first;
      - the new reference document.

## 3. Records

- [ ] 3.1 Update `docs/asciidoctor-pdf-differences.md`:
      - remove the four undecided entries;
      - add the approved entries for split kerning tables and for a theme's
        own fonts, dated 2026-12-19;
      - add the rounding residual as undecided, with its measurement;
      - correct the counts.

      Update `LICENSING.md` and the `ABOUT-` files (design D10), `README.md`
      and the architecture model where they become untrue. Verified by every
      test the differences file cites existing.
- [ ] 3.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.
