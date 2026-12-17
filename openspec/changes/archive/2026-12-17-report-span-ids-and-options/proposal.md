# Proposal

## Why

An id on a span, as in `[#anchor]#text#`, is dropped and nothing is reported.
The same is true of an option (`[%option]#text#`) and of any other part of a
span's attribute list that is not a role: a second positional value
(`[x,y]#text#`), a named attribute (`[foo=bar]#text#`), and a quoted first
value once another role is present (`["q",role=r]#text#`). Each disappears
from the output and from the skipped report together.

The gate on pull request #46 found it. The property
`reserved_characters_survive` produced `` [#\u{fdd0}]`©` ``: the character is
the span's id, and it vanished without a report. That breaks the
`document-rendering` scenario "A once-reserved character in an attribute is
treated as any other", which says such a character is "never dropped without
the construct holding it being reported". Plain ASCII does the same:
`Lead [#here]#x# end.` renders `Lead x end.` and reports nothing.

The previous change, `read-bare-inline-roles`, made every role reported or
honoured, and recorded ids as a deliberate non-goal: "nothing can link to it
yet". That reasoning is sound for honouring an id and does not hold for
hiding one. An inline anchor written `[[here]]` has always been reported, and
a span id is the same thing spelled differently.

## What Changes

- An id on a styled span is reported as `id "here"`, however it is written
  (`[#here]`, `[id=here]`, or a second `#` shorthand). The span's text is set
  as before; the id does not become text.
- Each option on a styled span is reported as `option "o"`, however it is
  written (`[%o]`, `[opts=o]`, `[options="o,p"]`).
- Every other part of a styled span's attribute list that is not read as a
  role, id or option is reported as `attribute "…"`, written as the parser
  read it: a positional value as its value, a named one as `name=value`.
- The same applies to a passthrough with an attribute list in front of it
  (`[#here]++text++`), which the parser hands over as a styled span.
- The `inline-formatting` scenario "An attribute list naming no role reports
  none" changes: an id or option is now reported, though never as a role.
- The counterexample from the CI run is committed to
  `proptest-regressions/inline.txt`.

## Non-goals

- Honouring ids. Nothing in the output can link to one until
  cross-references are honoured (tier 3), and the inline anchor `[[id]]` stays
  reported in the same way.
- Honouring options. AsciiDoc defines none for a span.
- Changing what a role is, or which roles are honoured.
- Attribute lists on constructs that are themselves reported (links, images,
  macros): the construct is reported whole, so nothing in it goes silently.
- Block attribute lists. Their ids, roles and options are a separate tier-2
  row in the support inventory.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `inline-formatting`: "Inline roles with typographic meaning are honoured"
  no longer says an id or option goes unreported, and a new requirement says
  every part of a span's attribute list is honoured or reported.

## Impact

- Layers: `adocpdf-asciidoc` only (frameworks ring), in `src/inline.rs` and
  its tests. No dependency is added or changed; no layer boundary moves.
- Documents that put an id, an option or an extra attribute on a span gain a
  line in the skipped report. The rendered text does not change.
- Re-opens no decision recorded in the project context. It reverses one
  non-goal of `read-bare-inline-roles` (ids dropped silently), for the reason
  given above.
