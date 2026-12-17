## Why

A titled example prints "First" where Asciidoctor PDF prints "Example 1. First",
so text that says "see Example 1" points at nothing. A preface title prints its
markup (`A *bold* _start_`). The panel a PDF viewer shows lacks the document's
title and always goes as deep as the document does. These are wrong content
whatever the look, so they come before any styling.

## What Changes

- **Captions.** A titled example is numbered with `example-caption`. A titled
  listing is numbered only where `listing-caption` is set. `[caption="…"]`
  replaces the label and takes no number; an unset caption leaves the title
  alone.
- **The first paragraph of a preamble** is set as a lead paragraph, in a
  document with sections, unless it has a role.
- **A preface title and the title of the contents** keep their formatting, and
  attributes in them resolve.
- **The PDF outline** begins with the document's title (or `outline-title`),
  lists the contents, and goes as deep as `outlinelevels`, or else `toclevels`.
  Its entries are open to the depth asked for. `:outline!:` removes it, and a
  section may set its own `outlinelevels`.
- **The PDF opens as Asciidoctor PDF's does:** with the outline showing and the
  page fitted to the window's width. `pdf-page-mode` changes the first.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `block-constructs`: captions and their numbers; the automatic lead paragraph.
- `document-rendering`: the outline's content, how the PDF opens, and the
  formatting of the two titles.
- `theming`: a theme says how the PDF opens.

## Non-goals

- How captions, the lead paragraph and headings look:
  `match-default-page-and-text`. Captions above and below come there too.
- Captions of tables and figures. They need tables and images (tier 3), and
  will use what this change builds.
- Cross-references to a numbered block (tier 3).
- No recorded decision is reopened.

## Impact

**Layers.** `adocpdf-core`: a caption beside a block title, the outline's
settings, how the PDF opens. `adocpdf-domain`: which headings the outline lists.
`adocpdf-asciidoc`: reads captions, the attributes and the two titles.
`adocpdf-typst`: the document's entry in the outline, and a last step that adds
to the finished PDF what the engine cannot write. `adocpdf-cli`: tests.

**Dependencies.** None; `architecture.toml` is unchanged.

**Documentation.** `docs/asciidoc-support.md`: the rows on captions, block
titles and the outline, and the settings table. README's render steps, which
gain the last one.

**Order.** Third of eight; independent of the first in content, but both touch
the same stored expected files.
