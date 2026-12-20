## 1. The fonts

- [x] 1.1 Change `scripts/fonts/cut-stand-ins.py` to keep every glyph and
      every layout feature but Liberation's kerning (design D1, D2, D3).
      Regenerate the twelve faces and `reference/stand-in-widths.txt`. Measure
      the release binary before and after, and record the growth in the
      design (D4). Verified by:
      - `each_character_is_exactly_as_wide_as_adobe_says`, by shaping;
      - `only_adobes_pairs_are_kerned`;
      - the `stand-ins` document of the reference corpus;
      - two runs of the script writing identical files.

      Outcome: the faces have 2,305 to 2,327 characters each, against 218.
      The release binary grew by 2,072,792 bytes, from 51,278,992 to
      53,351,784: the twelve faces are 2.28 MB without hinting. The width
      test by shaping is `each_character_is_as_wide_as_adobe_says_once_shaped`,
      beside the one that reads the font; every character of Windows-1252
      shapes to Adobe's width in every face, so the fallback of D2 was not
      needed. feaLib could not add Adobe's `kern` to the existing GPOS, so the
      script builds it alone and moves its lookups in. The `stand-ins`
      document of the reference corpus is unchanged.
- [x] 1.2 Add the test that Greek and Cyrillic in Helvetica come from the
      stand-in (design D6). Verified by that test.

      Outcome: `greek_and_cyrillic_in_helvetica_are_set_in_its_stand_in`
      failed against the cut fonts, naming DejaVu Sans, and passes.
- [x] 1.3 Put the stand-ins behind `stand-in-fonts`, on for the command line,
      and report Helvetica, Times-Roman and Courier without it (design D4).
      Verified by `the_base_theme_without_the_stand_ins_is_reported` in the
      gate's feature-combination job, and by the WASM build.

      Outcome: the gate's feature-combination job only checks, and the
      workspace's tests always build the crate with the feature, which the
      command line turns on. So what the build ships is handed to the loader
      as a function, and the tests of the build without the feature run in
      every build: `the_base_theme_without_the_stand_ins_is_reported` among
      them. A stand-in no theme names is left out of the catalog in every
      build, so that a build with the faces and one handed them give the
      engine the same fonts.
- [x] 1.4 Accept the stand-in faces handed in with the request, in a build
      without `stand-in-fonts` (design D7). Verified, in that build, by a
      test for each scenario of "A build without the stand-ins takes them
      from its host": a face handed in is used and nothing is reported;
      none handed in, bytes that are not a font, a face past
      `font-file-size` and faces past `font-total-size` are each reported
      and the default theme's fonts used; a build with the feature ignores
      them; the same files in either order give byte-identical PDFs,
      identical to a build with the feature.

      Outcome: `SuppliedFonts` in `adocpdf-domain`, carried by
      `RenderRequest` and `ThemeRequest`; tests in `adocpdf-theme`'s
      `stand_ins` module and `supplied_fonts`. Byte identity with a build
      with the feature is shown on the catalog the engine is given:
      `the_stand_ins_handed_in_give_the_fonts_a_build_with_them_has`
      compares the two catalogs whole. The order of arrival cannot matter:
      `SuppliedFonts` keeps the faces by name, and
      `the_order_they_arrive_in_does_not_matter` checks it.

## 2. Records

- [x] 2.1 Rewrite the preamble of `LICENSE-stand-ins` and the stand-ins' part
      of `LICENSING.md` (design D5). Update
      `docs/asciidoctor-pdf-differences.md`:
      - "Helvetica, Times and Courier are embedded stand-ins", approved
        2026-12-19. The reference names the fonts without embedding them and
        prints `¬` for any character outside Windows-1252, Greek and
        Cyrillic included. Ours embeds whole Liberation fonts with Adobe's
        numbers, and prints the characters themselves.
      - The Helvetica part of "Characters a typeface lacks are printed".
      - "The stand-ins are fetched by the page that hosts the WASM
        module", beside "The fallback fonts are not in the WASM module",
        approved 2026-12-19, with the size measured in 1.1. The module
        does not carry them; the page fetches them only when a theme names
        Helvetica, Times or Courier and hands them in. Until it does, or
        if it cannot, the family is reported and the default theme's fonts
        are used, so lines break elsewhere than in the reference.

      Verified by every test the entries cite existing.

      Outcome: done, and `docs/theming.md` and the architecture model's
      descriptions of the fonts and of the WASM host say the same. The
      architecture model has no element for `adocpdf-theme` at all, which
      was already so before this change.
- [x] 2.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.

      Outcome: the gate passed at the end of the branch, with all eighteen
      jobs green and 98.00% line coverage.
