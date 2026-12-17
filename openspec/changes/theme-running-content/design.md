## Context

Read on 2026-12-17 in Asciidoctor PDF 2.3.24's `ink_running_content` and its
theming guide. Only what says so was rendered; task 1.1 does the rest.

- Content is `{header,footer}_{recto,verso}_{left,center,right}_content`,
  AsciiDoc inline text. `{page-number}`, `{page-count}`, `{document-title}`,
  `{document-subtitle}`, `{part-title}`, `{chapter-title}`, `{section-title}`,
  `{section-or-chapter-title}` are set for each page. Lines with an attribute
  that is not set are dropped.
- The title of a section is the first that begins on the page, or else the last
  before it, down to `sectlevels` (2). In the contents, the contents' title
  stands for the chapter. In a preamble, it is `preface-title` or "Preface".
- `title_style`: the title as the document shows it, only its number, or
  without it.
- `columns`: three widths in `%`, each after `<`, `=` or `>`.
- `page_columns` acts on articles only, never on a book. The gap is read from
  `page_column_gap`; the guide's own example writes `columns-gap`, which does
  nothing there and is reported here.
- A section's indent holds on both sides, and headings are not indented
  (rendered).
- Two keys of the running content deal with pictures (`background_image`,
  `image_vertical_align`), twice each; they wait for images.

Our footer today is a fixed page number at the outer edge, drawn in the page's
foot with the numbering of `render-document-structure`, and its place and look
come from `match-default-page-and-text`.

**Unverified:** that Typst's `columns` on a page leaves room for a title over
both (a `place` with `scope: "parent"` is the documented way); that looking up
headings from the page's head settles in one more pass, with contents present.

## Goals / Non-Goals

**Goals.** Every key of the theming guide that does not need a construct we
lack is honoured when this merges.

**Non-Goals.** See the proposal.

## Decisions

**D1. A template is parsed once, into core.** `RunningText` is inline content
whose nodes may also be one of the named values above. The theme crate cannot
read AsciiDoc, and the AsciiDoc crate cannot see a theme, so the domain asks the
parser port for it: `DocumentParser` gains `parse_inline(text, attributes)`,
called after themes load. A theme's text thus has the document's formatting
rules, no include and no file access. A key-by-key copy of AsciiDoc's inline
rules in the theme crate was rejected.

Attributes are resolved once, when the text is parsed and before there are
pages, so a missing one is reported once for its place. The theme crate hands on
the file and line of each key with its text. Names that depend on the page
(`{page-number}`, the titles) are known beforehand and never count as missing.

**D2. Titles by page** come from Typst's own query of headings, whose positions
only it knows. Each heading already carries its contents entry; it gains its
level in the reference's sense (part, chapter, section). Titles are content the
emitter wrote, never strings read back.

**D3. Sides** use the physical page or the number on it, as
`pdf-folio-placement` says, and are decided in the planner.

**D4. Page columns and side margins** join `PageGeometry`, so the existing rule
decides that a section with other ones begins a new page.

**D5. Breaks** before parts and chapters are fixed by the planner today; it asks
the document's theme. `auto` and `always` are the two values, with the
reference's defaults.

## Boundaries

- **Dependency direction.** The port grows; no edge is added and
  `architecture.toml` is not touched.
- **Injection.** Theme text becomes inline content through the same mapper as a
  document's, and leaves through `string_literal`. Titles are never evaluated.
- **Sandbox.** Parsing inline text reads no file; a test gives it `include::`.
- **Determinism.** No date or time attribute is added. `{docdate}`, `{localtime}` and
  their kin have the values `render-date-and-time` gives them.

## Risks / Trade-offs

- [A header that depends on headings costs a pass of layout] → only emitted when
  the text asks for a title.
- [A port changes] → its fakes and the fuzz crate with it, in the same commit.

## Migration Plan

One branch. Undone by reverting it.

## Approved by the user

On 2026-12-17:

- **A header or footer line that uses an attribute that is not set is dropped
  from the PDF, and reported.** Example: the footer's left text is
  `{department}` and the document does not set it. The reference drops the line
  without a word (read in its source, not rendered). We drop it too, and report
  "`department` is not set", once for each attribute and place in the theme, with
  the theme's file and line.

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems":** what headers and footers say and how they are
  arranged, `noheader`, `pdf-folio-placement`, columns, side margins for print,
  indented sections, breaks before parts and chapters.
- **The PDF is the same, we only report more:** an attribute that is not set in a
  header or footer; a theme key the reference ignores, such as the `columns-gap`
  of its own guide.
- **There already, only to refer to:** `{docdate}` is the day of the render, or the
  one given, in the format chosen (`render-date-and-time`). In the reference it is the
  day the source file was last changed: a file of May 2020 gives 2020-05-05 there
  and 2026-12-17 here. The user approved it on 2026-12-17;
  `render-document-structure` records it, since it applies to the whole document
  today.
- **Into "Open problems":** pictures and links in a header or footer, until images
  and links are rendered.

## Open Questions

None.
