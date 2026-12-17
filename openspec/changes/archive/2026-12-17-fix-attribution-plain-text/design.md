# Design

## Context

See proposal.md for the motivation. The code is in
`crates/adocpdf-asciidoc/src/inline.rs`.

Body text arrives from `asciidoc-parser` 0.31.3 (MIT OR Apache-2.0, unchanged
here) as a tree, and `map_inlines` walks it. A quote's attribution and citation
title, and a title set by `:doctitle:`, have no tree upstream. They arrive as a
string that the parser produced by calling `PlainTextRenderer`, and
`map_plain_text` puts that string into the model as it is.

Everything below was measured on `b35542c` with a throwaway program, and the
Asciidoctor column by rendering the same source with Asciidoctor PDF 2.3.24
(Asciidoctor 2.0.26) and reading the PDF's text.

### Cause 1: the parser never asks our renderer about a reference

| Source | Body text | Attribution (the parser's string is the same) | Asciidoctor PDF, both |
|---|---|---|---|
| `Ann &#167; Bob` | `Ann § Bob` | `Ann &#167; Bob` | `Ann § Bob` |
| `Ann &#xA7; Bob` | `Ann § Bob` | `Ann &#xA7; Bob` | `Ann § Bob` |
| `Ann &amp; Bob` | `Ann & Bob` | `Ann &amp; Bob` | `Ann & Bob` |
| `&lt;b&gt; &quot;q&quot; &apos;` | `<b> "q" '` | as typed | `<b> "q" '` |
| `Ann &hellip; Bob` | as typed | as typed | as typed, with an error |
| `Ann &amp;#167; Bob` | `Ann &#167; Bob` | `Ann &amp;#167; Bob` | `Ann &#167; Bob` |
| `Ann \&#167; Bob` | `Ann &#167; Bob` | `Ann &#167; Bob` | `Ann &#167; Bob` |

In the tree a reference is `CharRef::Entity`, which `Builder::char_ref`
resolves. When the parser turns the tree into a string
(`src/content/inline_builder/fold.rs`, the `CharRef::Entity` arm of
`fold_into_html`) it runs `out.push_str(entity)` and calls no renderer method.
`PlainTextRenderer` does implement
`render_character_replacement(CharacterReference(name))`, and that arm is never
reached. An unquoted attribute value, as in `[quote, Ann &#167; Bob]`, is not
substituted at all, so no renderer sees that one either.

The five named references behave exactly like the numeric ones: right in body
text, as typed in an attribution.

### Cause 2: we write the anchor's id as text

This one is ours, in both paths. `PlainTextRenderer::render_anchor` writes the
reference text, or the id when there is none. The `ParsedNode::Anchor` arm of
`Builder::node` does the same as an unsupported construct's text.

| Source | Body text | Attribution | Asciidoctor PDF, both |
|---|---|---|---|
| `[[ann]]Ann` | `annAnn`, reports `anchor` | `annAnn`, no report | `Ann` |
| `anchor:ann[Ann Smith]Bob` | `Ann SmithBob`, reports `anchor` | `Ann SmithBob`, no report | `Bob` |
| `* [[[ann]]] Ann Smith` in a bibliography | `[ann][ann] Ann Smith`, reports `anchor` | does not apply | `[ann] Ann Smith` |

Asciidoctor PDF's `convert_inline_anchor` emits an invisible destination for a
`:ref` and ignores the reference text, which exists for cross-references to
display. For a `:bibref` it emits the label once. The parser already supplies
that label as ordinary text after the anchor node, which is why we print it
twice.

## Goals / Non-Goals

**Goals:**

- The same reference reads the same in an attribution as in a paragraph.
- Every caller of `map_plain_text` is corrected at once, with no change to its
  signature.
- The new code passes the enforced mutation run: 0 missed, 0 timeouts.

**Non-Goals:**

- Inline structure in attributions. `map_plain_text` still returns one text
  node at most.

## Decisions

### D1: Resolve references in `map_plain_text`, in one pass

`map_plain_text` resolves the references in its string before handing it to the
builder. The text is split at each `&`. If a piece starts with a reference, its
character replaces it; otherwise the `&` and the piece are kept as they are.

Splitting means a resolved character is never looked at again, so `&amp;#167;`
gives `&#167;`. It also gives the loop nothing to control: an iterator over
the pieces always ends, so no mutant can make it hang. `Builder::finish` was
changed for that same reason in #48.

The characters come from the function body text uses. The lookup in
`resolve_character_reference` becomes
`referenced_character(name) -> Option<char>`, and both paths call it. References
are resolved before filling, so `&#10;` becomes a space in both.

*Alternative: match references with a regular expression.* It would add a
dependency to say what one `split` says.

### D2: The renderer keeps writing a plain `&`, so an escape is lost

The string cannot distinguish `&#167;` the author meant as a reference from
`\&#167;` the author escaped. Both arrive as `&#167;`. D1 therefore resolves
both, and an escaped reference in an attribution prints `§` where today it
prints `&#167;`. Asciidoctor PDF prints `&#167;`.

**Decided by the user on 2026-12-17: accept this.** It is a known regression,
taken because a reference in an attribution is ordinary and an escaped one is
only useful when writing about references. The spec states it, a test pins it,
and the inventory tells authors.

Content in a full passthrough (`+++&#167;+++`) is resolved as well. There
Asciidoctor PDF also prints `§`, though our body text prints it verbatim.

*Alternative: have the renderer write `&amp;` for a literal `&`.* This is the
textbook answer, and it does fix the escape. It was prototyped and breaks body
text. The parser uses the same renderer to build the value of every
`:name: value` entry, and those values are later spliced into the body tree:

| Source, with `:co: A & B` or `:u: https://e.com?a=1&b=2` | Today | With `&amp;` |
|---|---|---|
| `Ann {co} Bob` | `Ann A & B Bob` | `Ann A &amp; B Bob` |
| `{u}` | `https://e.com?a=1&b=2` | `https://e.com?a=1&amp;b=2` |
| `image:x.png[{co}]` | `A & B` | `A &amp; B` |
| `[.{co}]#x#` | reports `role "&"` | reports `role "&amp;"` |

It trades a rare fault in attributions for a common one everywhere else.

*Alternative: mark the literal `&` with a private character.* This is structure
travelling in-band, which AGENTS.md forbids, and it would leak through the same
attribute values.

*Alternative: find the attribution in the source and parse it again as its own
document, to get a tree.* This would solve everything in this section and the
next. It means copying the parser's rules for locating an attribution in its
three spellings, and the second parse would lack the document's attributes,
counters and footnote numbers. The parser is the right place for it (see
Upstream).

### D3: Accept only the references the parser accepts

A numeric reference must be `#` and 2 to 5 decimal digits, or `#x` and 2 to 5
hexadecimal digits. That is the parser's own pattern (`ENTITY_NAME` in
`src/content/inline_builder/mod.rs`) and Asciidoctor's. Today
`numeric_character_reference` is looser: it accepts `#X`, any length, and a
sign, because `u32::from_str_radix` parses `+A7`. The parser's pattern filtered
those out before body text reached it. A raw string has no such filter, so the
function checks for itself:

- `&#9;`, `&#1114112;`, `&#XA7;` and `&#+167;` stay as written, as in body text.
- `&#xD800;` is well formed and names no character; `char::from_u32` refuses
  it, and it stays as written. Asciidoctor PDF aborts on it.

Body text cannot change, since every name it passes already fits the pattern.
`&#00;` gives U+0000, as it does in body text today. The engine was checked to
render U+0000, U+000B, U+000C and U+007F without hanging or failing.

### D4: An anchor writes nothing, and the report carries its id

`render_anchor` writes nothing. In body text the anchor becomes an unsupported
construct with no text, named `anchor "ann"`, with the id in `{:?}` form.

The id must move into the report because it leaves the page. Reports of ids on
spans (`id "here"`) use this form, and the spec already says a span's id is
never part of the text. An anchor is the same thing in another spelling. The
reference text is not repeated in the report, as a link's target is not.

Body text belongs in this change. It is the same decision made in two places,
one arm each, and fixing only the attribution would leave the two disagreeing.

A space on each side of an anchor stays (`Ann [[ann]] Bob` has two), as it
already does around a hidden index term.

*Alternative: keep the id on the page in an attribution, since it cannot be
reported there.* That keeps the defect. A report from the renderer is not
possible either: the parser calls it for body text too and gives no location,
so every body anchor would be reported twice.

**Decided by the user on 2026-12-17: an anchor in an attribution may disappear
without a report.** It conflicts with the rule that nothing is lost silently,
so the spec and the inventory say so openly. Attributions already drop roles,
link targets and footnote bodies without a report; the remedy for all of them
is the tree.

### D5: Two properties, checked through the real parser

- **The same in both places.** Text made of references, near-references, digits
  and spaces reads the same from a quote's attribution as from a paragraph, and
  is one text node. The generator leaves out `;;` (a description-list marker)
  and `&lt;` (two of them are read as a cross-reference in body text), since
  each makes the *paragraph* something else.
- **Escaping undoes resolving.** For any text from the existing generator,
  replacing each `&` with `&amp;` and reading it gives the text back, apart from
  trailing whitespace.

A prototype passed both, and the three existing properties, at 50,000 cases.
`cargo mutants` over the functions changed for D1, D3 and D4 reported 15
mutants, 15 caught, none missed and none timed out. `render_anchor` has an empty
body, which cargo-mutants does not mutate.

## Boundaries

- **Injection**: the result of `map_plain_text` is model text and still reaches
  the output only through `markup::string_literal`. A reference can now put
  `"`, `\` or `#` in an attribution, which an author could already type there.
- **Structure in-band**: no structure is read from the string. A reference
  yields one character of text.
- **Sandbox and determinism**: untouched.
- **Dependency direction**: nothing new; the architecture guard sees no change.

## Interaction with `render-document-structure`

That branch calls `map_plain_text` for authors, the revision line and the
appendix caption. Probed on the strings the parser gives for them, D1 corrects
each: `Ann &#167; Bob` becomes `Ann § Bob`, `App &#167; & x A:` becomes
`App § & x A:`, and `Ann & Bob` is unchanged. The signature stays the same, so
either branch can merge first.

One thing to check there. Its design (D6) splits the subtitle from the title's
tree only if both halves equal `main_title()` and `subtitle()`, which are raw
strings. A title holding a reference has `§` in the tree and `&#167;` in the
string, so the comparison fails and the title loses its formatting. Comparing
with `map_plain_text(main_title()).text.plain_text()` fixes that once both are
merged.

## Upstream

Three points for `asciidoc-parser`, recorded here and **not posted**:

1. **The renderer is not asked about a character reference.** `InlineRenderer`
   documents `CharacterReplacementType::CharacterReference(name)` and its HTML
   implementation handles it, but the fold writes `CharRef::Entity` directly.
   Routing it through `render_character_replacement` would leave HTML output
   unchanged and let a custom renderer tell a reference from an escaped one.
2. **An attribution and a citation title have no inline tree.** `QuoteBlock`
   exposes only `attribution()` and `citetitle()` strings. An `_inlines()`
   accessor for each, like `title_inlines()`, would retire `PlainTextRenderer`
   for quotes along with both limits in this change.
3. **An attribution line is split at its first comma, before substitution.**
   Asciidoctor substitutes first and splits at `, `. So `-- Acme,Inc` is one
   attribution in Asciidoctor and an attribution plus a title here, and
   `-- https://e.com[Ann, PhD], Book` gives `https://e.com[Ann` and
   `PhD], Book`.

## Follow-ups found while probing

Not in this change, because the cause differs or the parser must change first:

- **A reference inside an attribute prints as a code in body text.** `{nbsp}`,
  `{rsquo}` and `:co: &#167;` print `&#160;`, `&#8217;` and `&#167;`. The tree
  has a raw `&` followed by the text `#160;`. This one is likely to be met
  often. D1 fixes it in attributions only.
- **Image, button, keyboard, menu and some cross-reference text in body text is
  already escaped by the parser.** `image:x.png[A & B]` prints `A &amp; B`.
- **Nothing inside an attribution is reported or styled**: roles, span ids,
  links, images, footnotes and passthroughs with substitutions. Needs upstream
  point 2.
- **`&nbsp;` is left as written.** Asciidoctor PDF resolves it, as its only
  named reference beyond the five.
- **`<<bio>>` with no such target prints `bio`.** Asciidoctor PDF prints
  `[bio]`.

## Risks / Trade-offs

- [An escaped reference in an attribution changes from right to wrong] → D2.
  Stated in the spec and the inventory, and pinned by a test that fails when
  the parser makes a better answer possible.
- [A document relied on seeing an anchor's id or reference text] → That text
  was never meant to be shown, and the report still names the id.
- [Something downstream matches the report entry `anchor` exactly] → Nothing in
  the workspace does, apart from the tests this change updates.
- [The string's form changes in a later parser version] → The property
  comparing an attribution with a paragraph goes through the real parser and
  fails on an upgrade that changes it.
