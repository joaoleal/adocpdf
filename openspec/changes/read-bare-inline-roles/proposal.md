# Proposal

## Why

A role written as a bare first attribute before quoted text — `[underline]#x#`,
`[x]^y^` — is silently dropped. Asciidoctor reads it as a role, and so does
asciidoc-parser's own HTML output (`<span class="x">`), but the parser's inline
tree leaves the span's `roles` field empty for that spelling and keeps the
value only in the attribute list. The inline mapper reads `roles` alone, so the
role is neither honoured nor reported, breaking "A role that cannot be honoured
is reported, not guessed at".

The gate on `main` found it after #43 merged: the property
`reserved_characters_survive` produced `[\u{fdd0}]^*^`, where the character is a
role name and vanished from the model without trace. Plain ASCII does the same
(`Lead [x]^*^ end.` renders `Lead * end.` and reports nothing). It went unseen on
the pull request because a 256-case property run meets a shape that rare about
one run in twenty (measured: 2 failures in 40 runs).

## What Changes

- A styled span's roles are read the way the parser's HTML renderer reads them:
  the bare first positional attribute (its block style) first, then shorthand
  and `role=` roles, and — when that yields nothing and no id — a
  quote-delimited first attribute verbatim, as Asciidoctor does. A
  space-separated value is several roles. A known role is applied; any other
  is reported by name.
- The property `reserved_characters_survive` is restated to match the
  language: a once-reserved character survives as text exactly where an
  ordinary symbol in its place would, and where neither survives — because the
  position is an attribute, not text — something is reported. The previous
  claim, "every such character reaches the text", is false for ordinary
  characters too, and only held because roles were being dropped.
- The inline mapper's property tests run 8,192 cases instead of proptest's
  default 256, with the measurement recorded beside the setting, as
  `crates/adocpdf-typst/tests/injection.rs` already does.
- AGENTS.md gains a rule: a new or widened property is run deeply
  (`PROPTEST_CASES`) before it merges.
- The counterexample is committed to `proptest-regressions/inline.txt`.

## Non-goals

- Honouring more roles. The honoured set (`underline`, `line-through`, `big`,
  `small`) is unchanged; themes naming their own roles remain tier 5.
- Inline ids. An id on a span is still dropped, as before: nothing can link
  to it yet.
- Raising the case count of the properties in `markup.rs`, `sandbox.rs` or
  `injection.rs`. Each has its own cost profile; this change measures only the
  inline mapper's.
- A scheduled deep property run in CI, or uploading `proptest-regressions/`
  from a failing CI run. Both are worth doing; neither is needed to fix this.
- Changing asciidoc-parser. The disagreement between its `roles` field and its
  own HTML is worth reporting upstream; this change does not wait for it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `inline-formatting`: "Inline roles with typographic meaning are honoured"
  now holds however the role is spelled, and no role is dropped silently.
- `document-rendering`: "Source text is content only" states where a
  once-reserved character goes when it sits in an attribute rather than in
  text — named in the report, as an ordinary character would be — instead of
  claiming it always reaches the text.

## Impact

- Layers: `adocpdf-asciidoc` only (frameworks ring), in `src/inline.rs` and its
  tests. No dependency is added or changed; no layer boundary moves.
- Documents that write `[role]#text#`: a known role is now applied and an
  unknown one now appears in the skipped report. Output changes only for those
  documents; the characterisation corpus contains none.
- Gate time: about 10 s more per inline property in a debug build, run in
  parallel; the cost under coverage instrumentation is measured during apply.
- Re-opens no recorded decision.
