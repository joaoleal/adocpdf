# Proposal

## Why

`adocpdf` is pinned to `asciidoc-parser` 0.31.3. Upstream released 0.32.0 on
2026-12-18. It is a breaking release: a series of renames, opaque types and
`#[non_exhaustive]` enums that upstream makes before 1.0. It also fixes every
upstream defect that this project currently works around or records as an open
problem:

| Upstream issue | What 0.32.0 does | Ours |
|---|---|---|
| #1478 | `QuoteBlock::attribution_inlines()` and `citetitle_inlines()` expose the inline tree | #41 |
| #1479 | a document title with non-ASCII text before an unset attribute no longer trips a `debug_assert!`, and the warning points at the reference | #42 |
| #1480 | `Styled::roles` holds every role the HTML renderer writes, the bare and quoted first entries included | #45 |
| #1488 | a bare `:sectnums:` leaves special sections unnumbered, and reads back as set rather than `all` | #53 |
| #1497 | a counter or a footnote read while looking ahead in a list is evaluated once | #55 |
| #1463 | attribute-table snapshots are shared, so memory no longer grows with attributes times entries | open problem, no issue |

Each was verified against the published 0.32.0 from a scratch binary outside
this workspace (design, *What was verified*).

Upstream released 0.33.0 on 2026-12-19, before this change merged, so the
change goes on to 0.33.0 rather than leaving a second breaking upgrade for
later. 0.33.0 finishes upstream's API cleanup before 1.0 and fixes a set of
parsing differences from Asciidoctor (design §10). It fixes none of our open
issues: #53's remaining difference, a section after `:sectnums:` set inside
an unnumbered one numbered `1.1`, is unchanged, because the numbering code
in `section.rs` changed only in its names.

## What Changes

- Upgrade `asciidoc-parser` from 0.31.3 to 0.32.0, then to 0.33.0, in the
  workspace and in `fuzz/Cargo.lock`, and migrate `crates/adocpdf-asciidoc`
  to its API.
- **Attribution and citation title from the inline tree (#41).** A quote's
  attribution and citation title are mapped from `attribution_inlines()` and
  `citetitle_inlines()`, like any other inline content, instead of from a
  string written by `PlainTextRenderer`. Formatting in them reaches the page
  (`-- *Abraham* Lincoln` sets *Abraham* in bold), an escaped reference on a
  `--` line stays literal, and constructs that are not honoured are reported
  there as in body text. `PlainTextRenderer` stays, for the reads that still
  have no tree upstream: author names and addresses, and a title set with
  `:doctitle:`.
- **Roles from `Styled::roles` (#45).** `span_roles` stops rebuilding the role
  list from the attribute list's source and reads upstream's list.
- **The known debug-build crash is gone (#42).** The
  `[span_slice_debug_assertion]` entry leaves `fuzz/known-crashes.toml`, and
  the test that pinned the refusal asserts instead that the document renders
  in every build profile with the missing attribute reported at the reference.
- **Counters and footnotes in lists (#55)** are counted once. Tests pin the
  values Asciidoctor PDF prints. A counter in a block's attribute line now
  advances once for the block and its text, where Asciidoctor PDF prints the
  same number twice; the user approved keeping ours on 2026-12-19 (design §7).
- **Section numbering (#53)** keeps its own count. The parser now leaves
  special sections unnumbered, but it still numbers what this project numbers
  differently on purpose, and does not number parts or a manual page's special
  sections as Asciidoctor PDF does (design §4). Only the reasons given in
  `numbering.rs` and `parser.rs` change.
- **Memory with many attributes (#1463)** leaves the open problems: 2,000
  entries after paragraphs take about 10 MB rather than about 400 MB. The
  limit of 2,000 attribute entries a document may have, which guarded that
  memory, is removed, as the user approved on 2026-12-19. The other limits
  are unchanged.
- Every `match` on an upstream enum that 0.32.0 marks `#[non_exhaustive]` gains
  a wildcard arm. An inline node kind added upstream is reported and its source
  text kept, rather than failing to compile (design §2).
- **Then 0.33.0.** Upgrade from 0.32.0 to 0.33.0 and migrate to its API: the
  renamed accessors and `WarningKind`, the uniform `InlineRenderer`
  signatures and `render_ui`, `ImageFileHandler` taking an `ImageContext`,
  borrowed attribute values, and the enums and struct variants it marks
  `#[non_exhaustive]` (design §10). A `RawOrigin` the crate cannot name is
  read as text, as upstream advises, and as `Substitution` already is.
- **Parsing fixes in 0.33.0 that can reach the page** (design §10): CRLF line
  endings in verbatim, verse and table cell content; blank lines at the edges
  of verbatim and raw blocks; indentation stripped by the least indent;
  lines and indented blocks after a block attached to a list item; a verbatim
  paragraph attached to an item ending at the next item; a standalone line
  comment; a fenced code block's info string, and `linenums` and language
  precedence on source blocks. Each that changes the corpus or an existing
  test is compared with Asciidoctor PDF 2.3.24. One that moves to the
  reference is committed with its reason; one that would add or remove a
  difference is left out and listed for the user.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `inline-formatting`:
  - "Attribute references resolve" gains a scenario: a reference to an unset
    attribute after non-ASCII text in a title renders and is reported where it
    is.
  - "Escaped and passthrough content is literal" no longer excepts an
    attribution; the one exception left is a title set with `:doctitle:`.
  - "An inline anchor adds nothing to the text": an anchor in an attribution
    is now reported, as in body text.
  - "A reference in an attribution cannot be escaped" is removed and replaced
    by "A reference in a title set by an attribute cannot be escaped", which
    keeps the one place the limit still holds.
  - Adds "A quote's attribution and citation title keep their formatting",
    and "An unquoted attribution is literal", which states what an unquoted
    value has always done.
- `block-constructs`: "What a document counts and defines holds in every list"
  gains scenarios for counters in description-list terms and block titles,
  and footnotes in block titles, inside a list and right after one.
- `document-rendering`: "What a document stands for is bounded" no longer
  refuses a document for its attribute entries, and "What is counted before
  parsing is what the parser takes" no longer counts entries. Both were added
  by `settle-the-default-look-review`, which is not archived yet.

## Non-goals

- **Adopting the parser's section numbers.** Design §4 says why most of
  `numbering.rs` has to stay.
- **Honouring anything new.** 0.32.0 adds `source-language`, `indent` and
  `tabsize` on verbatim blocks, `nowrap`, and more. Any of them that changes
  what this renderer receives is found by the characterisation corpus and
  recorded, but none is newly honoured here.
- **Changing other limits.** 0.32.0 adds `max-attribute-expansion-size`
  (64 MiB) and include budgets. This change leaves them at their defaults,
  and leaves every `--limit` as it is.
- **Closing issues.** #41, #42, #45, #53 and #55 are closed by the user, not by
  this change.

## Layers touched

- **frameworks — `adocpdf-asciidoc`**: the API migration, the attribution
  mapping, `span_roles`, comments in `numbering.rs`, and tests.
- **frameworks (delivery) — `adocpdf-cli`**: tests only — the characterisation
  corpus and end-to-end tests for counters and attributions.
- **Workspace** — `Cargo.toml`, `Cargo.lock`, `fuzz/Cargo.lock`,
  `fuzz/known-crashes.toml`. No new crate, so `architecture.toml`, `deny.toml`
  and `.cargo/audit.toml` are unchanged unless the dependency tree says
  otherwise.
- `adocpdf-core`, `adocpdf-domain`, `adocpdf-shared`, `adocpdf-adapters`,
  `adocpdf-typst`, `adocpdf-host` and `adocpdf-wasm` are not touched.

## Impact

- **Behaviour:** a formatted attribution keeps its formatting; an escaped
  reference in an attribution line or a single-quoted attribution stays
  literal; constructs in an attribution are reported; counters and footnotes
  in lists print the numbers Asciidoctor PDF prints; `= Café {version}` renders
  in a debug build. Everything else renders as before, which the
  characterisation corpus holds, or each difference is committed on its own
  with its reason.
- **Docs:** `AGENTS.md` ("Structure never travels in-band"),
  `docs/asciidoc-support.md`, `docs/asciidoctor-pdf-differences.md`.
- **Dependency:** `asciidoc-parser` 0.33.0, `MIT OR Apache-2.0`, already
  allowed by `deny.toml`. 0.33.0 adds no dependency to 0.32.0's tree.
