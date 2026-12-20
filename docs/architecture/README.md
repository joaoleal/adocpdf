# Architecture model

A [LikeC4](https://likec4.dev) model of this workspace: the nine crates, the ports the domain owns, the adapters that implement them, the path a render takes, and the checks around it.

## Viewing it

```bash
make -C docs/architecture architecture         # one self-contained HTML page
make -C docs/architecture architecture-serve   # dev server, reloads as you edit
make -C docs/architecture architecture-site    # static site, for hosting
make -C docs/architecture architecture-clean   # remove the output
make -C docs/architecture                      # list the targets
```

Run them from this directory without the `-C` if you are already here. Output lands in `build/` beside these sources and is ignored by git; the single-file page opens straight from the filesystem — no server, no network.

The renderer runs through `npx` at a version pinned in the `Makefile`, so nothing is installed into the workspace and the page does not change under you.

## Files

| File | What it holds |
| --- | --- |
| `spec.c4` | The vocabulary — colours, element kinds, tags, relationship kinds |
| `model.c4` | The crates, ports, adapters, and the edges between them |
| `views.c4` | The views of the code |
| `ci.c4` | The workflows and the gate, with their view |
| `preview.c4` | What an edit costs and what could make it cheaper, with its view |
| `likec4.config.json` | The project's title, right-angled edges everywhere, and solid as the default line |
| `.likec4/` | Saved layouts: pinned positions and connectors for `layers`, `asciidoc` and `typst` |
| `Makefile` | Rendering the above |

## The views

The first three are the C4 levels, in zoom order:

- **`index`** — *level 1, context.* Who uses adocpdf, and what it touches from outside.
- **`layers`** — *level 2, containers.* The nine crates in stacked bands, outermost at the top, and how they may depend on each other. A crate is this system's unit of containment.
- **`domain`**, **`ports`**, **`asciidoc`**, **`typst`** and **`host`** — *level 3, components.* The use case and the six ports it drives; the adapter behind each port; then the inside of each crate that holds one.

There is no level 4. `crates/` is the code, and it never goes stale.

Then three that are not levels:

- **`render`** — one run of `adocpdf`, step by step, as a sequence.
- **`ci`** — what starts each workflow, what the gate's eighteen jobs cover, and which of it can block a merge.
- **`preview`** — what an edit costs today, what the code already allows, and what is not built. There is no preview yet.

Each layer has one colour, the same in every view. Ports, adapters and the use case take their layer's colour, and an adapter also has its own shape. Supporting modules are dark grey, things outside the repository light grey, and a stub pale. The question mark in the corner of a view opens its key.

## Rules for the diagrams

Follow these in every view, whenever you change one.

- Draw connectors at right angles.
- Keep connectors from crossing.
- Keep the crate graph in one diagram, `layers`. It has more edges than can be drawn without a crossing, so give each source crate its own line colour, keep the crossings as few as you can, and let lines cross only at a right angle and in different colours.
- Connectors to the same element may merge next to that element. Connectors from the same element may merge next to it.
- Connectors with both different sources and different targets never overlap.
- Never run a connector through a card, and never put a label on another connector.
- Draw layers as stacked bands in their real order, outermost at the top, with dependencies pointing inward.
- If any other view cannot meet these rules, rearrange it first, then split it. Never drop a true relationship silently.
- Draw what is not built yet differently from what exists, and say so in words.
- Bundle every logo. The page loads nothing from the network.
- Pin LikeC4 to an exact version.

In the sequence view, a message may cross the lifeline of a participant it does not concern. That is how the notation works.

Nothing checks these rules for you. After an edit:

1. Run `architecture-validate`. It fails if a saved layout no longer matches the model, and knows nothing about crossings.
2. If it reports a layout drift, update that layout as described below.
3. Build, and look at every view in light and in dark. An edit can move things in a view you did not touch.

## Saved layouts

Automatic layout cannot always avoid a crossing, so three views have their positions and connectors saved in `.likec4/<view>.likec4.snap`: `layers`, `asciidoc` and `typst`. Titles, descriptions and colours still come from the sources. The other views are laid out automatically.

When an element or a relationship in one of the three changes:

1. Run `architecture-serve` and open the view. A warning sign appears in the toolbar.
2. Click it, then click **Sync with latest**. The saved connectors stay as they were. A new one is added with a simple route of its own, which may well break the rules.
3. Click **Edit** and drag things until the rules hold. Every move is saved at once, and reroutes the connectors of what you moved.
4. In `layers`, both steps shrink the bands to fit their crates. In the file, give the five `@gr` elements back the `x` and `width` that `git diff` shows they had.

**Reset manual** deletes the file and returns to automatic layout, which brings crossings back.

## Reading the crate graph

`layers` draws every edge between crates. The colour of a line says which crate it leaves; the view's description lists them. The style of a line says what kind of dependency it is, and the differences are the interesting part:

- **Solid (`depends`)** — declared in a manifest's `[dependencies]`. There are sixteen.
- **Dashed, "tests only" (`test`)** — declared only in `[dev-dependencies]`. There is one: `adocpdf-cli` on `adocpdf-core`, because the layout tests assert on the document model that nothing under `src/` names.
- **Dotted, "not used yet" (`permitted`)** — `architecture.toml` allows it, but the crate does not use it yet. There are five, four of them `adocpdf-wasm`'s, which declares nothing at all.

`architecture.toml` sets a ceiling rather than describing what exists: the guard in `xtask/tests/architecture.rs` fails a build whose manifest declares something the file does not permit, and never the reverse. So a dotted edge is room the rule leaves for a crate to grow into.

The dashed edge is worth its own kind because the guard cannot see the distinction. Dependencies and dev-dependencies are read into one list, so an edge taken for a test is permitted for production too, and nothing would report it if a future commit used it there. Drawing it apart is the only place that difference is visible.

## What the outer ring is for

Four of the outer ring's six crates hold adapters, and each is named for the one technology it wraps. For the two engines and the theme language, `architecture.toml` is what makes that true rather than customary; the guard reads manifests, which do not mention the operating system, so for `adocpdf-host` it is a convention:

| Crate | May name |
| --- | --- |
| `adocpdf-asciidoc` | `asciidoc-parser` |
| `adocpdf-typst` | `typst`, `typst-layout`, `typst-pdf` |
| `adocpdf-theme` | `saphyr-parser` |
| `adocpdf-host` | the operating system — it is the only crate naming `std::fs` in production |

There is one exception, and the `typst` view draws it in amber rather than hiding it: `adocpdf-cli` may name `typst` and `typst-layout` in tests, because the layout tests read the frames the engine produced.

## Towards a live preview

The `preview` view has three bands, and only the first describes something that runs. Its claims about cost were measured on a generated document of 155 pages, with a throwaway program that called the crates directly:

- Layout is most of a render.
- In a process that has already rendered the document, changing a word lays out in a small fraction of the time. Today's CLI never gets there, because it renders once and exits.
- Adding a paragraph saves much less. Every render hands the engine a new source, so it recognises little of the old one.
- Writing the PDF costs the same whatever changed.
- Typst keeps what it remembers until told to drop it, and nothing here tells it. A process that stays alive would have to.

The questions left open are the ones in the first design, `openspec/changes/archive/2026-08-16-render-first-pdf/design.md`.

## Logos

The logos and icons in `ci` come with LikeC4, from its `@likec4/icons` package (MIT). They are drawn into the page, so nothing is fetched. The Dependabot, GitHub Actions, Git and Rust logos are from its `tech` set, which the package credits to [techicons.dev](https://techicons.dev/) and [Devicon](https://github.com/devicons/devicon) (MIT). The rest, with the GitHub mark, are [Bootstrap Icons](https://icons.getbootstrap.com/) (MIT). The logos remain trademarks of their owners, used here only to name the tools.

## Keeping it true

Nothing checks this model against the code. `crates/` is the territory; when the two disagree, the code is right.

It needs updating when a crate gains or drops a dependency, when a port or adapter is added, when a module moves between crates, or when the order of steps in `RenderDocument::execute` changes. `ci.c4` needs it when a workflow, a schedule or a job in `scripts/ci/gate.sh` changes, and `preview.c4` when any part of a preview is built.

## Not modelled

- **`xtask` and `fuzz`** — neither is a layer. `xtask` is tooling nothing may depend on, and `fuzz` sits outside the workspace and is never shipped.
- **Deployment** — there is none. The CLI is a binary a person runs, and `release.yml` keeps what it builds with the workflow run. `ci` says so rather than drawing a release that does not exist.
- **The steps inside a workflow** — installing a toolchain, caching, uploading. `ci` stops at what a run checks and what comes of it.
- **How a preview would be built** — `preview` names what is missing and proposes no design.
- **`adocpdf-wasm`'s internals** — the crate is empty, and carries the `stub` tag to say so.
