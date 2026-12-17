# Proposal

## Why

A quote's attribution does not show what its reader should see.

- `-- Ann &#167; Bob` prints `Ann &#167; Bob`. The same text in a paragraph
  prints `Ann § Bob`. Every spelling of a reference is affected, including
  `&amp;`, and so are the citation title and a title set with `:doctitle:`.
- `-- [[ann]]Ann` prints `annAnn`. An anchor marks a place and shows nothing,
  but its id is set as text. Body text does the same: `[[ann]]Ann` in a
  paragraph prints `annAnn`, and a bibliography entry `[[[ann]]] Ann Smith`
  prints its label twice, `[ann][ann] Ann Smith`.

Asciidoctor PDF, which this project follows for rendering choices, prints
`Ann § Bob`, `Ann` and `[ann] Ann Smith`.

The change is wanted now because `render-document-structure`, in progress on
its own branch, will read authors, the revision line and appendix captions
through the same function. Each would inherit the first defect.

## What Changes

- A character reference in text the parser hands over as a string (an
  attribution, a citation title, a `:doctitle:` title) prints the character it
  names. The references resolved are the ones body text resolves: decimal,
  hexadecimal, and `&amp;` `&lt;` `&gt;` `&quot;` `&apos;`. Any other is left
  as written, as in body text.
- A reference is resolved once, and the character it gives is text.
  `&amp;#167;` prints `&#167;`, and `&#60;b&#62;` prints `<b>`.
- An inline anchor puts neither its id nor its reference text on the page, in
  an attribution and in body text alike. In body text the skipped report names
  the anchor by its id, `anchor "ann"`, because the id is no longer visible.
- Two limits are written into the spec and the support inventory. Both have the
  same cause, that the parser exposes an attribution only as a string:
  - An **escaped** reference in an attribution (`\&#167;`) now prints `§`, where
    today it prints `&#167;` correctly. Body text is unaffected.
  - An anchor in an attribution disappears **without a report**, as a role, a
    link's target and a footnote's body in one already do.

## Non-goals

- An inline tree for attributions: formatting, honoured roles, and reports of
  unsupported constructs inside one. It needs the parser to expose the tree.
- References that reach **body** text through an attribute (`{nbsp}`,
  `{rsquo}`), and image, button, menu and cross-reference text in body text.
  Both print codes today and have a different cause; design.md lists them.
- Resolving more named references. `&hellip;` stays as written everywhere.
- Honouring anchors as link targets, which is tier 3 of the support inventory.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `inline-formatting`: adds that a character reference prints the character it
  names wherever text is read, that one in an attribution cannot be escaped,
  and that an inline anchor adds nothing to the text. Modifies "Escaped and
  passthrough content is literal" to point to the exception.

## Impact

- Layers: `adocpdf-asciidoc` only (frameworks ring), in `src/inline.rs` and its
  tests. No dependency changes and no layer boundary moves.
- Outputs change for documents with references in an attribution or with inline
  anchors. The characterisation file `anchors.expected` changes on purpose.
- The wording of one skipped-report entry changes: `anchor` becomes
  `anchor "ann"`.
- `docs/asciidoc-support.md` gains the two limits and loses an outdated claim
  that `+++&lt;+++` decodes in body text.
- `render-document-structure` needs no change to benefit, and neither branch
  waits for the other. design.md says what to check when they meet.
- Re-opens no decision recorded in the project context.
