# AsciiDoc support

Every construct the AsciiDoc language defines, and what `adocpdf` does with it.

Where a construct is honoured and the page still differs from Asciidoctor PDF's,
[`asciidoctor-pdf-differences.md`](asciidoctor-pdf-differences.md) says how and
why. This file says only what is rendered.

This file is the scope of every later change, and it is **executable**: the
`Status` and `Sample` columns are read by `crates/adocpdf-cli/tests/support_inventory.rs`,
which renders each sample and checks the claim. A row cannot say `honoured`
without the renderer honouring it, and a row cannot say `partial` without
naming a later tier that finishes it. A document that promises more than the
code delivers is worse than no document, so the promise is tested.

## How to read it

| Column | Meaning |
|---|---|
| **Parser** | Whether `asciidoc-parser` 0.32.0 supports it. It supports nearly everything: its conformance suite mirrors the official language documentation across all sixteen chapters. A gap below is almost always a *rendering* gap. |
| **Status** | `honoured` — rendered. `partial` — rendered incompletely, with what is missing named. `scheduled` — reported as skipped, and planned. `never` — reported as skipped, and not planned, with a reason. |
| **Tier** | Which change honours it. Tiers 1 and 2 are done. |
| **Sample** | Minimal source proving the claim, with `\n` for a line break. Required for `honoured` and `partial`; `—` otherwise. |

### Roles

Four roles are honoured, because the language gives them a typographic meaning
that does not depend on a stylesheet: `underline`, `line-through`, `big` and
`small` on a span, and `text-left`, `text-center`, `text-right`, `text-justify`
and `lead` on a paragraph.

A role is read however it is spelled: `[.warning]#x#`, `[warning]#x#` and
`[role=warning]#x#` name the same role, and `[underline big]#x#` names two.
Every other role is reported by name, and the text it enclosed is still
rendered. A role is a stylesheet class by origin — `[.warning]#x#` means
whatever a stylesheet says it means — and this renderer has no stylesheet to
consult. Inventing a presentation for it would put something on the page the
author did not ask for. When a theme can name the roles it styles, this list
stops being closed; that is the work tier 5 schedules.

The rest of a span's attribute list is reported, not honoured. An id
(`[#here]#x#`, `[id=here]#x#`) is reported as `id "here"`: nothing can link to
it until cross-references are honoured in tier 3. An option (`[%o]#x#`,
`[opts=o]#x#`) is reported as `option "o"`, and any other entry
(`[x,extra]#x#`, `[name=value]#x#`) as `attribute "extra"` or
`attribute "name=value"`. The span's text is rendered either way, and none of
these reaches the page as text. The same holds for a passthrough with an
attribute list in front of it, such as `[#here]++x++`.

A block's attribute list is treated the same way, for a section and for an item
of a list too: each explicit ID is reported in an entry of its own, however
it is spelled (`[#here]`, `[[here]]`, `[id=here]`, or `== Title [[here]]` at
the end of a section's title), and so is every role and option this renderer
does not act on. An ID the parser generated for a section
is not, because no author wrote it. `%hardbreaks` is acted on where the parser
applies it, on a paragraph and on an admonition, quote or verse written as one
paragraph under its attribute list, and reported anywhere else. Above the
document title one thing goes unreported: the parser hands over the title's
roles and the last of its IDs, so any other ID, and every option, is lost
before this renderer sees it.

A style that nothing acts on is reported, as `block style "abstract"` is for
`[abstract]` on an example, and the block's text is set without it. So are
`[partintro]` and a name this renderer does not know. `[abstract]` on a
paragraph or an open block makes it an abstract, as in Asciidoctor PDF. Where
a list or a section cannot have the style, as with `[verse]` over one, the
report says `list style` or `section style`.

What is declared about a block that does not come is reported too. An attribute
list, a title or an attribute entry at the end of a list item, with no block
after it in the item, changes nothing, as in Asciidoctor, and is reported as
`"[square]", with no block after it`. An attribute entry between the text of a
term and more of that text has no block after it either.

Skipping is never silent: an unsupported construct is reported by name and
source location, which is the line that asks for it, or for formatting in a
paragraph the line the paragraph begins on. An unsupported construct used *inline* keeps its text, so a
sentence never loses a phrase. An unsupported *block* is reported and left out
rather than re-flowed into the paragraphs around it — a table's cells poured
into the text stream would read as prose the author never wrote. Whether each
block keeps its content is settled when that construct is honoured; the tier
column says when that is.

## Inline text

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Bold | `*x*` `**x**` | yes | honoured | 1 | `A bold *word*.` |
| Italic | `_x_` `__x__` | yes | honoured | 1 | `An italic _word_.` |
| Monospace | `` `x` `` | yes | honoured | 1 | `A mono \`word\`.` |
| Highlight | `#x#` | yes | honoured | 1 | `A marked #word#.` |
| Superscript | `^x^` | yes | honoured | 1 | `E = mc^2^.` |
| Subscript | `~x~` | yes | honoured | 1 | `H~2~O.` |
| Nested formatting | `*_x_*` | yes | honoured | 1 | `Both *_at once_*.` |
| Curved quotes | `` "`x`" `` | yes | honoured | 1 | `She said "\`hello\`".` |
| Character replacements | `(C)` `--` `...` `->` | yes | honoured | 1 | `(C) 2026 -- see p. 3 ... a -> b.` |
| Typographic apostrophe | `it's` | yes | honoured | 1 | `It's here.` |
| Special characters | `<` `>` `&` | yes | honoured | 1 | `a < b & c > d.` |
| Character reference | `&#8212;` | yes | honoured | 1 | `An em dash &#8212; here.` |
| Hard line break | `+` at end of line | yes | honoured | 1 | `line one +\nline two` |
| Soft wrap (filled) | a newline inside a paragraph | yes | honoured | 1 | `a wrapped\nparagraph` |
| Attribute reference | `{name}` | yes | honoured | 1 | `:product: adocpdf\n\nBuilt with {product}.` |
| Predefined character attribute | `{nbsp}` `{rsquo}` | yes | honoured | 1 | `it{rsquo}s {cpp} at 20{nbsp}{deg}C{zwsp}.` |
| Escape | `\*x*` | yes | honoured | 1 | `Not \*bold* here.` |
| Inline passthrough | `+x+` `pass:[x]` | yes | partial (tier 3) | 1 | `Verbatim +*text*+ here.` |
| Custom role span | `[.role]#x#` | yes | scheduled | 5 | — |
| Underline, strikethrough | `[.underline]#x#` | yes | honoured | 1 | `[.underline]#ruled# and [.line-through]#struck#.` |
| Counters | `{counter:n}` | yes | scheduled | 5 | — |

**Inline passthrough** is `partial`: content is set verbatim, references
included (`+++&lt;+++` prints `&lt;`), but a passthrough that names its own
substitutions, as in `pass:q[*x*]`, does not have them applied. Its text is set
as written and it is reported. Tier 3 revisits it.

**A reference in a title set with `:doctitle:` cannot be escaped.** There,
`\&#167;` prints `§`, and so does a reference inside a passthrough. The parser
hands that title over as a finished string, in which an escaped reference and a
real one look the same. In body text, and in a quote's attribution and citation
title, which are read from the parser's tree, an escape works.

**A reference in an attribute's value is the character it names**, whether the
attribute is predefined, as `{nbsp}` is, or the document's own, as `:co:
&#167;` is. A line never ends at a no-break space. To keep a reference literal,
put a backslash before it in the value (`:code: \&#167;`), or write `&amp;#167;`
there. A block whose `subs` leaves replacements out, such as a listing with
`subs=attributes`, also prints the document's own references as written and
still resolves the predefined ones.

**A soft wrap is not a break.** A newline inside a paragraph is where the
author's editor wrapped the source, and the renderer fills the paragraph to the
measure the theme gives it: the same prose renders identically whether its
source is hard-wrapped or written on one long line. Only the `+` marker, and a
verse block, put a line ending on the page.

## Blocks

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Paragraph | (implicit) | yes | honoured | 1 | `Just a paragraph.` |
| Literal paragraph | (indented) | yes | honoured | 1 | `  indented text` |
| Literal block | `....` | yes | honoured | 1 | `....\nas typed\n....` |
| Listing block | `----` | yes | honoured | 1 | `----\ncode here\n----` |
| Fenced code block | ` ``` ` | yes | honoured | 1 | "```\ncode here\n```" |
| Source block | `[source,lang]` | yes | honoured | 1 | `[source,rust]\n----\nfn main() {}\n----` |
| Code made to fit | `[%autofit]` `:autofit-option:` | yes | honoured | 1 | `[%autofit]\n----\ncode here\n----` |
| Passthrough block | `++++` | yes | honoured | 1 | `++++\nliteral\n++++` |
| Block title | `.Title` | yes | honoured | 1 | `.A Title\n----\ncode\n----` |
| Comment | `//` `////` | yes | honoured | 1 | `// a comment\n\nText.` |
| Note admonition | `NOTE:` | yes | honoured | 1 | `NOTE: Worth knowing.` |
| Tip admonition | `TIP:` | yes | honoured | 1 | `TIP: Try this.` |
| Important admonition | `IMPORTANT:` | yes | honoured | 1 | `IMPORTANT: Do not miss.` |
| Caution admonition | `CAUTION:` | yes | honoured | 1 | `CAUTION: Careful.` |
| Warning admonition | `WARNING:` | yes | honoured | 1 | `WARNING: Mind the gap.` |
| Delimited admonition | `[NOTE]` + `====` | yes | honoured | 1 | `[NOTE]\n====\nFirst.\n\nSecond.\n====` |
| Quote block | `[quote]` + `____` | yes | honoured | 1 | `[quote,A Name,A Work]\n____\nThe words.\n____` |
| Verse block | `[verse]` + `____` | yes | honoured | 1 | `[verse]\n____\nline one\nline two\n____` |
| Example block | `====` | yes | honoured | 1 | `====\nInside.\n====` |
| Sidebar | `****` | yes | honoured | 1 | `****\nAside.\n****` |
| Open block | `--` | yes | honoured | 1 | `--\nGrouped.\n--` |
| Thematic break | `'''` | yes | honoured | 1 | `Before.\n\n'''\n\nAfter.` |
| Page break | `<<<` | yes | honoured | 1 | `Before.\n\n<<<\n\nAfter.` |
| Markdown heading | `#` … `######` | yes | honoured | 1 | `== A heading\n\nBody.` |
| Markdown blockquote | `> quote` | yes | honoured | 1 | `> A quoted line.` |
| Collapsible block | `[%collapsible]` | yes | scheduled | 4 | — |
| Roles, IDs, options | `[#id.role]` | yes | scheduled | 3 | — |
| Paragraph alignment | `[.text-left]` | yes | honoured | 1 | `[.text-center]\nCentred words` |
| Lead paragraph | `[.lead]` | yes | honoured | 1 | `[.lead]\nThe opening.\n\nBody text.` |
| Source highlighting | `:source-highlighter:` | yes | scheduled | 5 | — |
| Callouts | `<1>` | yes | scheduled | 5 | — |

**Code that is too wide** breaks inside its box. With the `autofit` option on
the block, or the `autofit-option` attribute set for every block after it, the
text is made smaller first, until its longest line fits or it has the least
size the theme allows.

**A page break inside a block** (`<<<` in an example, a sidebar, a quote, an
open block, an admonition or a list item) divides the block, which goes on on
the next page. A border or a background is drawn down to the foot of the first.
A break that closes a block moves what follows it, and the box still reaches the
foot of the page.

A break that **opens** a block is made twice, as in Asciidoctor PDF: the block
begins on a new page, where only its title and an empty box are, and its
content is on the page after. A block holding nothing but a break has a nearly
empty page to itself in the same way. Put the break before the block to avoid
both. Three things stay where they are, with the content on the next page: a
list item's marker, an admonition or an abstract with a title, and everything
around an open block without a title, which draws nothing. The attribution of a quote that
ends with a break goes after the break.

## Lists

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Unordered list | `* item` | yes | honoured | 1 | `* one\n* two` |
| Nested unordered list | `** item` | yes | honoured | 1 | `* one\n** nested\n* two` |
| Ordered list | `. item` | yes | honoured | 1 | `. first\n. second` |
| Nested ordered list | `.. item` | yes | honoured | 1 | `. first\n.. nested\n. second` |
| Description list | `term:: text` | yes | honoured | 1 | `apple:: a fruit\npear:: another` |
| List continuation | `+` | yes | honoured | 1 | `* one\n+\nStill the first item.\n\n* two` |
| Custom marker, start | `[circle]` `[start=4]` | yes | honoured | 1 | `[circle]\n* one\n* two` |
| Horizontal, Q&A lists | `[horizontal]` `[qanda]` | yes | honoured | 1 | `[horizontal]\nTerm:: A description\nOther:: Another` |
| Checklist | `* [x]` | yes | honoured | 1 | `* [x] done\n* [ ] todo` |

**Where a description goes.** On the lines below its term, indented, as in
Asciidoctor PDF. With `[horizontal]` it is beside its term, in a column of its
own, and with `[qanda]` the terms are numbered questions.

**One list or two.** A block title or an attribute list after a blank line
begins a new list, with its own title, marker and starting number, also where
the item before it ends with an attached block or a page break.

**A literal or code paragraph in an item** follows Asciidoctor. An indented
paragraph goes on to a blank line or a `+`, and what stands after an attribute
list in those lines belongs to the item. So here `b` and `c` are a list with
square markers inside `a`:

```asciidoc
* a
+
 literal
[square]
* b
* c
```

A paragraph declared as code, with `[source]`, `[listing]` or `[literal]`, ends
at the next item instead, and prints an attribute list or a `.Title` before that
item as code. To give the list after it a look of its own, leave a blank line
first.

In a description list the next term ends an indented paragraph, also with an
attribute list or a title before it, and the list goes on. After a paragraph
declared as code, an attribute list before the next term begins a new list. A
comment line is never a term: `// std:: vector` in code is code.

A comment line directly under indented text that goes on from a term is printed,
as Asciidoctor PDF prints it: put a blank line, or no indentation, before
`// TODO` here:

```asciidoc
RAM:: The memory,
  which is fast.
// TODO: check this
```

## Sections and document structure

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Document title | `= Title` | yes | honoured | 1 | `= The Title\n\nBody.` |
| Formatted title | `= *Bold* Title` | yes | honoured | 1 | `= A *Bold* Title\n\nBody.` |
| Section titles, levels 1–5 | `==` … `======` | yes | honoured | 1 | `== One\n\nBody.\n\n=== Two\n\nMore.` |
| Attribute entry | `:name: value` | yes | honoured | 1 | `:name: value\n\nText.` |
| Preamble | (implicit) | yes | honoured | 1 | `= Title\n\nPreamble text.\n\n== Section\n\nBody.` |
| Discrete heading | `[discrete]` | yes | honoured | 1 | `[discrete]\n== An aside\n\nBody.` |
| Auto and custom IDs | `[#id]` | yes | scheduled | 3 | — |
| Section numbering | `:sectnums:` | yes | honoured | 2 | `= Title\n:sectnums:\n\n== One\n\nBody.\n\n=== Inner\n\nBody.\n\n[glossary]\n== Terms\n\n== Two\n\nBody.` |
| Parts and chapters | `:doctype: book` | yes | honoured | 2 | `= Title\n:doctype: book\n:sectnums:\n:partnums:\n\n= Start\n\n== One\n\nBody.\n\n== Two\n\nBody.` |
| Special sections | `[appendix]` `[glossary]` | yes | partial (tier 5) | 2 | `= Title\n\n[appendix]\n== Extra\n\nBody.\n\n[glossary]\n== Terms\n\n[glossary]\napple:: a fruit` |
| Author and revision lines | `Name <email>` | yes | honoured | 2 | `= Title\nAnn Author <ann@example.org>\nv1.2, 2026-01-02: First draft\n:title-page:\n\nBody.` |
| Subtitle | `= Title: Subtitle` | yes | honoured | 2 | `= A *Main* Title: The Subtitle\n:title-page:\n\nBody.` |
| Table of contents | `:toc:` | yes | honoured | 2 | `= Title\n:toc:\n:toclevels: 1\n:toc-title: Contents\n\n== One\n\nBody.\n\n== Two\n\nBody.` |
| Title page | `:title-page:` | yes | honoured | 2 | `= Title: Subtitle\nAnn Author <ann@example.org>\n:title-page:\n:title-page-authors-content-with-email: \{author}, \{email}\n\nBody.` |
| Page numbers | `:page-numbering-start-at:` `:nofooter:` | yes | honoured | 2 | `= Title\n:doctype: book\n:toc:\n:page-numbering-start-at: toc\n\n== One\n\nBody.` |
| Preface title | `:preface-title:` | yes | honoured | 2 | `= Title\n:doctype: book\n:preface-title: Foreword\n\nBefore.\n\n== One\n\nBody.` |
| Section subtitle | `:title-separator:` | yes | honoured | 2 | `= Title\n:title-separator: :\n\n== Storms: A history\n\nBody.` |
| Doctype | `:doctype:` | yes | partial (tier 5) | 2 | `= Title\n:doctype: book\n\nBody.` |

**The header** is what Asciidoctor PDF makes of it. An article prints its whole
title, subtitle and separator included, at the top of its first page, and no
authors or revision. A title page has the title, the subtitle beneath it, the
authors by name and the revision as `Version 1.2, 2026-01-02: remark`. A book
has one, and an article has one under `:title-page:`, with its contents on
pages of their own. `title-separator`, `version-label` and a `title` attribute
over the title line are honoured, and `:notitle:` (or `:showtitle!:`) leaves
the header out, title page and all. Authors and revisions exist upstream only
as strings, so formatting inside one is not kept.

### Settings of the whole document

These belong to the theme, whose defaults are Asciidoctor PDF's, and a document
attribute overrides each one. `title-page`, `nofooter`, `pagenums` and
`notitle` are Asciidoctor's attributes, and the last four Asciidoctor PDF's. The
rest are only theme keys there, so
the attribute is the theme key with hyphens.

| Attribute | Theme setting | Default | Values |
|---|---|---|---|
| `title-page` | `title_page` | a book has one | set: every document has one; `false`: none has |
| `title-page-authors-content` | `title_page_authors_content` | `{author}` | text with `{author}`, `{email}`, `{url}` in it |
| `title-page-authors-content-name-only`, `-with-email`, `-with-url` | the keys under it | `{author}` | the same, for authors with no address, an email or a URL |
| `title-page-authors-display` | `title_page_authors_display` | `block` | `block`, `none` |
| `title-page-authors-delimiter` | `title_page_authors_delimiter` | a comma and a space | text |
| `title-page-revision-display` | `title_page_revision_display` | `block` | `block`, `none` |
| `title-page-revision-delimiter` | `title_page_revision_delimiter` | a comma and a space | text |
| `page-numbering-start-at` | `page_numbering_start_at` | `body` | `cover`, `title`, `toc`, `after-toc`, `body`, or a page of the body from 1 |
| `running-content-start-at` | `running_content_start_at` | `body` | the same |
| `nofooter`, `pagenums!` | the footer | shown | set, or unset |
| `pdf-page-size` | `page_size` | `A4` | a name Asciidoctor PDF knows, or two lengths: `[8in, 10in]`, `8in x 10in` |
| `pdf-page-layout` | `page_layout` | `portrait` | `portrait`, `landscape` |
| `pdf-page-margin` | `page_margin` | `[0.5in, 0.67in, 0.67in, 0.67in]` | one to four lengths, from the top and clockwise |
| `text-align` | `base_text_align` | `justify` | `left`, `center`, `right`, `justify` |

The document's attribute wins over its theme, and its theme over the default. A
section's own theme has no say in any of them, but it brings its own page: the
last four do not change that one. Each theme key is described in
[theming.md](theming.md).

- They are read in the header only. One in the body, or one whose value means
  nothing, is reported, and the theme's setting stands. `nofooter` and
  `pagenums` are the exception: the document's last word on them counts for
  every page, as in Asciidoctor PDF.
- In a header AsciiDoc replaces `{author}` with the document's first author, so
  a template is written `\{author} <\{email}>`. One with nothing of the author
  in it is refused, which catches a missing backslash. A link in a template
  waits for tier 3.
- A value loses the spaces at its ends. `&#32;` is a space that stays:
  `:title-page-authors-delimiter: &#32;and&#32;`.
- Two things Asciidoctor PDF has no attribute for: `:title-page: false` is its
  theme's `title_page: false`, and a book then shows no title, as there.
  Unsetting `title-page` in a book does nothing there and is reported here.

**Pages** count from the first page of the body, after a title page and the
contents, and the pages before it are numbered in roman. The contents, the
footer and the labels a viewer shows agree. The footer is the page number and
nothing else, on the right of an odd page and the left of an even one.

`cover` and `title` are the first page, whether or not it is a title page. `toc`
without contents, and `after-toc` where the body follows the contents, are the
body. Contents placed by a macro are part of the body. An article without a
title page has nothing before its body, so only a number changes its count. A
footer asked for from the `cover` starts at the body, there being no covers,
and takes a count that was to start before the body along with it.

**A preface title** sets a book's preamble, which is everything before its
first section, as an unnumbered chapter under it, or beside the parts if a part
comes next. A preamble that begins with an abstract is left as it is. The title
is plain text. Where it heads nothing, as in an article, it is reported.

**A section's title** is divided where the document says `title-separator` or
the section `[separator=…]`; unlike the document's own, it has no default one.
The subtitle is beneath the title, and the contents and the PDF outline have
the two in one. What is set before the title is divided with it, so with `:`
for a separator `Extra` is beneath `Appendix A`. An empty separator divides
nothing.

**Theme files** are chosen with `pdf-theme`, `pdf-themesdir` and
`pdf-fontsdir`, or with `--theme` on the command line, which wins; a section
names its own with `[theme=…]`. [theming.md](theming.md) says how a theme is
found, what it may read and what is reported.

**Covers, logos and backgrounds** are asked for with attributes nothing acts on
yet (`front-cover-image`, `title-logo-image`, `page-background-image`,
`outlinelevels` and their like). Each is reported.

**Section numbering** follows Asciidoctor PDF rather than the parser. A special
section, meaning one with a style such as `[preface]` or `[glossary]`, takes no
number and uses none up unless the document says `:sectnums: all`; a manual
page's name and synopsis sections are treated the same way. The parser agrees
about special sections, but not about a manual page, a part, or a section
under an unnumbered one, so the numbers are counted here.

Letters of appendices run through the whole document, so a subsection of an
appendix in a chapter is `A.1.`. A numbered section inside an unnumbered one, or
directly under a part with no number, is `1.`. Both, and a book's `[sect1]`
chapter, are among the
[differences kept on purpose](asciidoctor-pdf-differences.md#kept-on-purpose).

**A skipped level** is reported where Asciidoctor warns about one, in its
words: `section title out of sequence: expected level 1, got level 2`. The
section is set all the same.

**A book** has its header on a title page, and begins every part and chapter
on a new page. A numbered chapter reads `Chapter 1. Title`, and with
`:partnums:` a part reads `Part I: Title`. `chapter-signifier` and
`part-signifier` change those words, and unsetting one leaves it out. Chapters
count on from one part to the next. The parser does not number parts, so they
are numbered here. A level-2 section written straight under a numbered part,
with no chapter between, takes the part's numeral: `I.1.`.

**The table of contents** goes where the document asks: after the header, after
the preamble (`:toc: preamble`), or where the first `toc::[]` is (`:toc:
macro`). In a book it has pages of its own. A side column (`left`, `right`) is
at the top, since a page has none. `toclevels` and `toc-title` are honoured,
and `:toc-title!:` leaves the title out. An entry is the heading with its
number and formatting and without `Chapter` or `Part`.

It is reported, and none is set, where Asciidoctor PDF sets none: in a document
with no sections, at a preamble that does not exist, and at a `toc::[]` that
the document did not ask for or that comes after the first. A title or an
attribute given to the macro itself is reported too, because Asciidoctor PDF
reads only the document's.

**The header settles** the doctype and everything about the table of contents
but its title, and the settings above. An entry for one of those in the body
changes nothing, as in Asciidoctor PDF, and is reported. `sectnums`,
`sectnumlevels`, `partnums`, the signifiers and `appendix-caption` may change
anywhere, and hold from there on. Two things follow Asciidoctor PDF in the
detail: for a heading that the contents lists, the signifiers and
`sectnumlevels` are what they are where the contents stands, and an appendix
takes the `appendix-caption` that holds where the appendix ends.

**Doctype** is `partial`. `article` and `book` are honoured. `manpage` is
reported and laid out as an article: the Name section that Asciidoctor PDF
generates from `manname` and `manpurpose` is scheduled for tier 5, and until
then those two and `manvolnum` are reported wherever they are set. `inline` is
reported and laid out as an article by design: it exists to turn one paragraph
into a fragment for another document, which a PDF is not, and Asciidoctor PDF
gives it no special treatment either. Any other value is reported and laid out
as an article.

**Special sections** are `partial`. An appendix is lettered and captioned
(`Appendix A: Extra`, or whatever `appendix-caption` says). A preface, abstract,
glossary, colophon, dedication or acknowledgments section is a section, and a
`[glossary]` list is a description list. An `[abstract]` section of an article
has no number and is not in the contents. What is missing is the content that is
generated from elsewhere: a bibliography needs the references of tier 3, and an
index the index terms of tier 5. Both sections are reported by name, and
whatever was written inside one is still set. Any other section style is
reported. Appendices are lettered in order through the whole document, after
`appendix-number` if it is set.

## References

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Footnote | `footnote:[x]` | yes | partial (tier 3) | 1 | `Text.footnote:[a note]` |
| Autolink | `https://x` | yes | scheduled | 3 | — |
| URL and link macros | `https://x[t]` `link:p[t]` | yes | scheduled | 3 | — |
| Mailto | `mailto:a@b[t]` | yes | scheduled | 3 | — |
| Inline anchor | `[[id]]` | yes | scheduled | 3 | — |
| Cross-reference | `<<id>>` | yes | scheduled | 3 | — |
| Inter-document xref | `xref:d.adoc#id[t]` | yes | scheduled | 3 | — |
| Bibliography reference | `[[[a]]]` | yes | scheduled | 3 | — |
| Index term | `((term))` | yes | scheduled | 5 | — |

**Footnote** is `partial`: the marker is rendered and the construct reported,
but the note's body does not reach the page. It is not reachable from where
inline content is decoded — upstream documents `FootnoteRenderParams::text` as
carrying the unresolved ID and being "ignored in the other cases", because a
resolved footnote's content lives in the document's catalog. Tier 3 renders
footnote bodies properly.

**Inline anchor** is not honoured yet, and it prints nothing: it marks a place.
In body text the report names it by its id, so the id is not lost.

**A quote's attribution and citation title are read as body text is.** Their
formatting reaches the page, and an anchor, a role or an id on a span, a link,
an image or a footnote in them is reported, with the text a reader would see
kept. An unquoted value in the block's attribute list, as in
`[quote, *Ann* Lee]`, has no substitutions applied, so it is set as written.

**Inside a title set with `:doctitle:` nothing is reported.** An anchor
disappears without a report, and so do a role or an id on a span, where a link
points, an image and a footnote's body; the text a reader would see is kept,
unstyled. The parser hands that title over as a finished string, with nothing
left to say what was there.

## Tables

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Table | `\|===` | yes | scheduled | 3 | — |
| Column specifiers | `[cols="1,2"]` | yes | scheduled | 3 | — |
| Header and footer rows | `[%header]` `[%footer]` | yes | scheduled | 3 | — |
| Cell spans | `2+\|` | yes | scheduled | 3 | — |
| Cell alignment and style | `^\|` `>\|` `m\|` | yes | scheduled | 3 | — |
| CSV, TSV, DSV data | `format=csv` | yes | scheduled | 3 | — |
| Nested tables | `a\|` | yes | scheduled | 3 | — |

The parser hands tables over fully structured — columns, spans, alignments,
frames, header and footer rows, four data formats. Tier 3 is a rendering
problem, not a parsing one.

## Media and includes

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Block and inline image | `image::p[]` `image:p[]` | yes | scheduled | 4 | — |
| Image sizing, alt, link | `[alt,w,h]` | yes | scheduled | 4 | — |
| SVG images | `[opts=inline]` | yes | scheduled | 4 | — |
| `:imagesdir:`, `:data-uri:` | attribute | yes | scheduled | 4 | — |
| Include directive | `include::p[]` | yes | scheduled | 4 | — |
| Icons | `icon:name[]` | yes | scheduled | 5 | — |
| **Audio** | `audio::f[]` | yes | **never** | — | — |
| **Video** | `video::f[]` | yes | **never** | — | — |

**Audio and video are never supported.** A page cannot play sound or motion.
They are reported as skipped, and that will not change.

## Directives and other syntax

| Construct | Syntax | Parser | Status | Tier | Sample |
|---|---|---|---|---|---|
| Conditionals | `ifdef::` `ifeval::` | yes | scheduled | 5 | — |
| STEM | `stem:[]` `[stem]` | yes | scheduled | 5 | — |
| UI macros | `kbd:[]` `btn:[]` `menu:[]` | yes | scheduled | 5 | — |
| **Docinfo** | `docinfo.html` | yes | **never** | — | — |

**Docinfo is never supported.** It injects markup into an HTML document's head
and body; there is no such thing in a PDF.

## What the sandbox refuses regardless

Two rules sit outside this table and apply to every tier. Everything read or
written stays inside the project root, judged by where a path resolves rather
than how it is spelled — so an include pointing outside the root is refused
however it is scheduled here. What is read must also be a regular file: a named
pipe, a socket or a device, as the document, a theme or a font, is refused
without being opened, since reading one could wait for ever. The same holds
for the output, which may otherwise be a regular file or a new one.

Second, a document is refused if the parser fails abruptly while reading it.
No such case is known. The two found by fuzzing `asciidoc-parser` 0.29, an
inline `image:` macro with no target and a block attribute list combining `%`
shorthands, were fixed in 0.31.3. The one found in 0.31.3, in a debug build
only, a document title with non-ASCII text before an attribute that is not set,
such as `= Café {version}`, was fixed in 0.32.0. Each of those documents now
renders. The renderer reads nothing in the source — attribute
references are substituted before macros, so no rule about the source text
could predict a failure — and catches it at the parse call instead, reporting
an ordinary error that names the document and says the parser, not the
document, is at fault.

**No character is refused.** Earlier versions refused the Unicode
noncharacters U+FDD0–U+FDEF and the private-use characters U+E000–U+E003,
because inline structure was marked internally with characters a document
could otherwise type. Inline structure is now read from the parser's tree, so
every character a document contains is content and renders as text — drawn
with a glyph if the font has one. They also refused a vertical tab or form
feed, and a carriage return followed by whitespace other than a line feed,
because the parser did not return from them; it now does, and those documents
render too.
