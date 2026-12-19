## Why

An independent review of the branch that gives documents the look of
Asciidoctor PDF found that containment, hostile themes and fonts, injection
and determinism hold, and found these problems:

- **Loading themes has no overall bound.** A theme may be 32 files, each up
  to 1 MiB, but nothing bounds the whole: a file that extends one file 31
  times with `!important` reads and parses it 31 times (56 s for a 0.48 MB
  file), each section theme loads its chain again (10 section themes took
  22 s, 255 MB and 490,000 report lines), and a flat map of 49,000 keys takes
  2.3 s, because each key is looked for among those before it.
- **The leader of a table of contents has no length bound.** 450 KB of
  `toc_dot_leader_content` with 50 headings took 109 s and 5.3 GB.
- **Three things differ from the reference and nothing says so.** A thematic
  break in a theme without a border colour draws nothing, where the reference
  draws a black rule half a point thick. Admonition labels are always upper
  case, whatever `admonition_label_text_transform` says, and
  `:note-caption:` and the like are ignored without a report. YAML merge keys
  (`<<: *anchor`) are read as a key called `<<`.
- **Boxes cost too much to lay out.** 3,000 example blocks take 0.93 s and
  398 MB, against 0.11 s and 95 MB before the branch; a document of 1,388
  pages, 4.4 s against 2.6 s.
- **Smaller defects.** Copied text of a highlighted word ends with U+2060.
  `:media: print` is reported as skipped although its theme is used. Two doc
  comments sit above the wrong functions. A FIFO in the project root, named
  as a document, a theme or a font, blocks the render forever. A test of the
  middle dots' show rule compares a prefix where it should compare the line.

## What Changes

- **Loading themes is bounded for the whole render.** Each file is read and
  parsed once per render, whatever extends it and however many section
  themes name it. The files a render applies are capped in number and in
  bytes, section themes included; the cap is reported, naming the file that
  passed it and the limit. A problem the same file causes in several themes is
  reported once. A map's keys are found by an index, in file order as before.
- **The leader of a table of contents is capped in length**, reported where
  a theme passes the cap, with the limit.
- **A thematic break without a border colour is drawn as the reference
  draws it**: black, half a point thick unless the theme gives a width.
- **An admonition's label is its caption**: `Note`, `Tip`, `Important`,
  `Caution`, `Warning`, or what `:note-caption:` and the others, or the
  block's own `caption` attribute, say; the theme's
  `admonition_label_text_transform` decides its case, as there.
- **YAML merge keys are read as the reference's YAML library reads them.**
- **What marks a box that a page divides is read after layout**, from the
  laid-out pages, instead of by a piece of script in every box. The pages are
  the same; laying them out is cheaper.
- **The word joiner beside a highlight stays out of the text layer.**
- **`:media: print` is not reported**; `:media: prepress` is, saying what of
  it is not done.
- **A document, theme or font that is not a regular file is refused** before
  anything opens it, with an error saying so.
- The doc comments are moved; the test compares the whole line.
- **What a theme file stands for, and the work of applying themes, are
  bounded** (from a second review): an alias shares what it names, a file
  may stand for at most 4 MiB of text once its aliases are repeated, and a
  render has a budget of values applied, terms worked out and bytes stored,
  each reported with the limit where passed. An expression is worked out
  once per theme while its result cannot differ.
- Two merge keys are read as Psych reads them; `capitalize` uses title case;
  a font that cannot be read names its theme; an output that is not a
  regular file is refused.

## Non-goals

- Making the optimal line breaker as fast as before. Spaces that may stretch
  and never shrink, which the reference requires, make the engine's
  approximate first pass useless as a bound, so it searches without one; the
  remaining cost on long documents is that, and choosing a greedy breaker
  instead would re-open the recorded decision for optimal line breaking. It
  is put to the user, not decided here.
- What `:media: prepress` adds: blank pages so that a chapter starts on a
  right-hand page, and inner and outer margins. It stays a reported gap.
- Link URLs after link text in print: links are not supported yet and are
  reported each time.
- A FIFO swapped in between the check and the read. The check narrows the
  window; closing it needs a non-blocking open, which the host cannot do
  without an `unsafe` call or a new dependency.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `theming`: bounded loading, merge keys, the leader cap, the thematic break.
- `block-constructs`: admonition captions.
- `inline-formatting`: the text layer of a highlight.
- `document-rendering`: the media report; boxes divided by a page.
- `project-sandbox`: files that are not regular files.

## Impact

- `adocpdf-core` (entities): an admonition carries its caption; title case
  for `capitalize`.
- `adocpdf-domain` (use cases): the `PathResolver` port says whether a path is
  something other than a file or a directory; `SandboxedPath` refuses one
  for reading and for writing.
- `adocpdf-host` (frameworks): the resolver answers it.
- `adocpdf-asciidoc` (frameworks): captions; the media report.
- `adocpdf-theme` (frameworks): the loading bounds, the index, merge keys,
  the leader cap, the thematic break; shared aliases, the expanded-size
  bound, the work budget and its memo; a font's error naming its theme.
- `adocpdf-typst` (frameworks): the divisions drawn after layout; the word
  joiner.
- No new dependency.
