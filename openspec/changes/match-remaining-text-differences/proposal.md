## Why

The user compared small cases side by side and decided them, in two rounds. Most
are to print what Asciidoctor PDF prints, and a few what neither program prints
today: a title with an escaped reference shows a backslash here and `&amp;#167;` there.
The second round also showed that a title set with `:doctitle:` has no formatting
here at all, and that the PDF has no title among its properties.

## What Changes

- **A run of marks stays as the parser reads it.** `w1 ______ w2` prints
  `w1 __ w2`, the first underscore in italics, where the reference prints none;
  so for runs of `*`, backticks and `#`. This is kept on purpose. Runs of `^` and
  `~` already match the reference and are left alone.
- **A title set with `:doctitle:` is a title like any other**, with formatting, and
  with text between plus signs as typed.
- **The PDF's properties have the title.**
- **An attribute's value keeps its plus signs**: `{v}` prints `Ann +§+ Bob` for
  `:v: Ann +&#167;+ Bob`.
- **An escaped reference stays as typed** in an attribution, in a title set with
  `doctitle`, in an attribute that is printed by itself, and in an attribute's value
  whatever its name: `&#167;`, `&hellip;`.
- **`&nbsp;`** is a no-break space.
- **In a block with `subs=attributes`**, a degree sign that came by way of another
  attribute or of `pass:[]`, or that stands in an indented paragraph, is a degree
  sign and no longer `&#176;`.
- **In an attribution**, `<<bio>>` prints `[bio]`, and `Acme,Inc` keeps its comma
  as typed.
- **A `NOTE:` paragraph honours its `subs`.**
- **`\ifdef::x[]` after a description's `[[id]]`** keeps its backslash.
- **A code in a raw passthrough gives its character**: `+++&#167;+++` and
  `pass:[&#167;]` print `§`; `+&#167;+` and `++&#167;++` print it as typed.
- **`{doctitle}` in text shows the title as printed**, bold and all.
- **`{title}` in text is not replaced**, as in Asciidoctor.
- **A block title that is not printed is reported with why and what to do**, and
  so are attributes with no block.
- **A two-line heading is reported**, with the one-line form to write instead.
- **Text after the attribution of a quoted paragraph is kept**, a `NOTE:` directly
  after a term's text is a note, and an escaped conditional inside one that is
  left out is printed without its backslash, as in Asciidoctor.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `inline-formatting`: references and their escapes, runs of marks, plus signs in
  attributes' values, cross-references in an attribution.
- `document-rendering`: a title set by an attribute, and the PDF's title.
- `inline-formatting`, also: codes in raw passthroughs, `{doctitle}` and `{title}`
  in text.
- `block-constructs`: where an attribution line is divided, `subs` on an
  admonition's paragraph, the escaped directives, text after an attribution, a
  block after a term's text, the report of a block title not printed.
- `document-rendering`, also: the report of a two-line heading.

## Non-goals

- The cases the user decided to keep as ours.
- HTML tags in a raw passthrough, which stay text, and a code in a `++++` block,
  which keeps its character: the user keeps ours.
- `{doctitle}` by way of another attribute, an open problem until the parser
  says where a value came from.
- Printing a block title above a section heading, or a two-line heading as a
  heading: the user keeps ours, and only the reports change.
- Formatting beside a run on the same line, an open problem that waits for the
  parser.
- Formatting inside an attribution, which waits for the parser's #1478.
- Cross-references in body text, which the support inventory schedules.
- Changes to `asciidoc-parser` itself. What this needs of it is listed in
  design.md for the user to take there.

**Recorded decisions.** Reopened: "a reference in an attribution cannot be
escaped", a limit recorded on the belief that only the parser could lift it, and
the same belief about `subs=attributes` in `docs/asciidoc-support.md`. Neither is
so. Also reopened, by the user: "Escaped and passthrough content is literal" in
`inline-formatting`, for codes in `+++…+++` and `pass:[…]`. None in
`openspec/config.yaml` is reopened.

## Impact

**Layers.** `adocpdf-asciidoc`: the mapper, our renderer for what has no tree, the
reading of lists, of paragraphs and of the header, and the reports.
`adocpdf-core` and `adocpdf-domain`: the title for the PDF's properties, and a
reason in `SkippedConstruct`, the type the parser port reports with.
`adocpdf-typst`: writes the title. `adocpdf-cli`: prints the reason. No port's
operations and no theme value change.

**Dependencies.** None new. Three cases need a release of `asciidoc-parser`
that fixes them; neither 0.31.3 nor its main branch does.

**Documentation.** `docs/asciidoc-support.md`,
`docs/asciidoctor-pdf-differences.md`.

**Order.** Second of eight. After `fix-callouts-and-list-markers`, which works in
the same two files; before everything that prints an attribute's value, such as
captions and headers, so that these are written once.
