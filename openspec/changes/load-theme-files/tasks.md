Built in three steps, with two other changes between them: first what the
themes that ship need (2, and parts of 1 and 3), then
`match-default-page-and-text` and `match-default-blocks`, then what an author's
own theme needs.

## 1. The ports

- [ ] 1.1 Give `SourceStore` `read_bytes` with a limit, and `ThemeFiles` in the
      domain (design D3). Verified by domain tests with fakes (inside, outside,
      link outward, too large) and by a host test on real files.
- [ ] 1.2 Change `ThemeRepository::load` to take a `ThemeRequest` and
      `ThemeFiles`, and the report to carry a file name (design D3, D10), with
      the built-in themes behind it as before. Verified by existing tests
      passing with no expected file changed.
      Done: `ThemeRequest` with the page a document asks for, and the report.
      Open: `ThemeFiles` and the name of a file in the report.

## 2. The language

- [ ] 2.1 Create `adocpdf-theme` with its entries in `architecture.toml`,
      `Cargo.toml`, the WASM job and the fuzz crate; read YAML into flat keys
      with positions, by Psych's rules, within the limits (design D1, D2, D9).
      Verified by the architecture guard, a table of scalars whose expected
      values were read from Ruby in the pinned container, an alias bomb refused,
      and a property that no input panics.
      Done: the crate and its reader. Open: the fuzz target and the property.
- [x] 2.2 Evaluate variables, units, arithmetic, colours and deprecated names.
      Verified by a test that evaluates each bundled theme and compares every
      key with a file produced by the reference's own loader, checked in with
      the script that made it.
- [ ] 2.3 Resolve `extends`, names and directories, and bundle the reference's
      themes with their licence. Verified by tests with a fake store for a
      chain, a cycle, `!important`, `./`, a missing parent and a name that also
      ships.
      Done: the themes and their licence, and `extends` between them. Open:
      files of an author.

## 3. The model

- [ ] 3.1 Add the key table and the step from keys to `Theme` for every value
      `Theme` has today (design D4, D5). Verified by a test for each honoured
      key that changes it and sees the model change, and by one for each kind of
      report.
      Done: the keys of pages and text. Open: those of blocks, and the report
      for what an author writes.
- [ ] 3.2 Load fonts from the catalog into the engine's book, with Noto Serif,
      Noto Sans and M+ 1mn bundled (design D6). Verified by rendering with a font under another name and finding it
      in the PDF, a missing style, a missing family, a text file called `.ttf`,
      and by the sizes recorded in the pull request.
      Done: the bundled fonts, read from the catalog. Open: files of an author.
- [ ] 3.3 Add the stand-ins for Helvetica, Times and Courier, cut and renamed by a
      checked-in script, with their licence (design D11). Verified by every
      Windows-1252 character having a glyph in all twelve, by widths compared
      with Adobe's metrics, by no reserved name in a file, by Symbol and
      ZapfDingbats being reported with the inherited family kept, while `Nope`
      stops, and by the sizes in the pull request.
- [ ] 3.4 Add the fallback fonts behind `fallback-fonts` (design D12). Verified by
      rendering `日本` with and without the feature, by the program having it, and
      by the WASM build not containing the files.
- [ ] 3.5 Put DejaVu Sans Regular behind every typeface and report what nothing can
      print (design D13). Verified by `→ ✓ ★` in Helvetica, Times and Courier and
      in a font from a catalog, by `日本` reported once for each character, and by
      no other character using that face.
      Done: the face is behind every typeface. Open: the report.
- [ ] 3.6 Turn `wide` and `large-print` into files and remove `themes.rs` from
      `adocpdf-typst`; let a section name any theme. Verified by the stored
      expected files of documents that use them being unchanged.
      Done: both are files and `themes.rs` is gone. Their recorded layouts
      changed with the default theme they extend. A section whose theme changes
      only the page's colour starts a new page in it, as the user decided on
      2026-12-17. Open: any theme for a section.

## 4. Choosing a theme

- [ ] 4.1 Read `pdf-theme`, `pdf-themesdir`, `pdf-fontsdir` and `media` in the
      mapper. Verified by tests for the header, the body, `{docdir}`, each path
      leaving the root, and a missing theme.
- [ ] 4.2 Add `--theme`, with its field in the DTO. Verified by command line
      tests: a name, a file, both the option and the attribute, and a file
      outside the root, which has the existing exit code for that.
- [ ] 4.3 Let the document's theme set the five keys under `render` (design D14).
      Verified by tests that set each against each of the other four sources, with
      and without quotes, with values that mean nothing, on a section's theme, and
      by a fake parser that counts two parses where a header and a theme both set
      one.

## 5. Safety

- [ ] 5.1 State the injection rule as a property over every text key, through
      the real engine, and add fuzz targets for theme files and for
      font files. Verified by
      `PROPTEST_CASES=50000` on the crate's properties and by a first run of
      both targets.

## 6. Records

- [ ] 6.1 Write `docs/theming.md` with the inventory of keys, and a test that
      renders with and without each honoured one. Verified by that test failing
      when a row is made false.
- [ ] 6.2 Update README, `docs/asciidoc-support.md`, `LICENSING.md`, the crate
      tables in AGENTS.md and `openspec/config.yaml`. Verified by
      `support_inventory.rs` and by reading each against `architecture.toml`.
- [ ] 6.3 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences: move what it fixes, and add the approved
      ones, the keys that wait, and what only adds a report. Verified by rendering each
      example named there in both programs and finding what the file says, and by
      nothing under "Open problems" that this change fixes.
- [ ] 6.4 Update `docs/architecture/`: the tenth crate in `layers` with its own
      line colour and saved layout, the port's adapter in `ports`, a view of the
      crate, the steps of `render`, and the counts in its README, following
      "Rules for the diagrams" there. Verified by `architecture-validate`, and
      by looking at every view in light and in dark.
- [ ] 6.5 Render three published Asciidoctor PDF themes, whose licences allow
      it, with both programs, and list in the pull request what was reported.
      Verified by every key of theirs being honoured or reported.
- [ ] 6.6 Run `scripts/ci/gate.sh`. Verified by it passing.
