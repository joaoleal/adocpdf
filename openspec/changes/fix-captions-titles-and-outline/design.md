## Context

Checked on 2026-12-17: `asciidoc-parser` 0.31.3 (MIT), `typst`, `typst-pdf`
0.15.1 (Apache-2.0), Asciidoctor PDF 2.3.24, our branch at `939d3f6`.

**Rendered, ours against the reference.**

| Source | Ours | Reference |
|---|---|---|
| example titled "First *bold*" holding "Inner" | `First bold`, `Inner` | `Example 2. First bold`, `Example 1. Inner` |
| listing with `:listing-caption: Listing` | `A listing` | `Listing 1. A listing` |
| `[caption="Special: "]` | `Custom` | `Special: Custom` |
| `:example-caption!:` | `No caption` | `No caption` |
| then `:example-caption: Exhibit` | `Again` | `Exhibit 3. Again` |
| titled literal, quote, list, paragraph, open block, sidebar | title alone | title alone |
| `:preface-title: A *bold* {product} _start_` | symbols printed | formatted |
| outline of a book, `toclevels` 1 | no title, all levels, closed | title, contents, one level, open |
| `outlinelevels: 2:1` | reported | two levels, first open |
| how the PDF opens | viewer's choice | outline shown, fit to width |

In that render `:product:` was defined after `preface-title`, and the reference
still resolved it, while ours reported it. Task 2.1 settles why; it is a
difference to close, not to record.

**Parser.** `IsBlock::caption()` gave the reference's string for every case
above, the nested one included, when probed. It is used as it is.

**Engine.** `typst-pdf` has no option for the page mode, the opening action, or
open and closed entries: it writes every entry that has children closed
(`/Count -1`). Its files have a plain cross-reference table and no object
streams, so the catalog is readable text.

**Spike.** An update was appended to a Typst PDF in the way the PDF standard
provides for (a new catalog, a cross-reference section, `/Prev`). `pdfinfo`,
`pdftotext` and Ruby's `pdf-reader` read the result, and `pdf-reader` reports
`UseOutlines` and `FitH`, which is what it reports for the reference's file.

## Decisions

**D1. The caption is a field, not text glued to the title.**
`Block::Titled` gains `caption: Option<String>`, through
`markup::string_literal`. A theme styles the two together, and tables and
figures will need it.

**D2. The lead paragraph is decided in the mapper,** which knows roles and the
preamble, and sets the same flag as `[.lead]`. Its look is today's until
`match-default-page-and-text`, which gives it the theme's.

**D3. Two titles become `InlineText`.** `preface_title` and `toc_title` go
through `map_inlines`. A link in one is reported, as in any heading.

**D4. The outline is built from the plan.** Each heading already says whether it
is listed and bookmarked; the planner now decides it from the depth in force.
The document's title becomes an entry of its own, a hidden heading at the top of
the first page. Verified by the spike that Typst lists such a heading and
prints nothing. A heading bookmarked at a skipped level stays where the existing
requirement puts it.

**D5. A last step writes what the engine cannot.** A new module `pdf_view` in
`adocpdf-typst` appends one incremental update: the catalog with `/PageMode` and
`/OpenAction`, and the outline entries with their `/Count`. It finds each object
through the file's own cross-reference table, and knows only the form this exact
`typst-pdf` writes; anything else is a `LayoutFailed` error, not a guess. The
file grows by well under 1 KB plus a line for each entry.
Alternatives: patching `typst-pdf` (a fork to maintain); proposing it upstream
(right in the long run, and worth an issue the user may choose to post, but not
something to wait for); leaving it out (a difference from the reference in every
document).

**D6. Precedence** is that of the other settings: the document's attribute, its
theme, the default.

## Boundaries

- **Dependency direction.** `pdf_view` is inside the typst crate and uses the
  standard library.
- **Injection.** The update holds numbers and fixed names. No text from a source
  or a theme enters it: titles stay in the objects the engine wrote, copied byte
  for byte.
- **Determinism.** The update is a function of the file. The file's `/ID` is
  kept.

## Risks / Trade-offs

- [A new Typst writes its file differently] → the module fails loudly, with a
  test over a real render; `typst` is pinned exactly, so this can only happen in
  the commit that moves the pin.
- [Archival checks on an updated file] → incremental updates are part of the
  standard; we claim no PDF/A conformance today.

## Migration Plan

One branch, merged alone. Undone by reverting it.

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems":** captions and their numbers; the lead paragraph of a
  preamble; formatting in the titles of the preface and the contents, and
  attributes defined after them; the outline's title, depth and open entries; how
  the PDF opens.
- **Into "Kept on purpose":** nothing.
- **The PDF is the same, we only report more:** a value of `outlinelevels` that is
  not a depth, of `pdf-page-mode` that is not known.

## Open Questions

None for the user. Every behaviour here is the reference's.
