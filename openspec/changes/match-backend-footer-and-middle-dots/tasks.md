## 1. The backend

- [x] 1.1 Set the backend's attributes when the parser is built, and the
      doctype-joined flags from the header where the source mentions them
      (design D1). Verified by tests for each scenario of "A document is
      converted for PDF", and by a reference document with the conditions.
      `crates/adocpdf-asciidoc/tests/backend.rs`, each expectation read
      from the reference; the reference document `backend`. The parser
      also derived the joined flags from the API's doctype and not the
      header's, so every joined flag is set or unset where the doctype is
      known.

## 2. The footer

- [x] 2.1 Place the footer's text as the reference does, for each alignment
      (design D2). Verified by the base theme's footer in the reference
      corpus, and by a centred footer of the default theme.
      The reference document `stand-ins` keeps its footer now, and
      `page_numbers.rs` holds a centred and a bottom footer of the default
      theme to 833.44 and 839.26 points, read from the reference. The
      default theme's own footer is set exactly as before.

## 3. Middle dots

- [x] 3.1 Set a run of two or more middle dots in the Taiwan style (design D3).
      Verified by five dots in the reference corpus, and by the stored
      expected markup of every other document being unchanged.
      One show rule in the preamble, so code is covered too: the reference
      document `stand-ins` has five dots in Helvetica, in bold, two in
      inline code and five in a literal block. The stored markup changed
      by that one line of the preamble and nothing else.

## 4. Records

- [x] 4.1 Move the three out of "Open problems" in
      `docs/asciidoctor-pdf-differences.md`, and put what the parser derives
      there instead. Verified by reading the file against the corpus.
      The three are gone from "Open problems"; "What the parser derives
      from the backend" is there instead, its example rendered in both.
- [x] 4.2 Run `scripts/ci/gate.sh`. Verified by it passing.
      All eighteen jobs passed.
