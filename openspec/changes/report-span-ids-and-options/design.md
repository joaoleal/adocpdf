# Design

## Context

See proposal.md — Why. The code is `Builder::styled` in
`crates/adocpdf-asciidoc/src/inline.rs`. It reads a span's roles through
`span_roles` and ignores everything else in `Styled::attrs`, with the comment
"An id is deliberately dropped: nothing can link to it yet."

asciidoc-parser 0.31.3 (MIT OR Apache-2.0, unchanged by this change) gives a
styled span `id: Option<CowStr>`, `roles`, and the whole `attrs: Attrlist`.
Probed directly against 0.31.3 (each line: `Styled::id`, `attrs.options()`,
the attributes the list holds):

| Source | `id` | options | attributes |
|---|---|---|---|
| `[#i]#y#` | `i` | — | positional `#i` |
| `[#i.r]#y#` | `i` | — | positional `#i.r` (role `r`) |
| `[id=i]#y#` | `i` | — | named `id=i` |
| `[%o]#y#` | — | `o` | positional `%o` |
| `[x%o]#y#` | — | `o` | positional `x%o` (block style `x`) |
| `[opts=o]#y#` | — | `o` | named `opts=o` |
| `[options="o,p"]#y#` | — | `o`, `p` | named `options=o,p` |
| `[x,y]#z#` | — | — | positional `x`, positional `y` |
| `[,x]#z#` | — | — | positional `x` at position 2 only |
| `[foo=bar]#z#` | — | — | named `foo=bar` |
| `[#i]++text++` | `i` | — | positional `#i`; `passthrough` is `Some` |
| `` [#\u{fdd0}]`©` `` | `\u{fdd0}` | — | positional `#\u{fdd0}` |

Upstream's HTML renderer writes the id as an `id` attribute and drops the
options and every other attribute. Asciidoctor reads only the first
comma-separated piece of a quoted-text attribute list and ignores the rest.
Neither is a model for this renderer, which has no `id` attribute to write
and must report what it does not honour.

Two `Attrlist` facts shape the code:

- Shorthand items (`#`, `.`, `%`) are parsed in the first entry only, and
  `ElementAttribute::shorthand_items()` returns each one with its delimiter,
  bare delimiters already discarded. `ElementAttribute::id()` returns only the
  first `#` item; a second one is otherwise unreachable.
- `ElementAttribute::positional_index` is `pub(crate)`. The first positional
  is identified by `Attrlist::nth_attribute(1)` and compared by address with
  each entry `Attrlist::attributes()` yields.

## Goals / Non-Goals

**Goals:**

- Every entry in a styled span's attribute list is honoured or reported.
- The CI counterexample, and every shape like it, passes
  `reserved_characters_survive` at 50,000 cases.

**Non-Goals:**

- See proposal.md — Non-goals.

## Decisions

### 1. Three report names, alongside `role`

A span's attribute list now reports up to four kinds of thing, each with its
value in `{:?}` form, as roles already are:

- `role "warning"` — unchanged.
- `id "here"` — `Styled::id` first, then every further `#` shorthand item in
  the first entry, then a named `id=` entry; de-duplicated in that order.
- `option "o"` — `Attrlist::options()`, de-duplicated in order. That already
  reads `%` shorthand, `opts=` and `options=`.
- `attribute "…"` — every entry not read as one of the above: a positional
  entry other than the first, a named entry other than `role`, `id`, `opts`
  and `options` (written `name=value`), a second `role=`, `opts=` or
  `options=` entry (upstream reads only the first of each), and a first
  entry that produced no
  shorthand item and was not taken as the quoted fallback role
  (`["q",role=r]` reports `attribute "q"`).

*Alternative: report the whole attribute list once, as `attributes "#i%o"`.*
Simpler, but it would report `[.underline#i]` as a list when the role in it
is honoured, and give the reader the raw source rather than what it meant.

*Alternative: carry the id as text, as `[[id]]` does.* An inline anchor has no
text of its own, so its id is the only thing a reader could see. A span has
text; adding its id to the page would put words there the author did not
write.

*Alternative: `anchor "here"` for the span id, matching `[[here]]`.* The
anchor report names a construct, not a value, and changing it is out of
scope. `id` names what the author wrote.

### 2. Reported after the span's roles, without a frame

Roles open frames around the span's content, so they are reported when they
close. Ids, options and attributes contribute no presentation and enclose
nothing, so they are pushed straight onto the report after the role frames
close. Their order is therefore: what the content reported, the roles, the
ids, the options, the other attributes — fixed by the source, so the report
stays deterministic.

### 3. The quoted fallback says whether it fired

`span_roles` already decides whether the first entry's quoted source becomes
a role. It now returns that decision too, so the first entry is reported as
an attribute only when nothing else read it. Deriving it a second time could
disagree with the first.

### 4. The properties are unchanged

`reserved_characters_survive` and `reserved_characters_create_no_structure`
already state the rule; only the code was wrong. The CI seed goes into
`proptest-regressions/inline.txt` so it runs first on every machine. The
reports carry the character in `{:?}` form, which
`reserved_characters_create_no_structure` already undoes before comparing.

## Risks / Trade-offs

- [Documents with ids on spans get longer skipped reports] → Each line names
  something the output does not do; that is the report's purpose.
- [Upstream starts parsing more shorthand kinds] → Anything it does not read
  as an id, role or option falls through to `attribute`, so a new kind is
  reported rather than lost.
- **Injection boundary**: untouched. An id, option or attribute reaches the
  model only as the text of a skipped-report entry, never as markup or as
  document text. **Determinism**: report order is source order, as above.
  **Sandbox**: untouched.
- **Dependency direction**: nothing new; `adocpdf-asciidoc` already depends
  on `asciidoc-parser`, and the architecture guard sees no change.

## Migration Plan

None.
