## Context

Twenty-one limits bound what one render may cost. Twelve were added by the
reviews of the default-look branch; the other nine were there before. On
2026-12-19 the user approved all of them on the condition that they can be
changed. Today each is a constant in the crate that applies it:

| Name | Default | Where today | What passing it does |
|---|---|---|---|
| `reference-growth` | 1 MiB | `adocpdf-asciidoc` `parser::MOST_GROWTH` | document refused |
| `reference-estimate` | 16 MiB | `adocpdf-asciidoc` `cost::MOST_REFERRED` | document refused unparsed |
| `theme-applications` | 256 | `adocpdf-theme` `library::MAX_APPLIED` | theme limit (below) |
| `theme-text` | 8 MiB | `adocpdf-theme` `library::MAX_APPLIED_BYTES` | theme limit |
| `theme-file-text` | 4 MiB | `adocpdf-theme` `yaml::MAX_TEXT` | theme limit |
| `theme-values` | 200,000 | `adocpdf-theme` `budget::MAX_VALUES` | theme limit |
| `theme-terms` | 200,000 | `adocpdf-theme` `budget::MAX_TERMS` | theme limit |
| `theme-stored` | 16 MiB | `adocpdf-theme` `budget::MAX_BYTES` | theme limit |
| `font-families` | 1,024 | `adocpdf-theme` `catalog::MAX_FAMILIES` | theme limit |
| `font-files` | 256 | `adocpdf-theme` `catalog::MAX_FONT_FILES` | theme limit |
| `font-faces` | 256 | `adocpdf-typst` `fonts::MAX_FACES` | render stopped, today |
| `font-fallbacks` | 16 | `adocpdf-theme` `catalog::MAX_FALLBACKS` | the rest reported |
| `theme-file-size` | 1 MiB | `adocpdf-theme` `library::THEME_LIMIT` | render stopped, today |
| `theme-files` | 32 | `adocpdf-theme` `library::MAX_FILES` | render stopped, today |
| `theme-depth` | 64 | `adocpdf-theme` `yaml::MAX_DEPTH` | theme limit |
| `theme-events` | 100,000 | `adocpdf-theme` `yaml::MAX_EVENTS` | theme limit |
| `theme-expression` | 1,000 | `adocpdf-theme` `arithmetic::MAX_EXPRESSION` | value reported, today |
| `font-file-size` | 32 MiB | `adocpdf-theme` `catalog::FONT_LIMIT` | render stopped, today |
| `font-total-size` | 128 MiB | `adocpdf-theme` `catalog::TOTAL_LIMIT` | render stopped, today |
| `conditional-rounds` | 16 | `adocpdf-asciidoc` `parser::MOST_ROUNDS` | settling ends |
| `toc-leader` | 100 | `adocpdf-theme` `model::MAX_LEADER` | reported, shipped leader kept |

"Theme limit" means what D1, D11 and D20 of `settle-the-default-look-review`
made of it: a document theme past the limit is reported and the default
theme used; a section theme past it stops the render. The user changed the
second half on 2026-12-19 (D8).

Three constants are left out, because they are not costs a user could
choose to pay. Raising them could break the engine or the parser, and
lowering them only loses content:

- `MOST_GROUPS` (8) and `MOST_NESTING` (64) in `reading/blocks.rs` follow the
  parser's own depth of 32 blocks;
- `DEEPEST` (30) in `boxes.rs` follows the engine's 64 nested elements.

They are noted here so that nobody takes them for forgotten.

**The limit of 2,000 attribute entries stays as it is: fixed, and not in the
table.** It guards against asciidoc-parser 0.31.3's memory, which grows with
attributes times entries. asciidoc-parser 0.32.0 fixes that: 2,000 entries
take 9.8 MB there, against 397 MB. The user approved removing the limit, and
the branch that upgrades the parser removes it after this branch merges.
Making it configurable here would add a name to the table only to take it
away again.

The user's condition is that the limits are "configurable, not through the
theme". The coordinator of the work added three more conditions:

- not through the document either;
- the same values reach the WASM module through its API;
- same input and same options, same output.

## Goals / Non-Goals

**Goals**

- Each limit above takes its value from the request, with today's value as
  the default.
- No document and no theme can change one.
- Every refusal and report names the limit and how to raise it.
- `font-faces` becomes a theme limit like the other font limits.

**Non-goals**

- The three structural ceilings named above.
- A WASM binding.
- Changing what is counted.

## Decisions

**D1. The limits are a value object of the domain, carried by the request.**
`adocpdf-domain` gets `Limits`, with three parts that follow the ports that
use them:

- `DocumentLimits`: `reference_growth`, `reference_estimate`,
  `conditional_rounds`.
- `ThemeLimits`: `applications`, `text`, `file_text`, `values`, `terms`,
  `stored`, `families`, `files`, `faces`, `fallbacks`, `file_size`,
  `files_per_theme`, `depth`, `events`, `expression`, `font_file_size`,
  `font_total_size` and `leader`.
- `RenderLimits`: `faces`, the renderer's backstop (D4).

Each field is a `usize` or a `u64` byte count. `Limits::default()` holds
today's values. Today's constants go, and each crate's tests name the
defaults through `Limits::default()`.

`RenderRequest` gets a `limits: Limits` field. The use case hands each port
its part:

- `DocumentParser::parse(source, origin, today, &DocumentLimits)`;
- `ThemeRepository::load(request, files, &ThemeLimits)`;
- `DocumentRenderer::render(plan, origin, today, &RenderLimits)`.

**Alternative considered:** each adapter is built with its limits at the
composition root, and the ports are left as they are. That is less code. It
was rejected for three reasons:

- A limit is part of what a render was asked to do, like its date and its
  theme. Carried by the request, it is visible in the one place that says
  what a render is.
- The use case's in-memory fakes can assert that every port received the
  limits the request carried.
- The WASM module renders many requests with one set of adapters. Limits
  fixed at construction would force a set of adapters per request.

**D2. A limit is a whole number, and zero is allowed.** No upper bound is
put on a value: whoever runs the program owns the machine it runs on.

Zero means what it says. `--limit reference-growth=0` refuses any reference that adds text. Someone
rendering untrusted input may want exactly that.

`Limits` validates nothing beyond what its types hold, so no invalid value
can be represented. The command line's parse is where text becomes a number.

**D3. The command line has one repeatable option, `--limit NAME=VALUE`.**
The other way is one option per limit, twenty-one of them. That would double
the length of `--help`, and every new limit would add another. One option
keeps the names in a single table, the one in `docs/theming.md` and `--help`,
and it is checked as one. Under D1 the names belong to the composition root,
not to the domain: the domain sees only fields. The mapping from name to
field lives in `adocpdf-adapters`, beside the rest of the DTO mapping, so
the WASM module gets the same names.

The values:

- a count is digits;
- a size is digits, optionally followed by `KiB` or `MiB`, in powers of
  1024, with no space between;
- underscores and commas are not accepted, so that `2,000` cannot mean 2.

These are usage errors (exit 64), found before any file is read:

- an unknown name: the message lists the known ones;
- a value that does not parse, or that overflows;
- a name given twice.

"Given twice" is refused rather than letting the last one win. Repeating a
name in a script that builds a command line is more likely a mistake than a
choice.

No environment variable sets a limit. The project reads none: the
determinism rule counts the environment as ambient state, and a value a
user cannot see in the command they ran is one a report cannot explain.

**D4. `font-faces` is counted when the themes are loaded.** Today the
renderer counts faces as it builds the engine's font book, and a render past
256 stops. The user's decision is that a font limit falls back to the default
theme. Falling back from inside the renderer would mean planning again, after
layout has begun. But the faces a theme can need are known when it is loaded:

- the four styles of each family that a key the renderer honours sets text
  in: the base, headings, code, `codespan`, the abstract, and the rest;
- its fallback families, in four styles;
- the last resort.

The font book is built from the families a document actually sets text in,
which are some of these, so the count at loading is never below the
renderer's. A theme can be refused for faces that its document would not
have used. That is the price of deciding before layout. With a default of
256 faces, or 64 families, no theme measured comes near it.

`adocpdf-theme` counts the faces with the families and files. A document
theme past the limit is reported and the default is used; a section theme
past it is replaced by the document's theme (D8). The renderer keeps its
own count against `RenderLimits::faces` as a backstop. It stops the render with
`LayoutFailed` if the two counts ever disagree, and a test reaches it by
handing the renderer a plan directly.

**D5. A limit the default theme itself passes stops the render.** A user who
lowers a theme limit below what the default theme needs (it takes 266
values) has left the fallback nowhere to go. The render stops, naming the
default theme and the limit. Falling back to nothing, or to a theme without
fonts, would produce a PDF nobody asked for.

**D8. A section theme past a limit is replaced by the document's theme.**
The user decided on 2026-12-19 that a section theme past any limit does not
stop the render. Its section is set in the theme the document is set in,
which is the default theme if the document's own was replaced. It is
reported, naming the theme and the limit. This applies to every theme limit,
the seven fixed ones included.

Two of those seven stopped the render even for the document theme: the size
of a theme file and the number of files in a theme. So did the font file
sizes. They now follow the same rule: the document theme is replaced by the
default, and a section theme by the document's. That changes the approved
entry "Theme files and fonts have size limits", whose record says "no PDF".
The user **approved the change on 2026-12-19**: one rule for every theme
limit is easier to explain than two.

What a refused theme spent:

- **A section theme's spending stays counted.** Each section can name its own
  theme. If spending were given back, a thousand section themes could each
  spend a whole limit, and the limits would bound nothing.
- **A document theme's spending is given back**, as D20 of
  `settle-the-default-look-review` already does. It happens once per render,
  and the default theme must have the room it needs.

A section theme that names a file outside the project root, or a font that
cannot be read, still stops the render. Those are not limits: they are
errors in what the author asked for.

**D6. The messages name the option.** Each error and each report that names a
limit says how to raise it, for example:

```
more than 1048576 bytes of text added by references; raise it with --limit reference-growth=N
```

The adapters do not know the command line exists. The message carries the
limit's name, which is the same in every delivery mechanism under D3, and
`--limit` is added by the presenter of the command line. The WASM binding
will say it its own way.

**D7. The record of the decisions.** `docs/asciidoctor-pdf-differences.md`
changes as follows:

- **Kept on purpose, approved 2026-12-19:**
  - "A caption attribute that is unset", as now, `WARNING`;
  - "Angle brackets in a caption", as now, printed as typed.
- **One approved entry**, "A render's limits can be configured", in place of
  the seven undecided ones:
  - "The dots of a contents entry are at most 100 characters";
  - "A render applies at most 256 theme files, and 8 MiB of theme text";
  - "A theme file stands for at most 4 MiB of text";
  - "The work of applying a render's themes is bounded";
  - "The fonts of a render are bounded";
  - "A document's text may outgrow its source by 1 MiB";
  - "A document has at most 2,000 attribute entries", which stays fixed
    until the parser upgrade removes it, as the entry says.

  The new entry gives the table of names and defaults, says what passing
  each does (D8), and is approved 2026-12-19. The kept entry "Theme files and
  fonts have size limits" is folded into it, with its change of effect,
  the fallback in place of no PDF, approved 2026-12-19.
- **"Combining marks are copied twice"** moves to *Open problems*. It says
  the fault is the engine's (typst-pdf 0.15.1, krilla 0.8.2), that the
  project waits for the engine, and that no issue has been filed.
- **The count of undecided entries** follows what is left.

The line-spacing entry ("A line of nothing but code") is in
`fill-and-space-lines-as-the-reference-does`, and the stand-ins in
`keep-the-stand-in-fonts-whole`.

## Boundaries

- **Dependencies.** No new dependency. `Limits` is in `adocpdf-domain`, which
  every adapter crate already depends on. The name table is in
  `adocpdf-adapters`, which the command line already uses. The architecture
  guard sees no new edge.
- **Determinism.** Limits are inputs like the date: the same document, files,
  date and limits give the same bytes. With no `--limit`, the output is
  byte-identical to today's. The reference corpus and the characterisation
  tests hold that.
- **Sandbox and injection.** Neither is touched. A limit name or value never
  reaches markup: limits are numbers compared in Rust, and a message carries
  them as text.
- **What a document can do.** Nothing a document or a theme contains reaches
  `Limits`. A test renders a document that sets every plausible attribute
  name for a limit, and checks it is still refused.

## Risks / Trade-offs

- **The ports change signature.** Every fake and every adapter test that
  calls `parse`, `load` or `render` takes one more argument, a mechanical
  change. Passing `&Limits::default()` everywhere keeps the tests' meaning.
- **A user can make a render as costly as the limits once stopped.** That is
  the decision, and the cost lands on the machine of the user who raised the
  limit.
- **Archive order.** The requirements this change modifies are added by
  `settle-the-default-look-review`, which is not archived yet. That change
  must be archived first. `openspec validate --strict` passes, and reports
  that the archive would otherwise refuse the deltas.
