# Proposal

## Why

`it{rsquo}s` prints `it&#8217;s`, and `Fig.{nbsp}1` prints `Fig.&#160;1`. The
AsciiDoc language predefines these attributes so that an author can write a
character that is awkward to type. Sixteen of them print a code instead,
`{cpp}` and `{plus}` among them, and so does any attribute whose value holds a
reference, such as `:co: &#167;`. This happens in all body text: paragraphs,
headings, lists, titles, links and formatted spans.

Asciidoctor PDF, which this project follows for rendering choices, prints the
characters. `fix-attribution-plain-text` corrected this for attributions, so
the same source now reads right in a quote's attribution and wrong in its body.

## What Changes

- A character reference in an attribute's value prints the character it names,
  wherever the attribute is used in body text. The references resolved are the
  ones resolved when typed directly.
- The author keeps control of it, as in Asciidoctor. `\` before the reference in
  the value keeps it literal, and so does a block whose `subs` leaves out
  `replacements`. A predefined attribute always gives its character.
- The same applies to the text an image, icon, button, keyboard shortcut or menu
  selection carries, and to a link's or cross-reference's target when it is
  shown for want of other text. This also stops `image:x.png[A & B]` from
  printing `A &amp; B`.
- A no-break space stays one. Today one next to a wrapped line's end, or at the
  end of a paragraph, is discarded as ordinary whitespace.

## Non-goals

- Resolving more named references (`&hellip;`, `&nbsp;`).
- `{shy}`, which is not a predefined attribute: Asciidoctor PDF prints `{shy}`
  too. It stays as written and is reported as unset.
- Blocks with `subs=attributes+`, where a listing prints `C&#43;&#43;` for
  `{cpp}` in Asciidoctor PDF as well.
- Attribute values inside a role or id.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `inline-formatting`: adds that a reference in an attribute's value is
  resolved and when it stays literal, that text carried by an unsupported
  construct has its references resolved, and that a no-break space is kept.

## Impact

- Layers: `adocpdf-asciidoc` only (frameworks ring): `src/inline.rs`,
  `src/parser.rs`, and a new `src/substitutions.rs` that reads a block's `subs`.
  No dependency changes and no layer boundary moves.
- Documents that use the predefined attributes print characters where they
  printed codes. No document that prints correctly today changes.
- Depends on `referenced_character`, added by `fix-attribution-plain-text` on
  this branch.
- Re-opens no decision recorded in the project context.
