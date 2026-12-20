# Design

## Context

See `proposal.md` for the motivation. `asciidoc-parser` is named only by
`crates/adocpdf-asciidoc`. Built against 0.32.0 unchanged, that crate fails
with 27 errors, all of them in `parser.rs` and `inline.rs`:

- `Document` lost its lifetime parameter (`SourceDocument<'_>` in eight
  signatures).
- `blocks::QuoteType` is now `QuoteBlockType`, and its `name()` is `as_str()`.
- `Warning.warning` is now `Warning.kind`, and `Warning.source` is
  `Warning.location`.
- `InlineRenderer::render_styled` and `render_anchor` take inline nodes, and
  `parser::QuoteType` and `QuoteScope` are gone. A new `render_stem` has an
  HTML default.
- `InlineNode`, `StyleVariant`, `CharRef`, `UiKind`, `RefVariant`,
  `CharacterReplacementType` and `ListType` are `#[non_exhaustive]`, so every
  `match` on them needs a wildcard arm.

### What was verified, and how

Each fact below was checked in this session against the published crate source
(`~/.cargo/registry/src/*/asciidoc-parser-0.32.0`) or by running a scratch
binary outside this workspace, built against 0.32.0 in a debug profile.

| Fact | Evidence |
|---|---|
| #1479: `= Café {version}`, `= 日本語 {x}`, `= Résumé for {name}` parse with `attribute-missing=warn`, and the warning's location is `{version}`, `{x}`, `{name}` | scratch binary, debug build, no panic |
| #1488: under a bare `:sectnums:`, a preface, its subsection and a glossary have no number, `First` is `1`, an appendix is `A`; `attribute_value("sectnums")` is `Set`. Under `all` the preface is `1` | scratch binary |
| #1497: `step {counter:n}::` twice then `{counter:n}` gives 1, 2, 3; a titled block attached to an item, 1 then 2; `[#id-{counter:n}]` after a list, `id-1` then `2`; footnotes in an attached block title and after it, 1 and 2 | scratch binary |
| #1480: `Styled::roles` is `["x"]` for `[x]#y#` and `[x]+y+`, `["x","y"]` for `[x y]` and `[x.y]`, `["x","r"]` for `[x,role=r]`, `["\"q\""]` for `["q"]`, `["'q'"]` for `['q']`, `[]` for `[#i]`, and `["x","x"]` for `[x x]` | scratch binary |
| #1478: `attribution_inlines()` of a `--` line and of a single-quoted value is the substituted tree (`*Abraham*` is a strong span, `\&#167;` is `CharRef::Special('&')` then the text `#167;`); of an unquoted or double-quoted value, one `Text` node holding the value literally, references unresolved | scratch binary, and the doc comment on `attribution_inlines` |
| #1463: a document with 2,000 entries each after a paragraph peaks at 9.8 MB (0.31.3: 397 MB); 2,000 header entries and 2,000 body entries, 11.3 MB (0.31.3: 1,176 MB); 10,000 body entries, 29 MB | `/usr/bin/time -f %M`, release build, `SafeMode::Secure` |
| Upstream numbering still differs from ours: a section after `:sectnums:` set inside an unnumbered one is `1.1` (ours `1.`); a manual page's name and synopsis are `1` and `2` (ours unnumbered); a book's parts have no number with `:partnums:` | scratch binary |
| `max-attribute-value-size` was already 4096 in `Secure` mode, which is the mode this project uses, so its new default in `Safe` and `Server` changes nothing here | release notes, #1540 |

Licence: `asciidoc-parser` 0.32.0 is `MIT OR Apache-2.0`, already allowed by
`deny.toml`. It now ships both licence files (#1507). Its dependency tree is
checked by the gate's `advisories`, `licences` and `unused dependencies` jobs.

## Goals / Non-Goals

**Goals**: build on 0.32.0; remove each workaround the release makes
unnecessary; keep every other page byte-identical, or commit each difference on
its own with its reason; update the record of differences.

**Non-goals**: see the proposal.

## Decisions

### 1. The migration is mechanical, and committed before any workaround goes

The renames, the lifetime and the warning fields are compiler-guided. The
`PlainTextRenderer` methods take the new signatures and write what they wrote
before; `render_stem` is overridden to write the expression's text, since its
default emits HTML. The bump is committed with the corpus unchanged, or with
each upstream-caused difference committed separately, before any workaround is
removed, so that each later commit shows only what removing that workaround
changes.

### 2. Wildcard arms: a future kind is reported, not dropped

`inline.rs` promised that a node kind added upstream would fail to compile,
because every `match` named every kind. `#[non_exhaustive]` makes that
impossible. The replacement keeps the property that matters — nothing is lost
without a trace:

- an unknown `InlineNode` is reported as `inline construct` and its source text
  (`HasSpan::span().data()`) is kept as text;
- an unknown `StyleVariant` keeps its children and is reported as `span style`;
- an unknown `CharRef`, `UiKind` or `RefVariant` keeps the text of the node's
  source span, reported under the node's family name;
- an unknown `CharacterReplacementType` in `PlainTextRenderer` writes nothing;
  it is only reached for author names, addresses and `:doctitle:`;
- an unknown `ListType` is mapped as an unordered list.

Each arm is unreachable with 0.32.0 and cannot be exercised by a test. They are
few lines, not excluded from coverage, and the module docs say that the release
notes of each upgrade are where a new kind is found.

All text still reaches the model as text: these arms add no emitter path, and
"Content is never markup" is untouched.

### 3. Attribution and citation title: map the tree; resolve references in a literal value

`quotation` reads `attribution_inlines()` and `citetitle_inlines()` through a
new `map_attribution`, which is `map_inlines` with `SoftBreaks::Fill` and one
addition: the references in each `Text` node are resolved.

Why the addition is needed, and why it is safe:

- An unquoted or double-quoted attribute value is one `Text` node holding the
  value as typed. Asciidoctor PDF sets that value through its text formatter,
  which resolves `&#167;`, so `[quote, Ann &#167; Bob]` prints `Ann § Bob`
  there, and here today. Without the addition it would print `&#167;`.
- In a substituted tree — a `--` line or a single-quoted value — no `Text`
  node holds an ampersand: the special-characters substitution turns every `&`
  into `CharRef::Special('&')`. An escaped reference is that node followed by
  the text `#167;`, which resolving cannot touch. So the addition changes
  nothing there, and an escape works.

`map_plain_text` stays for strings: author names and addresses, revision
fields and `:doctitle:`. So does `PlainTextRenderer`: those strings are still
written by the parser's renderer, and the upstream defaults are HTML. Issue #41
asked for the renderer to be deleted; that is not possible until upstream
exposes trees for those reads, and the module docs say so.

What reaches the page changes, as the spec deltas say: formatting is kept, an
escaped reference on a `--` line or in a single-quoted value stays literal
(matching Asciidoctor PDF, and removing an entry from the open problems), and
an anchor, footnote, link, role or other unhonoured construct in an attribution
is reported. Locations: skips are reported at the quote's location, as they are
now; the tree's spans for the attribute forms are relative to the value and
are not used for locations.

The characterisation corpus gains a formatted attribution before the change,
and its expected output is updated in the commit that makes the change.

### 4. Section numbering keeps its own count

The parser now numbers as Asciidoctor does for special sections (#1488), but
`numbering.rs` exists for more than that. It also implements three approved
differences (a number under an unnumbered section has no empty half; a number
inside a nested appendix begins with its letter; a book's `[sect1]` is a
chapter), numbers parts under `:partnums:`, treats a manual page's name and
synopsis as special, and letters an appendix written at level zero. The
scratch binary shows the parser differs from ours on the first and the manual
page. Taking `section_number()` would need all of these re-applied on top of
it, which is the module as it is.

What goes is the reason given: the module docs and `watch_numbering` stop
saying that the parser numbers special sections and reads a bare `:sectnums:`
as `all`. `watch_numbering` keeps reading the entry, which is how the walk
sees a change mid-document. The section-numbering tests are not touched; they
pass unchanged, which is the evidence that nothing on the page moved.

### 5. Roles: read `Styled::roles`

`span_roles` reads `styled.roles` and splits each entry on whitespace,
de-duplicating, because upstream's list can still repeat a role (`[x x]` gives
`["x","x"]`) and a quoted entry can hold spaces. Whether the first entry was
taken as a quoted role — which `span_other_attributes` needs so as not to
report it a second time — is derived from upstream's documented rule: the
first positional entry has no shorthand, the span has no id and no `role=`,
and roles is not empty. The `HasSpan` and `ElementAttribute` imports stay only
if something else uses them. The role tests pass unchanged.

### 6. The known crash leaves the record

`[span_slice_debug_assertion]` is deleted from `fuzz/known-crashes.toml`, and
`known_crashes.rs` expects zero entries. The file and its machinery stay, as
#12 decided. `a_title_that_trips_a_debug_assertion_upstream_does_not_escape`
becomes a test that each sample renders in both profiles and that the missing
attribute is reported at the reference's line and column. That test fails on
0.31.3 in a debug build (refused) and in a release build (reported at the
wrong place), so it is the regression test for the upstream fix. The doc
comment on `contain` and the paragraph in `docs/asciidoc-support.md` stop
naming a known case.

### 7. Counters and footnotes in lists

No code changes: the parser evaluates each once. Tests in
`adocpdf-asciidoc/tests/item_contents.rs`, against the real parser, pin three
of the four rows of the open-problem table, at the
values Asciidoctor PDF prints. On 0.31.3 each of them fails.

The fourth row is a difference the user approved on 2026-12-19. A counter in
a block's attribute line, as in `[#req-{counter:req}]` above
`Requirement {req}: log in.` twice, gives the anchors `req-1` and `req-2` in
both programs, but Asciidoctor PDF prints `Requirement 1` twice (checked with
asciidoctor-pdf 2.3.24; a list before the block makes no difference). 0.32.0
prints 1, then 2, and that is kept, because the reference would otherwise
print the same number twice. It moves from the open problems to "Kept on
purpose", pinned by
`a_counter_in_a_block_attribute_line_advances_once_for_the_block_and_its_text`.

### 8. The attribute-entry limit goes

`settle-the-default-look-review` refused a document with more than 2,000
attribute entries, judged from its lines before parsing (`cost.rs`), because
0.31.3's memory grew with the attributes defined times the entries after a
block: 4,000 entries after paragraphs took 1.58 GB. 0.32.0 shares the
attribute tables (#1463): 2,000 such entries take 9.8 MB and 10,000 take 29
MB. The user approved removing the limit on 2026-12-19.

`MOST_ENTRIES`, `TooCostly::Entries` and the refusal message go, and so
does the count of entries in `cost::Count`, which nothing else read. The
tests that used that count to see which lines the preprocessor leaves out now
use what a reference in the same place adds, which tells the same thing. The
limit was never a `--limit` name, so the list of 21 names is unchanged; the
adapter test that checked `attribute-entries` could not be set goes with it.
`a_document_with_many_attribute_entries_is_parsed` parses 4,000 entries after
paragraphs, and the test of entry lines in code, comments and left-out
conditionals keeps its document under a new name,
`entry_lines_in_code_comments_and_left_out_conditionals_render`.

The two requirements this changes were added by
`settle-the-default-look-review`, which is not archived yet. That change must
be archived first; `validate` says so as information.

### 9. The attribution line after the default look

On main, after `match-default-blocks`, an attribution is set in the cite
style (9 pt, grey, upright), no longer in italic. So emphasis in it is italic
and strong is bold, as in Asciidoctor PDF, and the upright emphasis that was
listed under "Not decided yet" before the rebase is gone.

### 10. On to 0.33.0

0.33.0 (2026-12-19) came out while this change was in review. Taking it
here keeps one breaking upgrade in one change. Its dependency tree is
0.32.0's; only the version changes in `Cargo.lock`.

**The API.** Built against 0.33.0 unchanged, the crate's library fails with
23 errors, all in `parser.rs` and `inline.rs`:

- `type_()` is `kind()` on `Break`, `ListBlock` and `QuoteBlock`;
  `rendered_html_content` is `rendered_content`.
- `warnings::WarningType` is `WarningKind`, and its payloads have named
  fields (`SkippingReferenceToMissingAttribute { name, .. }`).
- Every `InlineRenderer` method takes `&RenderContext` before `dest`;
  `render_button`, `render_keyboard` and `render_menu` are one `render_ui`;
  `image_uri` takes `(target, asset_dir_key, context)`;
  `ImageFileHandler::resolve_image` takes an `ImageContext`.
- `attribute_value` returns `Cow<'_, InterpretedValue>`.
- `InlineNode::Text`, `CharRef`, `Raw` and `LineBreak` patterns need `..`,
  and `RawOrigin`, `SectionType`, `SimpleBlockStyle`, `ContentModel`,
  `ListItemMarker`, `StemNotation`, `CalloutGuard` and `Fidelity` are
  `#[non_exhaustive]`.

The migration is mechanical, as in §1. `PlainTextRenderer`'s `render_ui`
writes for each kind what the three methods wrote. A `RawOrigin` other than
`Passthrough` is read as text, which is how `Substitution` is read and what
upstream's notes advise; text reaches the model as text, so no emitter path
is added. A wildcard arm on another newly `#[non_exhaustive]` enum follows
§2.

`Parser::attribute_value` is now specified only for the parser's baseline,
not for what the last document assigned. Both of our reads of it
(`baseline_value` and `may_be_document_defined`) are of a parser that has
parsed nothing, so they stay.

**Parsing fixes.** None was asked for by this project. Each brings the
parser closer to Asciidoctor, and so may move a page:

| Upstream | What changes in the parse |
|---|---|
| #1598, #1603, #1604 | CRLF line endings are normalized in verbatim and raw blocks, delimited verse, and table cells |
| #1595, #1602 | verbatim and raw blocks lose blank edge lines after substitution; an unterminated raw block gets its substitutions |
| #1578 | indented paragraphs and list text lose the least indent of their lines, not the first line's |
| #1575, #1576, #1577 | a line after a block attached to a list item stays in the item; an indented block there ends at the next item; an attached verbatim paragraph ends at a sibling marker |
| #1592 | a standalone line comment is dropped instead of kept as an empty paragraph |
| #1572, #1573 | a fenced block's info string is split at a comma; `language` and `linenums` are resolved at parse time |
| #1591 | `MediaBlock::alt()` resolves a block image's alt text, with substitutions |
| #1623 | `IsBlock::title()` on a `Document` returns the header's title |

Where our code works around one of these, the workaround goes only with a
test that fails on 0.32.0 without it. `without_blank_ends` in
`verbatim_content` is the candidate: it trims what #1595 now trims. It also
trims the trailing spaces of the last line, which turned out to reach the
markup the same way without it. The closing delimiter the reading adds
after a block left open looked like another, since #1602 builds such a
block's content, but a block left open inside a conditional in an example
block still needs it (the counterexample is in `kept_words.txt`).

**The blank ends of a verbatim block, again.** Removing
`without_blank_ends` was premature. Upstream's `strip_blank_edge_lines`
runs only for a delimited raw or verbatim block, and stops at the first
node that is not text. So an indented literal paragraph whose first and
last lines are `{empty}` keeps both, and a listing whose first line is
`pass:[]` keeps it, where Asciidoctor PDF and 0.32.0 drop them.

Asciidoctor's rule is in `Block#content` for the verbatim content model:
after every substitution, passthroughs restored, the lines at either end
that are blank are dropped. An index term or an anchor is still a tag at
that point, not yet nothing, so a line that held one is not blank, and
stays: `(((term)))` and `[[x]]` on a first or last line leave an empty
line in the box. Our own trim kept the first and dropped the second, and
0.33.0 keeps a term's line only at the top.

The trim comes back, for every verbatim block, applied after mapping and
after the marks of the reading are taken out. Whether a line held an
index term or an anchor comes from the tree: the mapper notes the line
each one sat on as it walks the parser's nodes, and hands the text over
line by line with that note beside each line. Nothing is read back out
of the text. The trailing spaces of the last line are trimmed, as
before, so nothing else on the page moves. Whitespace here is what Ruby's
`rstrip` removes, ASCII only: a line holding a no-break space is not
blank in Asciidoctor PDF, and our old trim dropped it.

A kept line at the end is empty, so the content ends with a newline, and
the engine draws an empty last line of a `raw` element as no line at all.
The emitter's show rule for the last line puts a zero-width space before
it when it is empty, so it takes a line's height as any other line does.
The rule is only written so for content that ends with a newline; every
other block's markup is unchanged.

**A block of one empty line.** A listing whose only line held an index
term or an anchor keeps that line, and its content is the empty string:
one empty line and no line at all are written the same. Asciidoctor PDF
draws a box one line tall; we drew an empty one. The fact is in the
trim, which knows whether it kept a line, so it goes into the model
there: `Verbatim` records that its empty content is one line, and says
whether it holds any line. A character standing in for the line would
be content the author did not write. The emitter's last-line rule
treats empty content that holds a line as it treats content ending in a
newline; an empty listing holds none, and its markup is unchanged.

**Checking the page.** The corpus and the existing tests are run on 0.33.0.
A difference is compared with Asciidoctor PDF 2.3.24 on the same input. A
difference that moves to the reference is committed on its own with its
reason. A difference that would add or remove a departure from the reference
is not decided here: it is left out and listed for the user.

**Sections (#53).** `section.rs` changed only in names. A section after
`:sectnums:` set inside an unnumbered one is still `1.1`, so §4 stands.

**Source locations.** 0.33.0 adds `Display` for `Warning` (line and column
of the preprocessed source) and lets `child_blocks()` give `&Block<'src>`,
so a child's `Span<'src>` outlives the borrow. Neither changes what this
change maps; both are noted for `map-pdf-positions-to-source`.

### Dependency direction and the guard

No new crate and no new edge. `asciidoc-parser` stays confined to
`adocpdf-asciidoc`; the guard sees the same graph.

### Boundaries touched

- **Injection:** attribution text now arrives as a tree and goes through the
  same mapper as body text, into `InlineText`, and from there through
  `markup::string_literal`. No new emitter path. The `properties` module's
  attribution property is rewritten to compare the tree read with the body
  read, and is run at 50,000 cases.
- **Sandbox:** unchanged. `SafeMode::Secure`, and `PlainTextRenderer` still
  keeps `image_uri` and `icon_uri` away from the disk; the tests that count
  file reads stay.
- **Determinism:** unchanged. Upstream's new handler storage is `Arc`, and
  nothing reads the clock.

## Risks / Trade-offs

- **Other upstream fixes change what reaches the renderer** (verbatim `indent`
  and `tabsize`, a section title before a block style, a bracketed line that
  cannot start an attribute list, an inline anchor at the start of a line). →
  The corpus and the existing tests find them. Each difference is committed on
  its own; any that moves away from Asciidoctor PDF is listed for the user and
  not decided here.
- **Wildcard arms hide a new node kind from the compiler.** → They report it;
  the upgrade checklist (tasks) reads the release notes for new kinds.
- **The fuzzer may find something new in 0.32.0.** → The fuzz target is run
  after the upgrade when a nightly toolchain is available; anything found is
  reported, not recorded silently.

## Migration Plan

Single branch, `chore/asciidoc-parser-0-32`. Rollback is reverting the branch;
no data or configuration migrates.

## Open Questions

None that this change decides. Any new difference from Asciidoctor PDF found
while implementing goes to the user.
