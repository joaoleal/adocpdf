## 1. Bounds

- [x] 1.1 Find a map's keys by an index while the YAML tree is built (design
      D1). Verified by a test that a key given twice keeps its first place
      and its last value, and by timing 49,000 flat keys against nested.
- [x] 1.2 Read and parse each theme file once per render, cap what a render
      applies, and report a shared problem once (design D1). Verified by
      tests that a file insisted on 31 times is read once, that section
      themes share the files they name, that each cap is reported with the
      file and the limit, and by the reviewer's repro, timed before and
      after. Done: 56.42 s and 50 MB before, 0.20 s and 35 MB after; ten
      section themes extending one large file, 21.15 s and 490,000 reports
      before, 3.50 s and 49,000 after.
- [x] 1.3 Cap the leader of a table of contents (design D3). Verified by a
      test that 101 characters are reported and 100 are not, and by the
      reviewer's repro, timed before and after. Done: killed at 3 GB
      after 10.5 s before, 0.03 s and 40 MB after.

## 2. Matching the reference

- [x] 2.1 Draw a thematic break without a border colour in black (design D4).
      Verified by the base theme's break in a reference document.
- [x] 2.2 Label an admonition with its caption (design D5). Verified by a test
      for each scenario of "An admonition is labelled with its caption", and
      by a reference document with captions under a theme that changes no
      case.
- [x] 2.3 Read merge keys as Psych does (design D2). Verified by a test for
      each scenario of "A theme may merge maps with merge keys".

## 3. Cost

- [x] 3.1 Find boxes divided by a page after layout (design D6). Verified by
      the reference corpus, by a document with boxes over pages rendered to
      images before and after, and by timing 3,000 example blocks. Done:
      0.93 s and 398 MB before, 0.49 s and 230 MB after; the 1,388 pages
      are unchanged at 4.35 s, the rest of their cost being the optimal
      line breaker, which is put to the user.

## 4. Smaller things

- [x] 4.1 Keep the word joiner out of the text layer (design D7). Verified by
      a test that the text of a highlighted word before a full stop has no
      U+2060.
- [x] 4.2 Report `media` only for prepress, saying what is not done (design
      D8). Verified by tests for print and prepress.
- [x] 4.3 Refuse to read what is not a regular file (design D9). Verified by
      tests with a FIFO as the document and as a theme, and by the sandbox's
      tests with a fake resolver.
- [x] 4.4 Put the doc comments of `normal`, `asked_by`, `with_stand_ins` and
      `with_places_named` on their functions, and compare the middle dots'
      line with its constant. Verified by reading them, and by the test.

## 5. Records

- [x] 5.1 Record the three caps under "Not decided yet" in
      `docs/asciidoctor-pdf-differences.md` with their values, and the
      captions D5 does not match. Verified by reading it.

## 6. The second review

- [x] 6.1 Share what an alias names, and bound what a file stands for once
      its aliases are repeated (design D10). Verified by a test that the
      reviewer's file is refused naming the limit, and by timing it before
      and after. Done: killed past 3 GB after 1.28 s before; 0.02 s and
      27 MB after, the default theme used.
- [x] 6.2 Count the work of applying themes per render, and keep what an
      expression comes to while it cannot differ (design D11). Verified by
      tests for each limit, by a test that one expression is worked out once,
      by the reviewer's cases timed before and after, and by measuring the
      themes that ship and the three published ones. Done: the reviewer's
      case ran past 60 s before (502 s in the review), 0.02 s and 12 MB
      after; seven cases built to pass each limit end in under 0.1 s and
      40 MB; the published themes render byte-identical PDFs.
- [x] 6.3 Read the two merge keys as Psych does (design D12). Verified by a
      test for each scenario.
- [x] 6.4 Capitalise with title case (design D13). Verified by a test of the
      letters the reference was asked about.
- [x] 6.5 Name a font that cannot be read with its theme, and refuse an
      output that is not a regular file (design D9, D14). Verified by tests
      with FIFOs.
- [x] 6.6 Correct D5 on angle brackets, record the limits of D10 and D11
      under "Not decided yet", and put `<b>` in a caption to the user with
      the brackets. Verified by reading them.

## 7. The third review

- [x] 7.1 Load each font file once, build the engine's book from the faces
      used, and bound files, faces and fallbacks (design D15). Verified by
      the reviewer's three catalogs timed before and after, by a test that
      one file named by many families is parsed once, by a test for each
      limit, and by the reference corpus and the published themes giving
      the same PDFs.
      Done: the three catalogs went from 2.46 s and 2.29 GB, and two kills
      past 3 GB, to under 0.1 s and 40 MB, refused at 1,024 families; 141
      renders and the published themes give the same PDFs.
- [x] 7.2 Capitalise Mtavruli as Mkhedruli (design D16). Verified by a test
      of `ᲐA` against the reference.
      Done: `ᲐA` gives `აa`.
- [x] 7.3 Sweep every place where a theme or a document decides how much
      memory or time is spent; record the bound and the worst case built for
      each in "Limits measured", and fix what is unbounded. Verified by the
      table and a test for each fix.
      Done: the table is in "Limits measured"; D17 and D18 bound what
      was unbounded.
- [x] 7.4 Find whether combining marks doubled in the text layer are ours or
      the engine's, and fix or report them. Verified by extracting the text.
      Done: the engine's (D19), reported with a minimal source.
- [x] 7.5 Refuse a document whose text outgrows its source by more than
      1 MiB (design D17). Verified by a test that a short document referring
      many times to a long attribute is refused, and one referring a few
      times is not.
      Done.
- [x] 7.6 Refuse a document with more than 2,000 attribute entries (design
      D18). Verified by a test at 2,001 and at 2,000.
      Done.

## 8. The fourth review

- [x] 8.1 Count a reference before parsing only by what its name could be
      set to and only where the parser could replace it (design D17).
      Verified by the reviewer's two repros and code-heavy listings
      rendering, every earlier hostile case still refused, and a property
      test that the count is never below the parser's.
- [x] 8.2 Count only entry lines the parser could read as entries (design
      D18). Verified by the reviewer's repro rendering, 2,001 real entries
      refused, and the same property test.
- [x] 8.3 Report a document theme over a font limit and use the default
      theme; stop the render for a section theme (design D20). Verified by
      the reviewer's 24,000-family repro and a test for each.
