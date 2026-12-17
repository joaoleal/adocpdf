# Design

## Context

See proposal.md — Why. The relevant code is `Builder::styled` in
`crates/adocpdf-asciidoc/src/inline.rs`, which opens one frame per entry in
`Styled::roles` and nothing else.

asciidoc-parser 0.31.3 (MIT OR Apache-2.0, unchanged by this change) gives a
styled span three places a role can come from, and its own HTML renderer,
`HtmlRenderer::render_styled` in `src/parser/inline_renderer.rs`, combines them:

1. the first positional attribute's block style
   (`attrs.nth_attribute(1)?.block_style()`), inserted first;
2. `Attrlist::roles()` — shorthand `.role` items and `role=` — which is what
   `Styled::roles` holds;
3. if both are empty and there is no id, `Attrlist::quoted_text_fallback_role`:
   the raw first positional, up to the first comma, trimmed, quotes included.

Verified by probing 0.31.3 directly (each line: `Styled::roles`, block style,
upstream HTML class):

| Source | `roles` | block style | HTML class |
|---|---|---|---|
| `[x]#y#` | `[]` | `x` | `x` |
| `[x y]#z#` | `[]` | `x y` | `x y` |
| `[x.y]#z#` | `[y]` | `x` | `x y` |
| `[.a.b]#z#` | `[a, b]` | — | `a b` |
| `[x,role=r]#z#` | `[r]` | `x` | `x r` |
| `[x#i]#z#` | `[]`, id `i` | `x` | `x`, id `i` |
| `["q"]#z#` | `[]` | — | `"q"` |
| `["q",role=r]#z#` | `[r]` | — | `r` |
| `[#i]#z#` / `[%o]#z#` / `[ ]#z#` | `[]` | — | none |

Source 3 is `pub(crate)`, and so is the `value_is_quoted` it relies on. The
public `Attrlist` does implement `HasSpan`, and its span is the attribute list's
source without brackets (`"q"` above), which is enough to reproduce it.

## Goals / Non-Goals

**Goals:**

- The mapper's role list equals the class list upstream's HTML would emit, for
  every row above.
- The inline properties run enough cases to meet a one-in-five-thousand shape
  most of the time.

**Non-Goals:**

- Reading ids or options; see proposal.md — Non-goals.

## Decisions

### 1. Mirror upstream's HTML derivation, not Asciidoctor's directly

The mapper builds its role list as upstream's `render_styled` does: block style,
then `Styled::roles`, then the quoted fallback when both are empty and the span
has no id (`Styled::id`). Each entry is split on whitespace, since an HTML
class attribute of `x y` is two classes and Asciidoctor's role value is a
space-separated list.

*Alternative: reimplement Asciidoctor's `parse_quoted_text_attributes`.* It
treats the whole first positional as the role unless it starts with `.` or `#`,
so `[x.y]` would be one role `x.y` in Asciidoctor but `x` and `y` upstream.
Following upstream keeps the mapper agreeing with the parser it reads, and means
one source of truth for where a role ends; a divergence from Asciidoctor is the
parser's to fix.

*Alternative: render the span through the HTML renderer and read `class`.* That
is folding the tree to a string and reading structure back out of it, which
AGENTS.md forbids.

The quoted fallback is detected from the attribute list's own source: the
first comma-separated piece, trimmed, begins with `"` or `'`. That reproduces
`value_is_quoted` for the first positional, and uses only public API.

### 2. Restate the survival property by comparison, not by count

`reserved_characters_survive` currently asserts that every once-reserved
character typed reaches the model's text. That is false for any character in an
attribute position — `[x]^*^` loses its `x` from the text too — and only held
while roles were being dropped. Stated correctly, the claim is that a
once-reserved character is treated exactly like an ordinary one:

- map the source as written and with each once-reserved character replaced by a
  stand-in symbol the generator never produces (U+2042, ASTERISM: printable,
  punctuation, neither a word character nor a space);
- the number of once-reserved characters reaching the first tree's text equals
  the number of stand-ins reaching the second's;
- and if any once-reserved character is missing from the text, the skipped
  report is not empty.

This is not weaker than the old claim. The old claim was a stronger statement
that is false of the language; the new one is exactly the rule the spec now
states, and the counterexample would still fail it before the fix — the role
was dropped *and* nothing was reported.

The sibling property, `reserved_characters_create_no_structure`, compares the
skipped reports of the typed and the substituted source as strings. Once a role
can be named by a once-reserved character, the two reports differ by exactly
that character (`role "\u{fdd0}"` against `role "\u{f8ff}"`). Found during
apply; the comparison now applies the same substitution to the typed reports,
in both spellings a report can hold the character in — itself, and the escape
a `{:?}`-formatted name writes. The shapes are still compared unchanged.

*Alternative: exclude `[` from the generator.* That stops the property from
ever exploring attribute lists, which is where this bug was. Rejected.

### 3. 8,192 cases for the inline properties

Measured on this machine in a debug build: 256 cases ≈ 0.45 s, 4,096 ≈ 4.9 s
per property — about 1.2 ms a case, linear. The counterexample appeared after
about 1,200 cases at 20,000, and in 2 of 40 default runs, so its shape occurs
roughly once in 5,000. At 8,192 cases a shape that rare is met on about 80% of
runs, for about 10 s per property. The three properties run on parallel test
threads.

Set with `#![proptest_config(ProptestConfig::with_cases(8192))]` in the
`properties` module, with the measurement in a comment, as `injection.rs` does.
`PROPTEST_CASES` still overrides it for a deep run. The cost under the coverage
job's instrumentation is not yet measured (unverified); task 3 measures it and
lowers the count, recording why, if it adds more than a minute.

### 4. A deep-run rule in AGENTS.md

A sentence in "Three instruments that are not in the gate", after the
`proptest-regressions/` paragraph: a property that is new, or whose generator
is widened, is run with `PROPTEST_CASES` in the tens of thousands before it
merges. #43 widened this generator and nobody did; it would have found this.

## Risks / Trade-offs

- [The fallback heuristic disagrees with upstream on some quoted form] → It
  reads the same source upstream reads; tests pin `["q"]`, `['q']` and
  `["q",role=r]` against the table above.
- [Upstream changes `Styled::roles` to include the block style] → Roles would be
  read twice. The mapper de-duplicates the combined list, keeping first
  occurrence, which is also what a class attribute means.
- [Gate slower] → Measured and bounded in task 3.
- **Injection boundary**: untouched. A role name reaches the model only through
  `InlineStyle::from_role` (a closed match) or as the text of a skipped-report
  entry; neither is markup. **Determinism**: the role order is the source
  order, as before. **Sandbox**: untouched.
- **Dependency direction**: nothing new; `adocpdf-asciidoc` already depends on
  `asciidoc-parser`, and the architecture guard sees no change.

## Migration Plan

None. Documents using `[role]#text#` gain the role or a report line.
