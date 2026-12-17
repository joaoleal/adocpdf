## Context

The engine refuses `pagebreak` inside a container. `colbreak` it accepts
everywhere, and where the page has one column the next column is the next page.
A spike on the pinned engine (0.15.1) tried `colbreak(weak: true)` in a block
with a stroke or a fill, in blocks nested three deep, and in `list`, `enum`,
`terms` and `grid` items: the content divides at the break, and a border or a
background is drawn on both pieces. A *weak* one that opens or closes a block
is dropped; one that closes a list item is kept. A strong one is never dropped,
and leaves an empty bordered piece or a blank page.

Asciidoctor PDF 2.3.24, rendered with a break first, in the middle, last and
alone in each kind of block, titled and not, after a title page, between two
paragraphs and at the end of the document, and in every kind of list item:

- Content after the break continues the block on the next page. The border or
  background of the piece before it reaches the foot of the page.
- A break in last place moves what follows the block. Several in a row are one.
- A block that begins with a break begins on a new page, its title with it, and
  then breaks there: the page has the title and an empty box to its foot, and
  the content is on the page after. If the break is all it holds, that page is
  the whole of the block, and what follows is on the next.
- An open block draws nothing. Without a title, a break at its edge is as if
  the block were not there; with one, the title is alone on a page.
- An admonition or an `[abstract]` block with a title does not move: the title,
  and the admonition's label, stay where they are, and the text is on the next
  page.
- The marker or the term of a list item stays where it is, and the text of the
  item is on the next page.
- The attribution of a quote that ends with a break is after the break.

## Goals / Non-Goals

**Goals:** the same pages, with the same pieces of each block drawn on them, as
Asciidoctor PDF; no content lost; no source in which a break fails the render.

**Non-Goals:** the space between a piece's border and its text.

## Decisions

### D1 — A page break is owed to what follows it

The planner already holds back the break before a chapter until something
follows it, so that it merges with a theme change and never makes a blank page.
A written `<<<` now joins it: it sets the same flag and is planned by the same
commit. Consecutive breaks, and a break before a chapter, become one; a break
that nothing follows is none, as today, the engine having dropped it as weak.

### D2 — A break that opens a group is made before it and in it

The first version of this design moved a block that opens with a break to the
next page whole, and did not plan one holding only a break at all, so as to
leave no empty box on a page. Asciidoctor PDF does leave one, and the user
decided that the pages are to match it.

A group whose first item is a break is planned as a break, owed to the group
like any other, and then the group with the break still first in it. The box
before that break is empty and reaches the foot of its page. What is still owed
when a group ends is left to what follows it. A group holding nothing but the
break is the same case, with the rest of it empty: it has the page to itself,
and the break it ends with is owed to what follows.

Three groups differ, each as in Asciidoctor PDF (Context):

- An open block without a title, an abstract included, draws nothing, so it is
  transparent: a break at its start or its end is planned outside it, and one
  holding only a break is that break.
- An admonition or an abstract with a title is not moved by the break it begins
  with. The break inside it is still made. The model tells an abstract from an
  open block for this alone.
- A quotation that says who it is from makes the break it ends with itself,
  before the attribution.

In a list no item moves: there is no place between two items for a break, and
the marker of one that begins with a break stays where it is. The break at the
start or the end of an item is planned in that item.

Theme changes and the marks of the page count are never planned inside a group:
they are set aside on entry and placed before the group.

### D3 — The emitter chooses the engine's form

The plan has one page break. The emitter knows whether it is inside a group and
writes `colbreak(weak: true)` there and `pagebreak(weak: true)` elsewhere. The
rule is the engine's, so it belongs with the engine's adapter.

A block is as tall as what is in it, so its border would end with the text.
Flexible space before the break, `v(1fr)`, takes it to the foot of the page.

The engine drops a weak break that opens a block, so there the break is a
strong one, after an empty box: with nothing before it, the engine moves the
whole block, or the marker of a list item, to the next page instead.

In a grid cell, which is what an item of a horizontal list or a checklist is,
the engine drops a break that ends the cell. An empty space after it keeps it.

**Alternative rejected: report the break and drop it.** It was the fallback if
the engine had no form that worked. It has one.

**Alternative rejected: closing the block and opening it again.** Every kind of
group would need to know how to be divided, a list item to carry on without a
marker, and the two pieces would not be one block to the engine.

### D4 — Nothing else can break a page inside a container

The planner is the only source of page breaks: a chapter, a part, the title
page, the contents of a book, and a theme that changes the page. Only a section
can be a chapter or name a theme, and a section cannot be inside a group. The
contents can, and their breaks used to be suppressed there. They are now
planned like any other.

## Risks / Trade-offs

- [An almost empty page looks like a mistake] → It is what Asciidoctor PDF
  prints for the same source, and the user chose to match it. An author who
  does not want it puts the break before the block.
- [The engine may change what a column break does on a page of one column] →
  Layout tests cover every kind of group and would show it.
- [A document in several columns would move to the next column, not page] →
  No theme has columns. One that gains them has to revisit D3.
