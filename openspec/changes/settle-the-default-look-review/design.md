## Context

The findings come from a review of tree `96e369e`. Times and sizes below were
measured on this machine with release builds of that tree and of `main`, under
`systemd-run -p MemoryMax=3G`; the reference is Asciidoctor PDF 2.3.24 in the
pinned container.

## Decisions

**D1. One shelf of theme files per render.** `ShippedThemes::load` holds one
shelf for the document's theme and every section theme. The shelf keeps each
file it was asked for by its resolved place (`Origin`): the text read once,
the YAML parsed once, or why it could not be. A chain that names a file again,
with `!important` or from another section theme, takes it from the shelf.
Applying a file's keys still happens each time a chain asks, since a variable
is whatever its key has at that point.

The shelf counts what a render applies. Two caps, both new and both reported
when passed, naming the file that passed them and the limit:

- 256 applications of a file, of any theme. One theme is at most 32 files, so
  this is eight such themes in full; a real document has one theme of a few
  files and a few section themes.
- 8 MiB of theme text applied, which is eight theme files at their own limit
  of 1 MiB.

Measured, every theme that ships comes to 14 KiB together. Where the
document's theme passes a cap it is unusable, and the default theme is used,
as for any unusable theme; the shelf then forgets what the author's theme
applied, keeping the files it read, so that the default theme and the section
themes are never refused for what the author's theme took. A section theme
that passes a cap stops the render, as a section theme that cannot be read
does now.

The reference has neither cap; each is recorded under "Not decided yet" in
`docs/asciidoctor-pdf-differences.md` with its value, and put to the user.

Reports: the reports of every theme are gathered, and an identical one
(same text, file and line) is kept once, the first time.

A map in the YAML tree is built with an index from key to place, so a key
given twice is found without looking through those before it. The last value
still wins in the place of the first, as in Ruby's `Hash`, so the order of
keys, and everything read from them, is what it was.

Determinism: the shelf is a `BTreeMap` keyed by `Origin`; nothing is read
from it in map order.

**D2. Merge keys as Psych reads them.** Asciidoctor PDF reads themes with
Psych (`YAML.safe_load ... aliases: true`). Psych's `revive_hash` treats a key
`<<` whose node has no `!!str` tag specially: a map, or an alias of one, is
merged into the map being built (`hash.merge!`, so its keys take their place
or are added at the end, and a later key of the map wins over them); a list of
maps is merged from the last to the first into one map, which is then merged;
anything else is a key called `<<`. Verified by the reviewer's example in the
reference: `heading: { <<: *brand, font-style: italic }` with
`brand: { font-color: FF0000 }` gives a red italic heading. The merged nodes
come through aliases, so they are counted against the 100,000 events of a
file as every alias is.

**D3. The leader of a table of contents is at most 100 characters.** The
reference's default is `. `; a theme that gives more is reported with the
limit, and the leader of the theme before it is used, as for any value that
means nothing.

**D4. A thematic break with no border colour.** The reference's
`convert_thematic_break` calls `stroke_horizontal_rule` with
`thematic_break_border_color`, which, when nil, strokes in the current stroke
colour, black, and with `line_width || 0.5`. Measured: the base theme's break
is a black rule. So the rule's colour is `thematic_break_border_color`, or
black where the key is absent; a theme that sets it to `transparent` still
draws nothing. `base_border_color` is not consulted, as there.

**D5. An admonition's label is its caption.** Measured in the reference: with
an author's theme that extends nothing, the labels are `Note` and `Warning`;
with the default theme, `NOTE`; `:tip-caption: Hinweis` gives `Hinweis`, and
`HINWEIS` under the default theme; `[NOTE,caption=Eigen]` gives `Eigen`; a
caption with `*`, `&` and `<` prints them as written. So the parser gives each
admonition its caption: the block's `caption` attribute, else the document's
`{name}-caption` where the block stands, else the capitalised name. The theme's
`admonition_label_text_transform` sets the case, which the label's style
already carries. The caption is document content and reaches the markup only
through `string_literal`.

Not matched: `:warning-caption!:` makes the reference fail with
`undefined method 'include?' for nil`; here the default caption is used. This
is put to the user.

**D6. Divided boxes are found after layout.** Each box that can be divided
ended with `place(right, dx: …, context { locate(<box-N>) … divided.update(…) })`
and each page's foreground read `divided.final()`. Measured on 3,000 example
blocks: 0.93 s and 398 MB; without that script, 0.42 s and 201 MB, the cost
being the contexts themselves (keeping the context and dropping the
`update` costs as much). So each box ends with a labelled `metadata` placed
where its right edge is, the page's foreground with a `metadata` holding the
top and bottom of its text area, and the renderer, after layout, reads the
positions of `<box-N>` and its end from the introspector, and for each box
whose start and end are on different pages adds the same dashed lines to the
pages between, at the same places, in the same order and colours. The engine
lays the document out once either way.

The reference corpus and a document with boxes divided across pages, rendered
before and after to images, are the check that the pages are the same.

Also measured and not changed: the optimal line breaker with spaces that may
not shrink costs 1.5 s of the 4.4 s of 1,388 pages. Typst 0.15.1's
`linebreak_optimized_approximate` returns an infinite bound as soon as an
approximated line is overfull, which, with no shrinkability, is often, and the
exact pass then searches unbounded. A greedy breaker sets these pages
byte-identically in 2.8 s, and Prawn wraps greedily
(`Prawn::Text::Formatted::LineWrap#wrap_line`, one line at a time), but the
theming capability requires the optimal breaker: that is the user's decision.

**D7. The word joiner is a run of its own.** Typst 0.15.1 does not shape a
run that is only default-ignorable characters (`shape_segment`), so it puts
nothing of it in the PDF; it merges adjacent text of equal styles into one run
(`build_text`), which is how U+2060 joined the next word and reached the
text layer. Setting it in a run of its own style, one that changes nothing
(`text(fallback: false, …)`, as the page already says), keeps it from being
shaped, while line breaking, which reads the whole paragraph's text, still
sees it. Verified with `pdftotext`: the joiner is gone and the lines break
where they did.

**D8. `media`.** `print` picks `default-for-print` where no theme is named,
and the rest of what it does in the reference is about links, which are
reported one by one. So `print` and `screen` are not reported. `prepress`
is, as `attribute "media" with value "prepress"`, followed by what is not
done: measured, the reference starts a chapter of a book on a right-hand page
by adding a blank page (13 pages against 7) and alternates inner and outer
margins (54 and 42.48 points on pages 3 and 2).

**D9. Files that are not regular.** `PathResolver` gains `is_special`:
whether a path names something that exists and is neither a regular file
nor a directory (a FIFO, a socket, a device). `SandboxedPath::readable`
resolves as `resolve` does, then refuses such a path with
`DomainError::InputUnreadable` and the reason "it is not a regular file".
The document, theme files and font files are read through it, so the host
never opens one. The output is unchanged. The check follows the resolution,
so a link to a FIFO is refused too. Between the check and the open a file
can still be replaced; that is a non-goal.

## Dependencies, boundaries

No new dependency, so the architecture guard sees nothing new. The sandbox
boundary is widened (D9), never narrowed. The injection boundary is touched
by D5 (a caption is content, through `string_literal`) and D7 (a constant).
Determinism: D1's shelf is ordered; D6 reads positions the engine computed
and walks boxes in their number order.
