# Proposal

## Why

`adocpdf` is pinned to `asciidoc-parser` 0.29, and the 0.31 line is the one
upstream maintains. Dependabot's PR #24 cannot merge as it stands, because 0.31
removes the extension point the AsciiDoc adapter is built on. It also removes
the reason for most of what that adapter does today.

0.29 exposed no inline syntax tree. The adapter got inline structure out
through `InlineSubstitutionRenderer`, a callback that writes into a string, so
structure had to travel *as characters*: Unicode noncharacters
(U+FDD0–U+FDEF) for spans and breaks, HTML entities for `<`, `>` and `&`, and a
decoder that turns the string back into a tree. That encoding is why the guard
refuses any document containing a noncharacter. It is also why the guard
refuses U+E000–U+E003, the parser's own in-band sentinels, which a document
could otherwise forge.

0.31 replaces that pipeline with a structured inline tree. `Content::inlines()`
returns typed nodes (text, styled spans with their roles, character
references, passthroughs, line breaks, and one node per macro family), each
with its own source span. The parser no longer marks its work in-band.
Upstream's own regression suite (`tests/sentinels.rs`) pins that a typed
sentinel is ordinary content.

Three upstream defects that this project works around are also gone in 0.30,
verified against 0.31.3:

- the vertical-tab and form-feed hang;
- the carriage-return-plus-whitespace hang;
- the `image:[alt]` panic and the shorthand `debug_assert!`, which are the two
  entries in `fuzz/known-crashes.toml`.

Each workaround documents its own deletion condition: "when a released
`asciidoc-parser` terminates on these inputs and this workspace has adopted
it". This change is that adoption.

## What Changes

- Upgrade `asciidoc-parser` from 0.29.20 to 0.31.3.
- Map inline content by walking the parser's inline tree directly into the
  model's `InlineNode` tree. **Remove** the noncharacter encoding, the
  `TypesetRenderer`, the string decoder and the entity round-trip. Inline
  structure no longer crosses the boundary as characters at all.
- **BREAKING (input accepted):** documents containing U+FDD0–U+FDEF or
  U+E000–U+E003 are no longer refused. Nothing reads those characters as
  structure any more, so they render as the text they are.
- **BREAKING (input accepted):** documents containing a vertical tab or form
  feed, or a carriage return followed by whitespace other than a line feed, are
  no longer refused. The parser terminates on them.
- An inline image or icon macro with no target (`image:[alt]`) is no longer
  refused as a contained parser failure. It is not a macro at all, as in
  Asciidoctor, so its text renders as written and nothing is reported.
- A passthrough macro with an explicit substitution list (`pass:q[…]`) renders
  the author's text literally and is reported as skipped. 0.31 renders that
  body when it builds the tree, with whichever renderer the parse carries, and
  that output is not content this project can trust.
- Keep panic containment (`parse_without_letting_a_panic_escape`). The spec
  requires it for any upstream failure, not only for the two now fixed.
- Rewrite the `AGENTS.md` rule "Structure is spelled in an alphabet the
  document cannot type" as "Structure never travels in-band", and remove the
  entity-spelling rule that existed only for 0.29's regexes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `document-rendering`: two requirements are replaced, because each has a
  scenario whose outcome reverses ("…is refused" becomes "…renders"), and a
  modified requirement cannot drop a scenario.
  - "Source content cannot alter rendering instructions" becomes "Source text
    is content only". It keeps every obligation, and a character a component
    once reserved now renders as text and creates no structure.
  - "Rendering terminates or refuses, on every input" becomes three narrower
    requirements: "Rendering returns on every input", "A refusal that works
    around a component defect is bounded" (now including that it is withdrawn
    once the defect is gone), and "An abrupt failure in a component is
    contained".
- `inline-formatting`: adds "A passthrough naming its own substitutions keeps
  its text". The existing passthrough requirement is unchanged.

## Non-goals

- **No new inline constructs are honoured.** Links, cross-references, footnote
  bodies, images, keyboard, button and menu macros stay unsupported exactly as
  today. The new tree makes several of them reachable — a footnote node now
  carries its body — and each is a change of its own.
- **Skip reports keep block-level locations.** Every node now carries a precise
  span, and per-construct locations are a worthwhile follow-up, but they change
  report output and are not needed for the upgrade.
- **No change to emission.** `adocpdf-typst`, `markup::string_literal` and the
  "content is never markup" rule are untouched. The model this adapter produces
  keeps its shape.
- **Not re-opening the parser choice.** The context records "WRAP the
  `asciidoc-parser` crate behind a domain port". This change keeps that
  decision and follows the crate forward.

## Layers touched

- **frameworks — `adocpdf-asciidoc`**: almost all of the change.
  `inline.rs` is rewritten around the tree, and `parser.rs` loses three guards
  and its renderer wiring.
- **frameworks (delivery) — `adocpdf-cli`**: tests only. Fixtures asserting the
  removed refusals become fixtures asserting the documents render.
- **Workspace** — `Cargo.toml` and `Cargo.lock` version bump; no new crate, so
  `architecture.toml` is unchanged.
- `adocpdf-core`, `adocpdf-domain`, `adocpdf-shared`, `adocpdf-adapters`,
  `adocpdf-typst`, `adocpdf-host` and `adocpdf-wasm` are not touched.

## Impact

- **Code:** `crates/adocpdf-asciidoc/src/{inline,parser}.rs` and their tests
  (`tests/parser_refusal.rs`, `tests/termination_sweeps.rs`,
  `tests/known_crashes.rs`). Also `fuzz/known-crashes.toml`, plus the
  `inline.rs` property tests and `proptest-regressions/` seeds. Seeds are kept
  and re-run, never deleted.
- **Docs:** `AGENTS.md` ("Two rules that are easy to break"; the mutation
  testing note naming "the inline decoder"), the rationale comment in
  `.github/workflows/mutants.yml` (which keeps `inline.rs` enforced), and
  `docs/asciidoc-support.md`'s "What the sandbox refuses regardless", which
  describes all four refusals.
- **Behaviour:** documents that were refused for the characters or constructs
  above now render. Every other document renders identically. That is the
  regression bar, and the design says how it is held.
- **Dependency:** `asciidoc-parser` 0.31.3, `MIT OR Apache-2.0`, already
  allowed by `deny.toml`. It supersedes Dependabot's PR #24.
