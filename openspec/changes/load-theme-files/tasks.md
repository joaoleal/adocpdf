Built in three steps, with two other changes between them: first what the
themes that ship need (2, and parts of 1 and 3), then
`match-default-page-and-text` and `match-default-blocks`, then what an author's
own theme needs.

## 1. The ports

- [x] 1.1 Give `SourceStore` `read_bytes` with a limit, and `ThemeFiles` in the
      domain (design D3). Verified by domain tests with fakes (inside, outside,
      link outward, too large) and by a host test on real files.
      The domain tests use fakes; `crates/adocpdf-host/src/source_store.rs`
      tests the limit on real files.
- [x] 1.2 Change `ThemeRepository::load` to take a `ThemeRequest` and
      `ThemeFiles`, and the report to carry a file name (design D3, D10), with
      the built-in themes behind it as before. Verified by existing tests
      passing with no expected file changed.
      The report names the file and the line of a theme file.

## 2. The language

- [x] 2.1 Create `adocpdf-theme` with its entries in `architecture.toml`,
      `Cargo.toml`, the WASM job and the fuzz crate; read YAML into flat keys
      with positions, by Psych's rules, within the limits (design D1, D2, D9).
      Verified by the architecture guard, a table of scalars whose expected
      values were read from Ruby in the pinned container, an alias bomb refused,
      and a property that no input panics.
      The fuzz targets `theme_file` and `font_file` had a first run of 150
      seconds each, with nothing found. Building them needs `--dev` and
      `CARGO_BUILD_JOBS=2`: a release build of the fuzz crate takes 2.7 GB.
      The property that no theme file panics held for 50,000 cases.
- [x] 2.2 Evaluate variables, units, arithmetic, colours and deprecated names.
      Verified by a test that evaluates each bundled theme and compares every
      key with a file produced by the reference's own loader, checked in with
      the script that made it.
- [x] 2.3 Resolve `extends`, names and directories, and bundle the reference's
      themes with their licence. Verified by tests with a fake store for a
      chain, a cycle, `!important`, `./`, a missing parent and a name that also
      ships.
      Files of an author are read through `ThemeFiles`; `library.rs` tests
      each case with a fake store.

## 3. The model

- [x] 3.1 Add the key table and the step from keys to `Theme` for every value
      `Theme` has today (design D4, D5). Verified by a test for each honoured
      key that changes it and sees the model change, and by one for each kind of
      report.
      The keys of blocks are read, and every kind of report has a test.
      `docs/theming.md` lists the keys that are read and change nothing yet;
      they are reported as having no effect.
- [x] 3.2 Load fonts from the catalog into the engine's book, with Noto Serif,
      Noto Sans and M+ 1mn bundled (design D6). Verified by rendering with a
      font under another name and finding it in the PDF, a missing style, a missing family, a text file called `.ttf`,
      and by the sizes recorded in the pull request.
      A file that is not a font stops the render only where text is set in
      it, as in the reference. The release program is 48,809,592 bytes
      before this change and 51,096,176 after it, 2.2 MB more, nearly all
      of it the fallback fonts. The stand-ins together are 233 KB, 10 KB
      more since that build, when they took Adobe's kerning.
- [x] 3.3 Add the stand-ins for Helvetica, Times and Courier, cut and renamed by a
      checked-in script, with their licence (design D11). Verified by every
      Windows-1252 character having a glyph in all twelve, by widths compared
      with Adobe's metrics, by no reserved name in a file, by Symbol and
      ZapfDingbats being reported with the inherited family kept, while `Nope`
      stops, and by the sizes in the pull request.
      `scripts/fonts/cut-stand-ins.py` cuts them from Liberation 2.1.5, with
      Adobe's widths, kerning and line heights from the AFM files that
      `scripts/fonts/adobe-metrics.sh` copies out of the reference's
      container. `crates/adocpdf-cli/tests/stand_ins.rs` holds them to the
      widths table, and the reference document `stand-ins` to where the
      reference puts their text. The check found five characters too wide
      or narrow in Helvetica and up to five in Times, Liberation's kerning
      and taller lines; all three are Adobe's now.
- [x] 3.4 Add the fallback fonts behind `fallback-fonts` (design D12). Verified by
      rendering `日本` with and without the feature, by the program having it, and
      by the WASM build not containing the files.
- [x] 3.5 Put DejaVu Sans Regular behind every typeface and report what nothing can
      print (design D13). Verified by `→ ✓ ★` in Helvetica, Times and Courier and
      in a font from a catalog, by `日本` reported once for each character, and by
      no other character using that face.
      `日本` is reported once for each character, where it first appears.
- [x] 3.6 Turn `wide` and `large-print` into files and remove `themes.rs` from
      `adocpdf-typst`; let a section name any theme. Verified by the stored
      expected files of documents that use them being unchanged.
      A section may name any theme, found as the document's is. Their
      recorded layouts changed with the default theme they extend. A section
      whose theme changes only the page's colour starts a new page in it, as
      the user decided on 2026-12-17.

## 4. Choosing a theme

- [x] 4.1 Read `pdf-theme`, `pdf-themesdir`, `pdf-fontsdir` and `media` in the
      mapper. Verified by tests for the header, the body, `{docdir}`, each path
      leaving the root, and a missing theme.
      `{docdir}` in `pdf-themesdir` and `pdf-fontsdir` is not reported as an
      unset attribute.
- [x] 4.2 Add `--theme`, with its field in the DTO. Verified by command line
      tests: a name, a file, both the option and the attribute, and a file
      outside the root, which has the existing exit code for that.
      `--theme` names a shipped theme or a file; the document's
      `pdf-themesdir` is where its name is looked for, as in the reference.
- [ ] 4.3 Let the document's theme set the five keys under `render` (design D14).
      Verified by tests that set each against each of the other four sources, with
      and without quotes, with values that mean nothing, on a section's theme, and
      by a fake parser that counts two parses where a header and a theme both set
      one.
      Waits for `render-date-and-time`, which brings the five keys' sources;
      nothing of it is built yet.

## 5. Safety

- [x] 5.1 State the injection rule as a property over every text key, through
      the real engine, and add fuzz targets for theme files and for
      font files. Verified by
      `PROPTEST_CASES=50000` on the crate's properties and by a first run of
      both targets.
      The text keys are `TEXT_KEYS` in `crates/adocpdf-cli/tests/theme_injection.rs`;
      a family name is refused as a name or used as one.

## 6. Records

- [x] 6.1 Write `docs/theming.md` with the inventory of keys, and a test that
      renders with and without each honoured one. Verified by that test failing
      when a row is made false.
      `crates/adocpdf-cli/tests/theme_keys.rs` sets each key called honoured,
      and `adocpdf-theme` checks the table against what it reads.
- [x] 6.2 Update README, `docs/asciidoc-support.md`, `LICENSING.md`, the crate
      tables in AGENTS.md and `openspec/config.yaml`. Verified by
      `support_inventory.rs` and by reading each against `architecture.toml`.
- [x] 6.3 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and add the approved
      ones, the keys that wait, and what only adds a report. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
      What only adds a report is left out, as the file compares pages. Four
      things were found on the way: a font style of a catalog's own is under
      "Open problems"; `backend-pdf`, middle dots side by side and the base
      theme's centred footer are fixed by
      `match-backend-footer-and-middle-dots`. A line of nothing but code
      waits for the user's decision.
- [ ] 6.4 Update `docs/architecture/`: the tenth crate in `layers` with its own
      line colour and saved layout, the port's adapter in `ports`, a view of the
      crate, the steps of `render`, and the counts in its README, following
      "Rules for the diagrams" there. Verified by `architecture-validate`, and
      by looking at every view in light and in dark.
      Not done. The saved layout of `layers` is edited by hand in the
      diagram tool, which this work had no way to do; a layout guessed at
      would break the rules for the diagrams.
- [x] 6.5 Render three published Asciidoctor PDF themes, whose licences allow
      it, with both programs, and list in the pull request what was reported.
      Verified by every key of theirs being honoured or reported.
      `chronicles` and `chronicles-dark` from Asciidoctor PDF's examples
      (MIT) and the RISC-V documentation's theme (CC-BY-4.0): every key was
      honoured or reported. The list is for the pull request.
- [x] 6.6 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed, with 97.2% of lines covered.

## 7. Found in review

- [x] 7.1 Put the document's directory in place of every `{docdir}` in
      `pdf-theme`, `pdf-themesdir` and `pdf-fontsdir`. Asciidoctor PDF
      2.3.24's converter replaces the first with Ruby's `sub`, but a header
      entry's value has had its attribute references replaced by Asciidoctor
      before that, every one of them, since `docdir` is set; `pdf-theme` is
      not touched by the converter at all, and its path is absolute there, so
      `pdf-themesdir` does not apply to it. Verified by tests, failing first,
      for `pdf-theme` with and without `pdf-themesdir`, and for two
      directories in `pdf-fontsdir`, against renders of both programs.

      Outcome, 2026-12-19: the three tests in `theme_files.rs` failed first
      and pass now. Four reproductions, `pdf-theme` with `{docdir}` alone
      and with another `pdf-themesdir`, and two `{docdir}` directories in
      `pdf-fontsdir` in either order, give the same colour and typeface in
      both programs. Before, ours used the default theme for the first two
      and stopped on the third.
- [x] 7.2 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed on 2026-12-19.

## 8. Found in the second review

- [x] 8.1 Say in the command line's help and in the ports' rustdoc that a
      `.yml` given to `--theme` is in `pdf-themesdir` where the document sets
      one, and where the program runs otherwise. Asciidoctor PDF 2.3.24 turns
      `--theme` into `-a pdf-theme=`, and `ThemeLoader.resolve_theme_file`
      joins a `.yml` onto the themes directory. The code already does this.
      Verified by a test of `--theme look.yml` with `pdf-themesdir` set.
- [x] 8.2 Use the `wide` or `large-print` that ships where the themes
      directory has no file of that name. Verified by a test, failing first:
      a themes directory with only `brand-theme.yml` and a `[theme=wide]`
      section gives landscape pages.
- [x] 8.3 Load a section theme only where a section names it. Verified by a
      test, failing first: a broken `large-print-theme.yml` that no section
      names does not stop the render. Done: the test harnesses that load
      the shipped themes directly now name the section themes they use.
- [x] 8.4 Read `base_hyphens` as Asciidoctor PDF 2.3.24 does
      (`converter.rb` lines 415 to 420): lower case, a hyphen as an
      underscore, and `true`, `en` or nothing as `en_us`. Map the names of
      `text-hyphen` 1.5.0 to the engine's: `en_us` to `en` in the US,
      `en_uk` to `en` in Great Britain, `de1` and `de2` to `de`, `hu1` and
      `hu2` to `hu`, `no1` and `no2` to `no`, and the rest to themselves.
      Verified by a test, failing first: `base_hyphens: en_us` renders
      and divides words, where it stopped the render before.
- [x] 8.5 Report a name `text-hyphen` does not know, with its file and
      line, and keep the value inherited. Asciidoctor PDF stops the render.
      Verified by a test, failing first, of `en-GB`. Record the difference
      as approved on 2026-12-19.
- [x] 8.6 Accept `eu`, `ga`, `hsb`, `ia`, `id` and `ms`, which the engine
      has no patterns for, divide no word, and report it once. Verified by
      a test, failing first, of `id`. Record the difference as approved on
      2026-12-19, and add to the open problems that the points where words
      are divided have not been compared with the reference.
- [x] 8.7 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed on 2026-12-19, at 97.39% line coverage.

## 9. Found in the third review

- [x] 9.1 Give a value that means nothing the value its key had before that
      line, from the author's parent theme where it has one, and not the one
      that shipped. This is the approved rule for every key. Verified by
      tests, failing first: a parent's `font-size: 12` and a child's
      `font-size: abc` give 12 points, and a parent's `hyphens: de` and a
      child's `hyphens: en-GB` divide words in German. Done: the second
      already passed, because the default theme has no `base_hyphens`;
      the first failed.
- [x] 9.2 Carry the document's `lang` to the theme, and read
      `base_hyphens: true`, an empty value or any value but text as that
      language, as Asciidoctor PDF 2.3.24 does (`converter.rb` line 417).
      A `lang` the reference does not know is reported, as a name in the
      theme is. Verified by tests, failing first: `:lang: de` with
      `hyphens: true` divides words in German, and `:lang: xx` is reported
      and the PDF written.
- [x] 9.3 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed on 2026-12-20, at 97.42% line coverage.

## 10. Found in the fourth review

- [x] 10.1 Pin that `:pdf-theme: {docdir}/themes/custom`, a name and not
      a file, is reported and the default theme used. Asciidoctor PDF
      2.3.24 joins the name onto the themes directory with `File.join`
      (`theme_loader.rb` line 60), finds no file, reports it and uses the
      default theme. Ours already does the same. Verified by a test.
      Outcome, 2026-12-20: the reference, rendered, reports
      `.../data/themes/w/themes/custom-theme.yml` and uses the default
      theme, with or without `pdf-themesdir`. The test passed as written.
- [x] 10.2 Stop the search for the value a key had before at the first
      `~`: a value that means nothing after a parent's `~` keeps that `~`.
      Asciidoctor PDF draws a `~` colour as black, and stops on the
      child's meaningless value. Verified by tests, failing first: a
      parent's `font-color: ~` and a child's `zzz`, and a parent's
      `hyphens: ~` and a child's `en-GB`.
- [x] 10.3 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed on 2026-12-20, at 97.36% line coverage.
