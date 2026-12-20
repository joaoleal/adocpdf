## 1. The widths

- [x] 1.1 Add `scripts/fonts/gem-fonts.sh`, `scripts/fonts/prawn-metrics.sh`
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

      Outcome:
      - The three scripts and the helper `prawn_grid.py` are in
        `scripts/fonts/`.
      - Prawn's metrics take 1 MB of text, and the pairs Prawn does not
        read take 0.4 MB.
      - The tests are in `crates/adocpdf-cli/tests/shipped_fonts.rs`. The
        advance and reach tests failed against the original files, the
        emoji's advances and M+'s ascender among them.
      - The kerning tests pass on both, as they should: the originals hold
        those numbers too.
      - M+ needed its `hhea` made to say what its OS/2 says (design D2, D4).
      - No line of the corpus moved vertically.
      - Two runs write identical files, and an input one byte longer stops
        the script, naming the SHA-256 it found.
      - The release binary grew by 702,208 bytes, from 53,466,768 to
        54,168,976. Noto and emoji files grow about 17% at the finer grid,
        and the stand-ins likewise.
- [x] 1.2 Build the stand-ins at 16,000 units per em in `cut-stand-ins.py`,
      with Liberation's inputs pinned by SHA-256 (design D5). Verified by the
      stand-in width tests held to exact widths rather than half a
      thousandth, and by `only_adobes_pairs_are_kerned` held exactly.

      Outcome:
      - The exact tests failed against the old stand-ins. For example, `!`
        in Helvetica was 277.83 thousandths for Adobe's 278.
      - They pass now.
      - Liberation Sans Bold and Bold Italic are drawn at 1,000 units per
        em, because one of their anchors does not fit 16,000 (design D2).
        The script names them when it runs.
- [x] 1.3 Keep both of Noto's kerning subtables, and test them (design D3).
      Measure the worst case per line of what rounding leaves, over the
      reference corpus, and record it in the design. Verified by:
      - `a_curly_apostrophe_before_s_is_kerned_by_the_fonts_amount`;
      - `a_vietnamese_pair_of_the_second_subtable_is_kerned`;
      - `a_line_the_reference_fills_to_within_half_a_point_is_one_line`,
        failing first;
      - the reference corpus.

      Line-end tests change only where a pair of a second subtable occurs,
      each with a comment pointing to the differences entry.

      Outcome:
      - The pair tests measure a pair whole, since the shaper splits a
        legacy pair's kerning between its glyphs.
      - The half-point paragraph failed against the original fonts and is
        one line now.
      - No line-end test changed.
      - One run of the reference corpus holds a second-subtable pair: the
        title `A Page of the Document’s Own`. The reference comparison holds
        it to exactly 1.345 points narrower about its middle (`KERNED` in
        `reference.rs`), and fails if the run is missing.
      - The worst residual per line is in design D3.

## 2. The text

- [x] 2.1 Collapse whitespace in prose where the reference normalizes it, and
      keep it where it does not (design D9). Add a reference document of
      the cases. Verified by:
      - `runs_of_spaces_in_prose_are_set_as_one`;
      - `a_tab_in_prose_is_a_space_a_line_may_end_at`;
      - `no_break_spaces_are_not_collapsed`;
      - `verbatim_text_keeps_every_space`;
      - `an_attribution_keeps_its_spaces`;
      - the new reference document, each failing first where it can.

      Outcome:
      - `Inline` collapses each text node, unless it is made `as_written`.
        The quotation's attribution and citation, the revision line, and
        contents and outline entries are written as they are.
      - Alt text and the audio and video labels are not emitted as text
        today, so nothing is to keep there.
      - `whitespace.adoc` is in the reference corpus and is compared
        whole.
      - `whitespace.rs` holds the named tests and two more:
        `spaces_on_either_side_of_formatting_are_each_kept_once` and
        `inline_code_is_collapsed_too`.
      - Five of the cli tests failed with collapsing off. The no-break
        space and verbatim tests passed either way, as they guard what
        must not change.
      - The characterisation corpus showed that a hidden index term divided
        the text in two, where the reference has one run (design D9). The
        adapter now leaves it whole. `index-terms.expected` was replaced by
        hand: `" and a " + " here."` became `" and a here."`.
      - The comparison reads a no-break space as a space on both sides, as
        it already did for the reference's side. That ours keeps one is
        `no_break_spaces_are_not_collapsed`.
      - The asciidoc inline property tests pass at
        `PROPTEST_CASES=50000`.
- [x] 2.2 Write a soft hyphen in a run of its own (design D8). Verified by:
      - `a_soft_hyphen_inside_a_line_is_not_copied`;
      - `a_line_ending_at_a_soft_hyphen_copies_one`, each failing first;
      - the line-end tests unchanged;
      - the inline property tests at `PROPTEST_CASES=50000` if their
        generator changes.

      Outcome:
      - Both tests failed first. Inside a line, the copied text had a U+00AD
        at every soft hyphen. At a line's end it had two.
      - Both pass now: one U+00AD at the line's end, and none elsewhere.
      - The unit test in `breaks.rs` that said a soft hyphen stays in its
        text now says it is written apart, with no break added or held.
      - No line-end test changed, and no generator did.
      - The undecided entry is removed. Its no-break-space half was wrong:
        both programs copy U+00A0.
- [x] 2.3 Carry each place's width to the inline writer: list items at every
      level, boxes, admonitions and horizontal descriptions. Measure a word
      continued across formatting whole (design D7). Add a reference
      document of the places. Verified by:
      - `a_word_wider_than_a_list_item_is_divided_at_its_edge`;
      - `a_word_wider_than_an_admonitions_text_is_divided_at_its_edge`;
      - `a_word_continued_across_formatting_is_measured_whole`, each failing
        first;
      - the new reference document.

      Outcome, 2026-12-19:
      - The three tests, and three more for a nested list, a box and a
        horizontal description, all failed first and pass now.
      - The reference document `wide-words` matches the reference
        everywhere: a list item and one in a nested list, an admonition,
        an example, a sidebar, a quotation, a horizontal description, and a
        word across bold.
      - The spaces before a wide word that begins a run of formatting are
        now dropped with the line they end. Before, they stayed and the
        justified line was set wrong.
      - The test of twelve admonitions inside one another now holds one
        word. Its innermost place is narrower than "The innermost.", which
        is now divided as the reference divides it, and the space between
        the two words ended a line.
      - The term column is not written as a number. The emitter estimates
        it from the advances of the terms' letters, to judge the
        description's width; the engine still measures it for the layout.
        The two differ by kerning and by formatting inside a term. That
        matters only for a word within that much of the description's edge.

## 3. Records

- [x] 3.1 Update `docs/asciidoctor-pdf-differences.md`:
      - remove the four undecided entries;
      - add the approved entries for split kerning tables and for a theme's
        own fonts, dated 2026-12-19;
      - add the rounding residual as undecided, with its measurement;
      - correct the counts.

      Update `LICENSING.md` and the `ABOUT-` files (design D10), `README.md`
      and the architecture model where they become untrue. Verified by every
      test the differences file cites existing.

      Outcome, 2026-12-19:
      - One entry is left undecided, the kerning residual. The count says
        so.
      - Every test the differences file cites exists.
      - `README.md` says how lines end, how whitespace is set and how a word
        wider than its place is divided.
      - The architecture model is still true. No crate, port, adapter or CI
        step changed. The font scripts are run by hand, as the reference
        scripts are.
- [x] 3.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.

      Outcome, 2026-12-19: all eighteen jobs passed. Line coverage is
      98.02%, regions 97.40%, functions 97.41%.

## 4. Decided after the gate

The user decided these on 2026-12-19 (design D11).

- [x] 4.1 Record the kerning residual as approved, with its measurement:
      worst 0.0014 pt a line in Pro Git, 0.0008 pt in the corpus. "Not
      decided yet" becomes empty. Verified by the differences file.
- [x] 4.2 Ship the SIL OFL 1.1 text for the Noto and Noto Emoji files
      beside their Apache-2.0 text, covering both readings of their
      licence, and list it wherever licences are listed. Verified by a
      test that every licence text `LICENSING.md` names exists, and that
      the Noto files have both.

      Outcome, 2026-12-19: `LICENSE-noto-ofl` holds the OFL 1.1 text and
      the files' copyright notices. `crates/adocpdf-cli/tests/licences.rs`
      failed without it and passes with it. No test or packaging step
      covered the licence files before; nothing packages a release yet,
      and `LICENSING.md`'s list for releases names the new file.
- [x] 4.3 Rewrite `blocks_nested_beyond_what_can_be_boxed_still_have_their_text`
      to nest blocks a document could hold: examples, sidebars, quotations
      and lists, deep enough to pass what can be boxed. Its innermost text
      fits its line. Verified by the assertion holding on whole lines of
      the page, and by the nesting passing the boxing budget.
- [x] 4.4 Record as approved that ours keeps an admonition's label column
      for the outer three admonitions only, and pin it at depth four.
      Verified by a test that the fourth admonition's label is above its
      text, and the third's beside its text.

      Outcome, 2026-12-19:
      - The nested test now holds an example, a sidebar, a list, a
        quotation, an example, a sidebar, a note and a quotation. Five of
        the eight are boxed. Each level's text and "Innermost." are whole
        lines of the page. Asciidoctor PDF renders the same document.
      - The old fixture never fitted: "innermost." is 54.5 pt, and the
        place it was in is 48.74 pt. It passed only because `Page::text`
        joins runs with nothing between them.
      - The depth-four test pins the label column of the outer three
        admonitions and the label above the fourth's text.
- [x] 4.5 Run the gate. Verified by `scripts/ci/gate.sh` passing.

      Outcome, 2026-12-19: all eighteen jobs passed. Line coverage is
      98.01%, regions 97.39%, functions 97.41%.

## 5. Found in the third review

- [x] 5.1 Divide a first word wider than its line between grapheme
      clusters, not between code points, with Typst's `Str::clusters()`,
      so no character is cut in two. No new dependency. Asciidoctor PDF
      2.3.24 divides by code point (Prawn's `wrap_by_char`), and can cut
      inside a family emoji or `कि`; the user approved the difference on
      2026-12-20. Verified by tests, failing first, of `e` with U+0301, a
      family emoji, a flag and `कि`.
- [x] 5.2 Record the difference, and add to the open problems that a
      character no typeface has counts as no width, so a word of them
      runs past the margin.
- [x] 5.3 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed on 2026-12-20, at 97.41% line coverage.

## 6. Characters no typeface has

- [x] 6.1 Measure each grapheme cluster as the engine draws it: in the
      first of the text's family, the theme's fallbacks and the last
      resort to have all of it, and otherwise as one box, the .notdef of
      the text's face, for each of its code points, as Typst's
      `shape_tofus` draws it. Today a character the face lacks counts as
      no width (`fonts.rs` lines 238 and 243), so a word of them is never
      divided and runs past the margin. Verified by tests, failing first:
      a word of family emoji and a word of Devanagari, under the default
      theme, are divided inside the margin; a word of emoji under
      `default-with-font-fallbacks` is too.
      Outcome, 2026-12-20: both programs draw .notdef boxes half an em
      wide. They agree on one emoji, a flag and `कि`. For a family emoji
      the reference draws three boxes and ours five, because the engine
      boxes the joiners too; that is put to the user.
- [x] 6.2 Remove the open problem from the differences file.
- [x] 6.3 Record as approved, dated 2026-12-20, that a family emoji no
      font has is five boxes where the reference draws three.
- [x] 6.4 Divide a word too wide for its line in an ordinary paragraph
      between grapheme clusters too, with `Str::clusters()`, and remove
      the hand-written list of joining characters from `breaks.rs`. See
      design D12. Verified by tests, failing first: a paragraph of 200
      `कि`, and one of Thai, end every line between two characters.
      Extend the approved entry for the first line to paragraphs.
      Outcome, 2026-12-20: the Thai test failed first, the line beginning
      with U+0E34; the Devanagari one passed by where the line happened to
      end. Asciidoctor PDF's paragraph of 200 `कि` begins its second line
      with U+093F, and of Thai with U+0E34. The list in `breaks.rs` gives
      way to the clusters in both places it was used: where a wide word
      is cut, and where the engine may end a line.
- [x] 6.5 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed on 2026-12-20, at 97.36% line coverage.

## 7. Found in the fifth review

- [x] 7.1 Let a run's first character continue the character the run
      before it ended in: a combining mark or a skin tone after a change
      of formatting, as in `*xxe*\u{301}` or `*👍*🏽`. The list the clusters
      replaced looked across runs; the clusters did not. Verified by a
      test, failing first.
- [x] 7.2 Count every Default_Ignorable_Code_Point at no width, whether
      the font has it or not, as the engine hides them, with Typst's own
      `typst::text::is_default_ignorable`. Verified by tests, failing
      first, of `a` with U+E0100 and with U+034F.
- [x] 7.3 Measure text whose family has no face in the style asked for in
      the family's nearest face, as Typst's `FontBook::select` does, and
      not in the last resort. Verified by a test, failing first.
- [x] 7.4 Measure a character the font lacks a part of in its composed
      form, in the same font, before the next: the engine composes `e`
      and U+0301 into the `é` of M+ 1mn, which has no U+0301. Verified by
      a test, failing first.
      Outcome, 2026-12-20: inline code `xe\u{301}x` is drawn in M+ 1mn
      alone, the shaper having composed `é`; measured apart, the mark
      went to the last resort. The shipped families have a face in every
      style, so the test of 7.3 uses a catalog of one regular face.
- [x] 7.5 Measure the first word of a first line with a letter case of
      its own in that case, so a word too wide only in capitals is
      divided. Approved by the user on 2026-12-20: Asciidoctor PDF writes
      a broken page here, `Tw Inf`, and shows nothing past the title.
      Verified by a test, failing first.
      Outcome, 2026-12-20: a first word alone was already divided, by the
      breaks every run of text gets, so its test passed before the fix and
      is kept as a pin. What failed was a later word too wide only in
      capitals: the line was not ended before it, and the word ran on in
      small letters after `SHORT`. Asciidoctor PDF writes `Inf Tw` there
      too. The words are now measured in the first line's case, and the
      line ends before such a word even where every word before it fits.
- [x] 7.6 Capitalize a divided first word once, as a whole, across its
      pieces, and not each piece. Approved with 7.5. Verified by a test,
      failing first.
      Outcome, 2026-12-20: every piece after the first is written as
      inside a word, so only the first letter is a capital.
- [x] 7.7 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed on 2026-12-20, at 98.03% line coverage,
      regions 97.41%, functions 97.38%.
