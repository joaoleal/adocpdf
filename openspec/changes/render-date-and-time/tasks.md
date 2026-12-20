## 1. The moment

- [ ] 1.1 Add `Instant`, `Moment` with its time and offset, and the zone as an
      author writes it to the domain, with the arithmetic in `adocpdf-adapters`
      (design D1, D3). Verified by unit tests for a leap day, a day either side of
      midnight, the years 1 and 9999, and a property that arithmetic and parser
      agree on every moment.
- [ ] 1.2 Change the `Clock` port, with `FixedClock` and every fake, and pass the
      moment to parser and renderer. Verified by `{localtime}` printing a
      `FixedClock`'s time and offset, by a fake that counts being asked for the
      present once, and by no stored expected file changing.

## 2. The clock

- [ ] 2.1 Read present, machine's zone and named zones with `jiff`, with its entry
      for `adocpdf-host` in `architecture.toml` (design D1, D3). Verified by the
      architecture guard, `cargo deny`, the WASM job, the program run with `TZ` as
      New York, Kolkata, a POSIX rule and `Nope/Nope` compared with the reference,
      and `../../../etc/passwd` refused as a name.

## 3. What is given

- [ ] 3.1 Combine date, time and zone by the order of design D2 to D4 in the
      domain. Verified by a table test over every combination of the five sources.
- [ ] 3.2 Format dates and times (design D6). Verified by comparing every
      directive on 1,000 moments with what Ruby prints in the pinned container,
      `%Z` excepted, and by a property that no format panics.
- [ ] 3.3 Add `--time`, `--timezone`, `--date-format` and `--time-format`, and let
      an option win over the document. Verified by command line tests for the
      table in design D5, a header that sets each of the eight attributes, and each
      kind of malformed value.
- [ ] 3.4 Read the header's three `render-` attributes, with the second parse
      (design D7, D8). Verified by tests for valid and invalid values, for one in
      the body, by a fake parser that counts two parses with them and one without,
      and by a document's counters and footnotes being the same in both.
- [ ] 3.5 Honour `SOURCE_DATE_EPOCH` (design D11). Verified by command line tests
      with a number, a negative one, `abc`, nothing, and an option beside it.

## 4. The PDF

- [ ] 4.1 Give `SourceStore` the time a file was last changed. Verified by a host
      test on a file with a set time, and a domain test with a fake that has none.
- [ ] 4.2 Write both dates, and leave both out with `reproducible` (design D9).
      Verified by `pdfinfo -rawdates` giving the same for both programs in each row
      of the second table in design.md, with fixed times, and by `pdfinfo`,
      `pdftotext` and `pdf-reader` reading the files.

- [ ] 4.3 Read a date in words as Ruby does (design D12). Verified by the 88 texts
      of design.md and a property over generated texts, each compared with Ruby's
      `Time.parse` in the pinned container, by every text Ruby refuses being
      reported, and by a property that no text panics.
- [ ] 4.4 Write the PDF's properties (design D13). Verified by `pdfinfo` giving the
      same for both programs for each scenario, but the producer, and by a
      property that a value of any characters comes back as typed and leaves the
      rest of the file as Typst wrote it.

## 5. Records

- [ ] 5.1 Correct the determinism rule in AGENTS.md, `openspec/config.yaml` (both
      places) and the model's description of it, to the wording in design.md's
      boundaries. Verified by `grep -rn -i determinis` finding no text that
      promises identical output without naming the given date and time.
- [ ] 5.2 Give the date and time in every test that compares bytes, and run the
      end-to-end tests in a zone that is not UTC (design, risks). Verified by the
      suite passing with `TZ` as New York and as Kolkata.
- [ ] 5.3 Update README (the options, the ways to a repeatable build) and
      `docs/asciidoc-support.md` (the eight attributes, the three of ours, the
      directives, the order, `reproducible`). Verified by `support_inventory.rs`
      and by running each command README shows.
- [ ] 5.4 Update `docs/asciidoctor-pdf-differences.md` from design.md's list of
      differences and the user's answers: the two approved ones into "Kept on
      purpose". Verified by rendering each example named there in both programs,
      and by nothing under "Open problems" that this change fixes.
- [ ] 5.5 Update `docs/architecture/`: the operations of the `Clock` and
      `SourceStore` ports, `jiff` beside the host crate, the options in the
      command, and the render steps, following "Rules for the diagrams" there.
      Verified by `architecture-validate`, and by looking at every view in light
      and in dark.
- [ ] 5.6 Run `scripts/ci/gate.sh`. Verified by it passing.
