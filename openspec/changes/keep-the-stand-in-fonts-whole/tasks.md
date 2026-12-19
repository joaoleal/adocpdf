## 1. The fonts

- [ ] 1.1 Change `scripts/fonts/cut-stand-ins.py` to keep every glyph and
      every layout feature but Liberation's kerning (design D1, D2, D3).
      Regenerate the twelve faces and `reference/stand-in-widths.txt`. Measure
      the release binary before and after, and record the growth in the
      design (D4). Verified by:
      - `each_character_is_exactly_as_wide_as_adobe_says`, by shaping;
      - `only_adobes_pairs_are_kerned`;
      - the `stand-ins` document of the reference corpus;
      - two runs of the script writing identical files.
- [ ] 1.2 Add the test that Greek and Cyrillic in Helvetica come from the
      stand-in (design D6). Verified by that test.
- [ ] 1.3 Put the stand-ins behind `stand-in-fonts`, on for the command line,
      and report Helvetica, Times-Roman and Courier without it (design D4).
      Verified by `the_base_theme_without_the_stand_ins_is_reported` in the
      gate's feature-combination job, and by the WASM build.

## 2. Records

- [ ] 2.1 Rewrite the preamble of `LICENSE-stand-ins` and the stand-ins' part
      of `LICENSING.md` (design D5). Update
      `docs/asciidoctor-pdf-differences.md`:
      - "Helvetica, Times and Courier are embedded stand-ins", approved
        2026-12-19. The reference names the fonts without embedding them and
        prints `¬` for any character outside Windows-1252, Greek and
        Cyrillic included. Ours embeds whole Liberation fonts with Adobe's
        numbers, and prints the characters themselves.
      - The Helvetica part of "Characters a typeface lacks are printed".
      - A build without the stand-ins, under *Not decided yet*, with the
        size measured in 1.1.

      Verified by every test the entries cite existing.
- [ ] 2.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.
