# adocpdf

Renders AsciiDoc to PDF, in Rust, with Typst embedded as the layout engine.

adocpdf sets a document in Asciidoctor PDF's default look: the same fonts,
sizes, colours and spacing, with each line ending where Asciidoctor PDF ends
it. It reads Asciidoctor PDF's YAML themes and their fonts unchanged, and
[`docs/theming.md`](docs/theming.md) says which keys it honours. It needs no
Ruby. Every known difference from Asciidoctor PDF is in
[`docs/asciidoctor-pdf-differences.md`](docs/asciidoctor-pdf-differences.md):
those kept on purpose, each approved, and the defects still to fix. Tables,
images, includes and cross-references are not rendered yet.

It renders inline formatting, the common block constructs and lists. Most of
the AsciiDoc language is still ahead of it, though —
[`docs/asciidoc-support.md`](docs/asciidoc-support.md) says exactly which parts,
construct by construct, and that file is checked by a test rather than
maintained by hope.

## What works today

```bash
adocpdf book.adoc book.pdf
```

- Document title, section headings (nested), paragraphs. A `[discrete]` heading
  is set as a heading and takes no part in the section hierarchy.
- **The document header** as Asciidoctor PDF sets it: an article prints its
  title, and a title page the subtitle, authors and revision too. A book has a
  title page and an article may ask for one. What it says of the authors is
  [configurable](docs/asciidoc-support.md#settings-of-the-whole-document).
- **Page numbers** at the foot of the page, counted from the body, with the
  pages before it in roman. The document can count from elsewhere, or leave the
  footer out.
- **Books**: `:doctype: book` gives the document a title page, parts above its
  chapters, and a new page for each of them. Numbered chapters and parts read
  `Chapter 1. Title` and `Part I: Title`, in words the document can change.
- **A table of contents**: `:toc:` lists the sections with their page numbers,
  at the top, after the preamble or where `toc::[]` is, as deep as `toclevels`
  says.
- **Inline formatting**: bold, italic, monospace, superscript, subscript and
  highlight, nested to any depth, plus curved quotes, em dashes, ellipses,
  arrows and the other character replacements. Attribute references resolve;
  an undefined one is reported rather than silently emptied. The roles the
  language gives a typographic meaning are honoured — `[.underline]`,
  `[.line-through]`, `[.big]` and `[.small]` — and compose with the styles
  above.
- **Blocks**: literal, listing, source and fenced code blocks set verbatim in a
  monospace face; all five admonitions in both their forms; quotes and verses
  with attribution; examples, sidebars and open blocks, nested; thematic and
  page breaks; block titles; comments.
- **Lists**: unordered, ordered and description lists, nested, with
  continuation. A list may declare its marker shape (`[circle]`, `[square]`,
  `[disc]`) or the number it counts from (`[start=4]`); a description list may
  be set horizontally (`[horizontal]`) or as questions and answers
  (`[qanda]`); and `* [x]` / `* [ ]` render as a checklist whose markers show
  what is done.
- **Paragraph presentation**: `[.text-left]`, `[.text-center]`, `[.text-right]`
  and `[.text-justify]` set one paragraph without touching the ones around it,
  and `[.lead]` sets an opening passage apart from body text.
- The look of Asciidoctor PDF's default theme: its fonts, sizes, colours,
  spacing, title page, contents and footer, and the boxes and rules of code,
  quotes, admonitions, examples, sidebars and lists.
- Your own theme and fonts, written as for Asciidoctor PDF: `--theme`,
  `pdf-theme`, `pdf-themesdir` and `pdf-fontsdir` find them as it does, and
  a theme can extend another. [`docs/theming.md`](docs/theming.md) says how,
  and what each key does here.
- Per-section themes: a section can declare any theme, `[theme=wide]` and
  `[theme=large-print]` among those that ship, and the section plus everything
  nested inside it renders under that theme.
- A theme that changes the **page**, in its size or its colour, starts a new
  page; one that changes only **typography** does not. That distinction is
  deliberate and tested.
- **Lines end where Asciidoctor PDF ends them.** Each line is filled in turn,
  justified or not, and ends only where the reference can end one: at a space,
  after a hyphen, at a soft hyphen or a zero-width space. A run of spaces or
  tabs in prose is one space, as there. A word wider than the
  place it is in, the page's text, a list item, a box or a column, is
  divided between its letters at that place's edge. Widow and orphan avoidance is
  on. Source wrapping does not reach
  the page: hard-wrap your `.adoc` however you like and the same prose comes out
  the same, because a newline inside a paragraph is the editor's and not the
  author's. A `+` marker and a verse block still break where they say.
- Reproducible output: `--date YYYY-MM-DD` makes the same source produce
  byte-identical bytes on every run and every machine.
- Everything read or written is confined to a project root, judged by where a
  path *resolves* — traversal, absolute paths and outward symlinks are all
  refused alike.
- Unsupported constructs are skipped and reported by name and source location,
  never silently dropped and never fatal. An unsupported *inline* construct
  still puts its text on the page, so a sentence never loses a phrase; an
  unsupported *block* is reported rather than re-flowed into the text around
  it. A role outside the honoured set is reported by name and its text still
  rendered: a role is a stylesheet class by origin, and there is no stylesheet
  here to say what `[.warning]` should look like.

```
adocpdf <INPUT> <OUTPUT> [--project-root DIR] [--date YYYY-MM-DD]
        [--theme NAME|FILE] [--limit NAME=VALUE]...
```

`--limit` sets one of the limits on what a render may cost, such as
`--limit reference-growth=2MiB`; `adocpdf --help` lists them all with their
defaults, and [`docs/theming.md`](docs/theming.md#limits) says what each
bounds. A refusal or report of a limit names the option that raises it.

## What does not work yet

**[`docs/asciidoc-support.md`](docs/asciidoc-support.md) is the list**, one row
per construct the AsciiDoc language defines, saying whether this renderer
honours it, and which later change will. It is not prose that drifts: the rows
are read by a test that renders each sample and checks the claim, so a row
cannot say "honoured" without the renderer honouring it.

**[`docs/asciidoctor-pdf-differences.md`](docs/asciidoctor-pdf-differences.md)
lists where the page differs from Asciidoctor PDF's** although the construct is
honoured: what is kept on purpose, with the approval for each, and what is a
defect still to fix.

The headline gaps, all scheduled there:

- **Tables, cross-references, footnote bodies, images and includes.** The
  parser hands all of them over fully structured; rendering them is scheduled
  work, not a parsing problem.
- **No incremental rendering.** The whole document is recompiled every time.
  Whether partial *PDF* regeneration is achievable at all — as opposed to SVG
  preview of visible pages — is still an open question. A change to one word
  can move every later line of its paragraph, and every page after it.
- **No WASM build.** `adocpdf-wasm` compiles but is empty. Whether the Typst
  dependency tree builds for `wasm32-wasip1` is untested.

Two things are recorded there as never coming: audio and video blocks, and
docinfo. A page cannot play sound, and there is no HTML head to inject into.

## Building

Requires the toolchain pinned in `rust-toolchain.toml` (1.97.1). `rustup` will
fetch it automatically, including the `llvm-tools-preview` component that
coverage needs.

```bash
cargo build --workspace
cargo run -p adocpdf-cli -- book.adoc book.pdf
```

### The quality gate

Run it before considering any change done:

```bash
scripts/ci/gate.sh
```

Its eighteen jobs need tools that do not ship with the toolchain:

```bash
cargo install cargo-llvm-cov cargo-audit cargo-deny cargo-machete \
              typos-cli taplo-cli cargo-hack zizmor committed --locked
sudo apt install shellcheck          # or your platform's package manager
rustup toolchain install 1.92 --profile minimal   # the declared MSRV
```

`actionlint` has no crates.io release; take its binary from
[the releases page](https://github.com/rhysd/actionlint/releases).

**A job whose tool is missing fails — it never skips.** A check that quietly
skips reports success on a machine that verified nothing, which is worse than
having no check at all. The failure message carries the install command.

| Job | Checks |
|---|---|
| formatting | `cargo fmt --check`, against the policy in `rustfmt.toml` |
| lints | `cargo clippy -D warnings` — `pedantic`, `nursery`, `cargo`, selected `restriction`, plus rustc's own groups |
| tests | the whole suite |
| architecture | dependencies flow inward, per `architecture.toml` |
| wasm build | the crates that must stay wasm-clean still compile |
| docs | `cargo doc` with warnings denied |
| msrv | the workspace really compiles on the declared 1.92 |
| shell | `shellcheck` on the gate script itself |
| toml | `taplo` formatting across every `.toml` |
| spelling | `typos` over source and documentation |
| feature combinations | `cargo hack` — every feature powerset compiles |
| workflow syntax | `actionlint` — expressions, runner labels, and shellcheck over `run:` blocks |
| workflow security | `zizmor` — script injection, over-broad permissions, unpinned actions |
| advisories | `cargo audit` against RUSTSEC |
| licences | `cargo deny` licence allow-list, bans, and sources |
| unused deps | `cargo machete` |
| coverage | **at least 90% line coverage**, workspace-wide |

Code quality is enforced entirely by these tools, configured in `rustfmt.toml`,
`clippy.toml`, `taplo.toml`, `_typos.toml` and `[workspace.lints]`. The project
writes no checker of its own except the architecture guard, which exists only
because the layer table is particular to this codebase and no tool can know it.

Coverage currently sits at about 98%. The floor is a fixed 90%, not a ratchet.

### Beyond the gate

Coverage says a line ran. It does not say the line is right, and it says
nothing about the inputs nobody thought to write down. Three instruments cover
what it misses:

- **Property tests** (`proptest`) — part of the ordinary suite, so they run in
  the gate. The two security-relevant rules are stated as properties rather
  than examples: everything reaching the output through
  `markup::string_literal` survives a round trip, no source text can produce a
  structural marker, and a path is judged by where it resolves rather than how
  it is spelled. Counterexamples are saved to `proptest-regressions/` and
  committed.
- **Fuzzing** (`cargo-fuzz`, weekly, **needs nightly**) — throws arbitrary
  bytes at the parse → plan → emit path looking for a panic or a hang. Every
  defect it has found so far has been in `asciidoc-parser` rather than here.
  Under 0.29 it found three non-terminating inputs — a vertical tab or form
  feed, and a carriage return followed by whitespace that is not a line feed —
  and two panics, one of them an inline `image:` or `icon:` macro written with
  no target. All five are fixed in 0.31.3, which this workspace pins, and their
  reproducers stay as permanent tests that the documents render. Panic
  containment at the parse call stays too, for whatever upstream fails on next.

  The job tolerates what that containment already covers, and the reason is
  worth knowing: `libfuzzer-sys` aborts before unwinding, so the guard that
  contains a panic never runs under the fuzzer. `fuzz/known-crashes.toml`
  records each tolerated defect with its reason — today one `debug_assert!` in
  0.31.3, which a release build compiles out — and
  `scripts/ci/known-crashes.sh` fails on any crash not recorded there, matching
  by the location the panic reports rather than by input bytes. A test on the
  pinned toolchain asserts every entry is still refused, so an entry cannot
  outlive the defect it names.

  `fuzz/` is not part of the workspace — the root manifest excludes it — so it
  runs from the nightly toolchain on its own:
  `cargo +nightly fuzz run parse_plan_emit -- -max_total_time=300 -timeout=10`.
  Pass `-timeout`: libFuzzer's default per-input limit is twenty minutes, so a
  hang otherwise looks like slow progress.
- **Mutation testing** (`cargo-mutants`, weekly) — breaks the code on purpose
  and checks a test notices. Enforced on the injection boundary, the inline
  decoder and the sandbox rule; reported without a threshold everywhere else.

Neither fuzzing nor mutation testing is part of `scripts/ci/gate.sh`, and a
green gate does not claim otherwise. Both take far longer than a merge should
wait, and fuzzing cannot run on the pinned toolchain at all.

Two configuration files are worth knowing about. `deny.toml` holds the licence
allow-list — strong copyleft is absent by construction, so a dependency
offering only GPL or MPL fails the build. `.cargo/audit.toml` records the two
advisories that cannot be fixed from here, with the argument for tolerating
them and the condition that should end it; every other advisory still fails.

## How it fits together

```
AsciiDoc source
  → asciidoc-parser (asciidoc)  parse, in the most restrictive safe mode
  → document model  (core)      title, sections, paragraphs
  → themes          (theme)     theme and font files, read through the sandbox
  → layout plan     (domain)    themes resolved, page breaks classified
  → Typst markup    (typst)     all content emitted as string literals
  → embedded Typst  (typst)     compiled in-process, from an in-memory World
  → PDF bytes
```

Each parenthesised label is the `adocpdf-*` crate that holds the step. The
source file is read earlier still, by `adocpdf-host`, which is the only crate
that touches the filesystem: it reads the theme and font files too, for
`adocpdf-theme`, which reads none itself.

Dependencies flow strictly inward and a checked-in guard fails the build if they
do not. `adocpdf-core` has no dependencies at all; `adocpdf-domain` names no
external technology. See `AGENTS.md` for the layer table and the conventions.

Two properties worth knowing:

- **Source content can never become a rendering instruction.** Everything
  derived from the document is emitted as a Typst *string literal*, so the
  escaping surface is the quote, the backslash and control characters — a fixed
  set — rather than the whole markup grammar.
- **Fonts are embedded, not discovered.** Searching the host for fonts would
  make output machine-dependent, and would find nothing under WASM.

## Licensing

`adocpdf` is Apache-2.0. That is not a free choice: the Typst engine it embeds
is Apache-2.0 only, and anyone redistributing this software inherits those
obligations. The bundled themes and fonts have licences of their own, whose
texts must travel with every copy. Full details in `LICENSING.md`.

## Development

This project uses [OpenSpec](https://openspec.dev/) for spec-driven development:
propose → apply → archive. Planning artifacts live in `openspec/changes/`. No
project code is written before a change proposal covering it exists.
