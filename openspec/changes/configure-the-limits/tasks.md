## 1. Limits in the domain

- [ ] 1.1 Add `Limits`, `DocumentLimits`, `ThemeLimits` and `RenderLimits` to
      `adocpdf-domain`, with today's values as their defaults. Add `limits` to
      `RenderRequest`, and pass each part through the parser, theme and
      renderer ports (design D1). Every adapter still reads its constants.
      Verified by a use-case test with in-memory fakes that each port
      receives the part the request carried, and by the workspace's tests
      passing unchanged.

## 2. Adapters read the limits they are given

- [ ] 2.1 `adocpdf-asciidoc` takes `reference-growth`, `reference-estimate`
      and `attribute-entries` from `DocumentLimits`, and its constants go.
      Verified by tests that each limit, set low, refuses a document the
      default renders, and set high, renders one the default refuses. The
      hostile cases of `parser_refusal.rs` are still refused with the
      defaults.
- [ ] 2.2 `adocpdf-theme` takes the six theme limits and `font-families`,
      `font-files` and `font-fallbacks` from `ThemeLimits`, and its constants
      go. Verified by a test for each limit, set low and set high, for a
      document theme (reported, default used) and a section theme (stopped).
      A further test checks that a limit the default theme itself passes
      stops the render (design D5).
- [ ] 2.3 Count `font-faces` when the themes are loaded, as a theme limit
      (design D4). The renderer keeps its backstop against `RenderLimits`.
      Verified by tests that a document theme past the faces is reported
      and the default used, and that a section theme past them stops the
      render. A further test hands the renderer a plan past its limit
      directly.

## 3. The command line

- [ ] 3.1 Add the limits to `RenderRequestDto`, and map names to fields in
      `adocpdf-adapters` (design D3). Add `--limit NAME=VALUE` to the command
      line, listing the names in `--help`. Verified by a test for each
      usage-error scenario of "A render's limits are set from outside it",
      and by the units test.
- [ ] 3.2 Make every refusal and report of a limit name the limit and how
      to raise it (design D6). Verified by the message tests of 2.1 to 2.3,
      and by a command-line test that the message ends with
      `--limit attribute-entries=N`.
- [ ] 3.3 Check that a document cannot raise a limit. Verified by the
      scenario "A document cannot raise a limit", and by the characterisation
      corpus and the reference corpus rendering byte-identically with no
      `--limit` given.

## 4. Records

- [ ] 4.1 Update `docs/asciidoctor-pdf-differences.md` as design D7 says.
      Update the limits section of `docs/theming.md` and the command line's
      usage in `README.md` to give the table of names and defaults.
      Verified by every test name the entries cite existing, and by the
      count of undecided entries in the table at the top matching the
      section.
- [ ] 4.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.
