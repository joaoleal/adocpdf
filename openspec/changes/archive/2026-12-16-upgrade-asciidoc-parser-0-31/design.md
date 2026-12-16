# Design

## Context

See `proposal.md` for motivation. The adapter today has three layers between
the parser and the model, all in `crates/adocpdf-asciidoc`:

1. **Input guards** (`parser.rs`): `refuse_input_that_would_not_terminate`
   (VT/FF), `refuse_input_with_an_unterminating_carriage_return`,
   `refuse_input_that_could_forge_structure` (U+FDD0–U+FDEF, U+E000–U+E003).
   Then `parse_without_letting_a_panic_escape` wraps `Parser::parse`.
2. **An encoder** (`inline.rs`, `TypesetRenderer`): an
   `InlineSubstitutionRenderer` that writes spans, breaks and unsupported
   constructs into the parser's output string as noncharacters. It writes
   `<`, `>` and `&` as entities, because 0.29's later regexes match those
   spellings.
3. **A decoder** (`inline.rs`, `decode*`): turns that string back into an
   `InlineNode` tree, applying `SoftBreaks` (fill, keep or preserve newlines)
   and tidying spaces around hard breaks.

`parser.rs` reads every piece of inline content through
`Content::rendered()`, which 0.31 renames to `rendered_html()`. That covers
simple blocks, admonitions, quotes, verbatim blocks, list terms and titles.

### Why 0.31.3 and not 0.31.2

The plan first targeted 0.31.2. Implementation found that, in 0.31.2, a section
heading's inline tree and the document title's inline tree are crate-private:
`section_title_content()` is `pub(crate)`, and only the rendered string is
public. Reading either would have needed a string renderer, which is the in-band
encoding this change removes. 0.31.3, published 2026-12-15, makes both public
(upstream #1418, #1419). Every fact below was re-checked against 0.31.3, where
its inline AST, char-ref, styled-node and inline-renderer types are unchanged
from 0.31.2 apart from comments.

### What was verified against 0.31.3, and how

Each fact below was checked in this session against the published crate source
(`~/.cargo/registry/src/*/asciidoc-parser-0.31.3`), or by running it from a
scratch binary outside this workspace.

- `Content::inlines() -> &[InlineNode]` exists. Every parse builds it, and it
  is canonical: `rendered_html()` is a fold of it (`content/content.rs:648`).
- Every inline read `parser.rs` makes has a public tree, with one exception
  (Decision 7):
  - paragraph, admonition, quote and verbatim bodies: `Content::inlines()`;
  - a list term: the `DefinedTerm` marker's `term: Content`;
  - a block title: `IsBlock::title_content()`;
  - a section heading: `SectionBlock::section_title_inlines()`;
  - the document title: `Header::title_inlines()`.
- **The exception:** a quote's attribution and citation title.
  `QuoteBlock::attribution()` and `citetitle()` return `&str` only. For the
  block-attribute form, the value is taken from the attribute list as is. For
  the paragraph and Markdown forms, it is rendered with the parse's configured
  renderer (`blocks/quote.rs:680-729`).
- `InlineNode` variants: `Text`, `CharRef`, `Raw`, `Styled`, `Ref`, `Image`,
  `Footnote`, `Anchor`, `Ui`, `IndexTerm`, `Callout`, `Stem`, `LineBreak`.
  Each carries a `Span`.
- `Styled` carries `variant` (`Strong`, `Emphasis`, `Code`, `Mark`,
  `Superscript`, `Subscript`, `DoubleQuote`, `SingleQuote`, `Unquoted`),
  `roles`, `id` and `children`.
- A **deferred** form, one the builder does not structure, stays in the tree as
  the author's source text in a `Text` node, not as HTML
  (`content/inline_builder/mod.rs`, "What defer means").
- **The exception is `pass:<subs>[…]`.** Its body is rendered at *build* time
  with the parse's configured renderer and stored in `Raw.value`, with the
  author's text in `PassthroughOrigin::source_text`
  (`passthrough_step.rs:918-945`). With the default renderer, that value is
  HTML.
- `CharRef::Replacement` values carry the HTML renderer's zero-width spaces:
  `"\u{2026}\u{200b}"` and `"\u{2014}\u{200b}"` (`char_replacements.rs:530,
  542`). The current renderer deliberately emits neither.
- The parser no longer marks work in-band with U+E000–U+E003. Upstream's
  `tests/sentinels.rs` pins "a typed sentinel is ordinary content". One escaped
  placeholder pair (U+0096/U+0097, escaped by U+E005) survives inside
  attribute-list tokenising, and every reader unescapes it.
- **Termination:** every string of length 0–4 over
  `{CR, LF, TAB, SP, 'a', VT, FF}` parses: 2,801 inputs, 0 over 5 s, 0 panics
  (re-run on 0.31.3 in a debug build, together with the four crash samples
  below: 2,805 inputs, none hung, none panicked).
  The ten named reproducers from the current guards' docs all return.
- **Panics:** `image:[]\u{2}]`, `image:[alt]` and the shorthand
  `debug_assert!` sample all parse without panicking, in a debug build. A
  targetless `image:[alt]` is not recognised as a macro at all, as in
  Asciidoctor: it stays as literal text and nothing is reported (found
  during apply; the plan first assumed it would be reported).
- Licence: `MIT OR Apache-2.0`.

**Unverified:** that Typst compiles a string literal containing a noncharacter
or U+E000–U+E003. `markup::string_literal` passes them through unescaped (it
escapes only quotes, backslashes and control characters). Task 2.1 verifies this
end to end before any refusal is removed.

## Goals / Non-Goals

**Goals:**

- Inline structure crosses from parser to model **as a tree**, never as
  characters in a string.
- Every document that renders today renders to byte-identical Typst markup
  afterwards, except where `specs/` says otherwise. Task 1.1 makes that
  checkable *before* the upgrade.
- No test is deleted to get a green run. A test asserting a refusal that the
  specs withdraw is rewritten to assert the new outcome.

**Non-Goals** (design-level, beyond the proposal's):

- No snapshot-testing crate. The characterisation corpus is compared with
  `std` alone, as `tests/known_crashes.rs` already does with its TOML.
- `SoftBreaks` and `tidy_around_breaks` are kept as they are. They operate on
  the model, not on the encoding.

## Decisions

### 1. Walk `Content::inlines()`; the renderer is not how inlines are read

**Chosen:** a recursive mapper,
`map_inlines(&[asciidoc_parser::inlines::InlineNode], SoftBreaks) ->
DecodedInline`, replacing `TypesetRenderer` and `decode*`. It keeps the public
shape of `DecodedInline`, so `parser.rs`'s `inline*` helpers change only in
their argument.

**Alternative — port `TypesetRenderer` to `InlineRenderer` and keep the
encoding.** Rejected. It keeps the in-band alphabet, the guard it needs, the
entity round trip and the decoder, all to rebuild a tree the parser now hands
over. It would also make the fold the only consumer of a renderer upstream now
treats as secondary to the tree.

**Alternative — `render_with()` our own renderer.** Rejected for the same
reason: it is a fold back to a string.

Consequence: no inline in the model is read from a renderer's output, with
one exception. Quote attribution and citation title have no tree, and
Decision 7 reads them through a plain-text renderer registered with
`Parser::with_inline_renderer`. That renderer also produces `Raw.value` for
`pass:<subs>[…]`, which Decision 3 does not read.

### 2. The mapping, node by node

| 0.31 node | Model |
|---|---|
| `Text { value }` | text (fed through the existing `SoftBreaks` fill/keep/preserve) |
| `CharRef::Special(c)` | `c` |
| `CharRef::Replacement(s)` | `s` with every U+200B removed |
| `CharRef::Entity(name)` | `resolve_character_reference` as today; unresolvable names kept as `&name;` |
| `Raw`, `source_text: None` | `value` as text, whatever its `RawForm` |
| `Raw`, `source_text: Some(t)` | unsupported `"passthrough with substitutions"`, text `t` (Decision 3) |
| `Styled` | variant → style (`Strong`, `Emphasis`, `Code`→`Monospace`, `Mark`→`Highlight`, `Superscript`, `Subscript`); `DoubleQuote`/`SingleQuote` → curly quotes around children; `Unquoted` → children. Then each role wraps outward, in order, exactly as `render_quoted_substitution` does today: `InlineStyle::from_role` or unsupported `role "x"` |
| `LineBreak` | `InlineNode::LineBreak` |
| `Ref` (link) | unsupported `"link"`, text = children's text, else `target` |
| `Ref` (xref) | unsupported `"cross-reference"`, text = children's text, else `target` |
| `Image` | unsupported `"inline image"` / `"icon"` (by `is_icon`), text = `alt` |
| `Anchor` | unsupported `"anchor"`, text = reftext's text, else `id` |
| `Footnote` | unsupported `"footnote"`, text = `[number]`, else `id` (body not rendered — proposal non-goal) |
| `IndexTerm` | unsupported `"index term"`, text = children's text if `visible`, else empty |
| `Ui` | unsupported `"keyboard shortcut"` (keys joined `+`), `"button"`, `"menu selection"` (joined `" \u{25b8} "`) |
| `Callout` | unsupported `"callout"`, text = `number` |
| `Stem` | text = `value`, no structure (as `AsciiMath`/`LatexMath` quotes are today) |

Where this table and the characterisation corpus (task 1.1) disagree, **the
corpus wins**. The table is a reading of 0.29's renderer, and the corpus
records what that renderer actually produced. One case is known to need the
corpus: an image with no `alt`. 0.29 handed the renderer a derived alt, and
whether 0.31's `alt: None` needs the same derivation is settled by the
corpus's image fixtures.

`InlineNode` is matched **exhaustively, with no wildcard arm**, and the crate
is pinned to an exact version (`=0.31.3`). A future upstream variant is then a
compile error, not a silent drop.

### 3. `pass:<subs>[…]` is reported, and its source text kept

Its `value` was produced by the parse's renderer, so it is HTML, and there is
no node tree for it. Re-parsing `source_text` as a fragment would need a second
`Parser::parse` with a synthetic document, and it would give different
attribute and counter state. The spec (`inline-formatting`) settles it: the
author's text, reported as skipped. No test covers `pass:q` today (verified by
search), so this pins previously untested behaviour rather than changing
tested behaviour.

### 4. Withdraw the three source guards; keep panic containment

`refuse_input_that_would_not_terminate`,
`refuse_input_with_an_unterminating_carriage_return` and
`refuse_input_that_could_forge_structure` are deleted with their constants.
`is_reserved_marker`, `is_parser_sentinel`, the marker constants and the
`numeric_character_reference` refusal of those ranges go with them: nothing
reads those characters as structure any more.

`parse_without_letting_a_panic_escape` stays (spec: "An abrupt failure in a
component is contained"). Its error text is rewritten: the two causes it names
are fixed upstream. With no known panicking input left, it is tested by
extracting the `catch_unwind` into a small generic function, `contain(origin,
|| …)`, that a unit test drives with a closure that panics. That is a fake, not
a coverage exclusion.

`fuzz/known-crashes.toml` is emptied of both entries. Its test's count
assertion moves from 2 to 0 deliberately, which the test's own message asks
for ("adding a third is a real decision and should update this count
deliberately"). Removing an entry because upstream fixed it is the outcome the
file's header describes.

### 5. A characterisation corpus taken before the upgrade

Task 1.1 runs on 0.29.20, before any other change:

- **Input:** the three `tests/fixtures/*.adoc` files, plus one document per
  inline construct in the mapping table (including `image:x.png[]` with no
  alt, every `Ui` form, every `CharRef` kind and both quote kinds), plus
  verbatim, verse and list-term content.
- **Output:** for each input, the emitted Typst markup and the skip report,
  written as plain files under `crates/adocpdf-cli/tests/characterisation/`.
- **Test:** compare with `assert_eq!`. On mismatch, write `*.actual` beside the
  expected file for diffing. Never overwrite the expected file.

After the upgrade the corpus must match byte for byte. A difference is either a
defect or a behaviour change the specs authorise. Each authorised difference is
committed as its own expected-file change, with the reason in the commit body.

This is what makes "every other document renders identically" a test rather
than a claim.

### 6. Property tests move from the decoder to the mapper

They stay in `inline.rs`, so `proptest-regressions/inline.txt` keeps applying
and all six saved seeds replay. The strategy widens to include U+FDD0–U+FDEF
and U+E000–U+E003, which it previously excluded only because the guard refused
them. The properties become:

- **Reserved characters create no structure** (metamorphic): parse `s`, and
  `s` with every such character replaced by `x`. The two models have the same
  node shapes.
- **Reserved characters survive:** each one typed appears in the model's text.
- **No markup leaks from a construct:** model text contains `<` only where the
  source does, or where the source has an entity that resolves to it.

`.github/workflows/mutants.yml` keeps `inline.rs` enforced. Its rationale
comment is reworded from "treating a marker as content, or content as a marker"
to "mapping a node to the wrong structure, or source text to any structure".

### 7. Quote attribution and citation title: a plain-text renderer, for now

These two are the only inline reads with no public tree in 0.31.3 (see the
verified facts). With no renderer configured, 0.31.3 hands back HTML for the
paragraph and Markdown quote forms, and HTML must not reach the model.

**Chosen (interim):** register a `PlainTextRenderer` with
`Parser::with_inline_renderer`. It writes every construct as its plain text:
special characters as themselves, replacements without U+200B, styled spans as
their children, macros as their visible text. It writes no tags, no entities
and no markers. `attribution()` and `citetitle()` are then plain text, and
reach the model as a single text node.

- **Cost:** bold and italic inside a paragraph-form or Markdown-form
  attribution are lost. No test or spec scenario covers that formatting, and
  the block-attribute form never had it.
- **Side benefit:** a `pass:<subs>[…]` body's build-time value is plain text
  rather than HTML. Decision 3 still reports it, and uses `source_text`.
- **Not an in-band encoding:** the renderer emits nothing a reader parses
  back, so there is no alphabet to forge and no guard to keep.

**Rejected:**
- a marker-encoding renderer for these strings, which would revive the
  reserved alphabet and its guard;
- re-parsing the attribution in a throwaway parse, which would see different
  attribute state;
- reading the HTML back, which would trust renderer markup.

**Exit:** a feature request upstream (asciidoc-rs/asciidoc-parser#1478) asks for `QuoteBlock::attribution_inlines()`
and `citetitle_inlines()`, mirroring the `section_title_inlines()` and
`title_inlines()` accessors added in 0.31.3. When a release has them,
the attribution moves to the tree mapper, the renderer is deleted, and the
corpus shows formatting returning.

### Dependency direction and the guard

No new crate and no new edge. `asciidoc-parser` stays confined to
`adocpdf-asciidoc`, and `architecture.toml` is unchanged. The bump is
`asciidoc-parser = "=0.31.3"` in `[workspace.dependencies]`, exact for the
reason in Decision 2. `cargo deny` already allows `MIT OR Apache-2.0`.

### Boundaries touched

- **Injection:** the inline boundary changes shape: structure comes from typed
  nodes, and text from node values. `markup::string_literal` remains the only
  path to output, and is untouched. Newly admitted characters (noncharacters,
  U+E000–U+E003, VT, FF) reach it as text. Task 2.1 verifies Typst accepts them.
- **Sandbox:** none. The `image_uri` and `icon_uri` overrides disappear with
  the renderer, and nothing in the mapper reads a file. The default renderer
  runs only for `pass:<subs>` bodies, which are discarded. It also cannot read a
  file. Verified in the 0.31.3 source:
  - the crate's only `std::fs` calls are in the `#[cfg(test)]` snapshot module;
  - images are read only through an `ImageFileHandler` registered with
    `Parser::with_image_file_handler`, which this adapter never calls;
  - even then, a read happens only when `safe_mode < SafeMode::Secure` and
    `data-uri` is set (`parser/inline_renderer.rs:971`).

  The adapter keeps `SafeMode::Secure`.
- **Determinism:** unchanged. No map iteration is introduced, and the
  reference time is still injected.

## Risks / Trade-offs

- [A 0.29 behaviour the corpus does not exercise changes silently] → The corpus
  includes one document per mapped node kind. The existing ~236 adapter and CLI
  tests (105 in `adocpdf-asciidoc`, 131 in `adocpdf-cli`) still run, and any
  that fail are diagnosed, never deleted.
- [Upstream's tree is "coarser" for deferred forms] → Deferred forms are the
  author's text in `Text` nodes, the same literal reading 0.29 gave them, so
  coarseness cannot introduce markup.
- [A new upstream panic appears] → Containment is kept, and the weekly fuzz job
  still runs `parse_plan_emit` against 0.31.3. The known-crashes record starts
  empty and grows only by deliberate entries.
- [Typst rejects a newly admitted character, or sets it wrongly] → Task 2.1 tests it
  before the guards go. If Typst rejects one, the spec's "bounded refusal" rule
  applies and that character is refused with a stated reason. That would be a
  spec change, raised with the user rather than made silently.
- [The rewritten `AGENTS.md` rule loses its teeth] → The replacement rule names
  the property tests that enforce it, as the current one names the guard.

## Migration Plan

Single PR, superseding Dependabot's #24 (closed with a pointer once merged).
Rollback is reverting that PR: the lockfile, adapter and guards return
together, and no data or persisted format is involved.

## Open Questions

None that affect the specs or tasks. The alt-text derivation for an image with
no alt is settled by the corpus, not by a decision.
