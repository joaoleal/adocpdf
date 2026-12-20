## 1. Limits in the domain

- [x] 1.1 Add `Limits`, `DocumentLimits`, `ThemeLimits` and `RenderLimits` to
      `adocpdf-domain`, with today's values as their defaults. Add `limits` to
      `RenderRequest`, and pass each part through the parser, theme and
      renderer ports (design D1). Every adapter still reads its constants.
      Verified by a use-case test with in-memory fakes that each port
      receives the part the request carried, and by the workspace's tests
      passing unchanged.
      **Done.** `adocpdf-domain::limits` holds the four types and `raise`,
      which ends every message with "raise the limit NAME", and `size`, which
      says a size back as given. Test:
      `each_port_is_handed_the_limits_the_request_carried`.

## 2. Adapters read the limits they are given

- [x] 2.1 `adocpdf-asciidoc` takes `reference-growth`, `reference-estimate`
      and `conditional-rounds` from `DocumentLimits`, and its constants go.
      The entry limit stays a constant. Verified by tests that each limit, set low, refuses a document the
      default renders, and set high, renders one the default refuses. The
      hostile cases of `parser_refusal.rs` are still refused with the
      defaults.
      **Done.** The three limits come from `DocumentLimits`; `MOST_ENTRIES`
      stays. Tests: `the_growth_lowered_refuses_a_document_the_default_parses`,
      `the_growth_raised_parses_a_document_the_default_refuses`,
      `the_estimate_lowered_refuses_a_document_the_default_parses`,
      `the_estimate_raised_parses_a_document_the_default_refuses`,
      `the_conditionals_are_settled_as_many_times_as_the_limit_allows`. Every
      earlier refusal still passes with the defaults. The growth charged is
      at most what the author's references could add, so the text of a
      document's own, a title printed in several places or a typographic
      quote, is never charged: `reference-growth=0` refuses no document
      without a reference. Tests:
      `text_of_the_document_s_own_is_never_charged_to_its_references`,
      `a_reference_is_charged_however_its_document_s_own_text_grows`,
      `a_document_without_references_renders_with_no_growth_allowed`.

- [x] 2.2 `adocpdf-theme` takes every theme and font limit and `toc-leader`
      from `ThemeLimits`, and its constants go. Verified by a test for each
      limit, set low and set high.
      **Done.** Every constant is gone. Tests: `each_limit_is_the_one_it_is_given`
      (budget), `the_sizes_of_fonts_are_the_limits_they_are_given`, and in
      `crates/adocpdf-cli/tests/limits.rs` one test per limit, low and, where a
      render is cheap, high: applications, file text, families, fallbacks,
      leader, expression, theme file size. `theme-expression` now names itself
      in the report of a value too long to work out.

- [x] 2.3 Replace a theme past any limit instead of stopping (design D8): the
      document's by the default theme, a section's by the document's.
      Verified by a test for each scenario of "A theme past a limit is
      replaced", "A refused section theme's spending counts" and "The
      default theme past a limit stops the render", for a limit of each
      kind. The tests that a section theme past a limit stops the render
      are changed to expect the document's theme and a report, and the
      tests that a theme or font file too large stops the render are
      changed to expect the fallback, as the user approved on 2026-12-19.
      `a_file_outside_the_root_or_too_large_stops` is split: a file outside
      the root still stops the render.
      **Done.** `Section::theme` in `adocpdf-theme` replaces a section theme
      by the document's. Tests:
      `a_document_theme_past_a_limit_is_replaced_by_the_default_naming_the_limit`,
      `a_section_theme_past_a_limit_is_replaced_by_the_documents_naming_the_limit`,
      `a_section_under_a_replaced_document_theme_is_set_in_the_default_too`,
      `section_themes_that_apply_too_many_files_are_replaced_naming_the_limit`
      (the first themes fit, the later ones are replaced: the spending counts),
      `a_limit_the_default_theme_passes_stops_the_render_naming_both`. The four
      tests of `theme_files.rs` that expected a stop now expect the fallback
      and are renamed to say so; `a_file_outside_the_root_or_too_large_stops`
      is split. The shipped `wide` and `large-print`, loaded for every render,
      are not reported when no section names them.

- [x] 2.4 Count `font-faces` when the themes are loaded, as a theme limit
      (design D4). The renderer keeps its backstop against `RenderLimits`.
      Verified by tests that a document theme past the faces is reported
      and the default used, and that a section theme past them is replaced
      by the document's. A further test hands the renderer a plan past its limit
      directly.
      **Done.** `Fonts::count_faces` counts at loading. Tests:
      `a_document_theme_past_the_faces_is_replaced_by_the_default_naming_the_limit`,
      the section case in
      `a_section_theme_past_a_limit_is_replaced_by_the_documents_naming_the_limit`,
      `a_plan_past_the_faces_it_is_given_stops_the_render` (the backstop), and
      `the_faces_a_document_may_need_are_the_limit_it_is_given`. The backstop
      no longer counts the last resort, wherever it falls in the order. The
      scenario's limit of 8 is below the default theme's 9 faces, which D5
      stops on; the scenario now says 12.

## 3. The command line

- [x] 3.1 Add the limits to `RenderRequestDto`, and map names to fields in
      `adocpdf-adapters` (design D3). Add `--limit NAME=VALUE` to the command
      line, listing the names in `--help`. Verified by a test for each
      usage-error scenario of "A render's limits are set from outside it",
      and by the units test.
      **Done.** `RenderRequestDto::limits` and `adocpdf-adapters::limits`.
      `--limit` takes `NAME=VALUE`; the long help lists every name with its
      default, and a test checks it against the table. Tests: the usage tests
      of `limits.rs`, and the units tests of `adocpdf-adapters::limits`.

- [x] 3.2 Make every refusal and report of a limit name the limit and how
      to raise it (design D6). Verified by the message tests of 2.1 to 2.3,
      and by a command-line test that the message ends with
      `--limit reference-growth=N`, and that `--limit attribute-entries=3000`
      is an unknown limit.
      **Done.** `presenter::spoken` turns "raise the limit NAME" into "raise
      it with --limit NAME=N" in errors and reports. Tests:
      `a_document_refused_for_a_limit_is_told_the_option_that_raises_it`,
      `the_attribute_entries_are_not_a_limit_that_can_be_set`.

- [x] 3.3 Check that a document cannot raise a limit. Verified by the
      scenario "A document cannot raise a limit", and by the characterisation
      corpus and the reference corpus rendering byte-identically with no
      `--limit` given.
      **Done.** Tests: `a_document_cannot_raise_a_limit`,
      `with_no_limit_given_the_output_is_the_same_as_with_every_default_given`;
      the characterisation and reference corpus tests pass unchanged.

## 4. Records

- [x] 4.1 Update `docs/asciidoctor-pdf-differences.md` as design D7 says.
      Update the limits section of `docs/theming.md` and the command line's
      usage in `README.md` to give the table of names and defaults.
      Verified by every test name the entries cite existing, and by the
      count of undecided entries in the table at the top matching the
      section.
      **Done.** One approved entry, "A render's limits can be configured",
      in place of the seven and of "Theme files and fonts have size limits";
      the captions kept; the combining marks under Open problems; one entry
      left undecided. Every test name the entries cite exists.

- [x] 4.2 Run the gate. Verified by `scripts/ci/gate.sh` passing.

      Outcome: the gate passed at the end of the branch, with all eighteen
      jobs green and 98.00% line coverage.
