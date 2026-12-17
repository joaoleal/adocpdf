## Context

The engine refuses `pagebreak` inside a container. `colbreak` it accepts
everywhere, and where the page has one column the next column is the next page.
A spike on the pinned engine (0.15.1) tried `colbreak(weak: true)` in a block
with a stroke or a fill, in blocks nested three deep, and in `list`, `enum`,
`terms` and `grid` items: the content divides at the break, and a border or a
background is drawn on both pieces. A *weak* one that opens or closes a block
is dropped; one that closes a list item is kept. A strong one is never dropped,
and leaves an empty bordered piece or a blank page.

Asciidoctor PDF, rendered in each kind of block (example, sidebar, open, quote,
admonition, every kind of list item, and nested): content after the break
continues the block on the next page; a block whose first line is the break
starts on the next page, title and all; a break in last place moves what
follows the block; several breaks in a row are one.

## Goals / Non-Goals

**Goals:** the same pages as Asciidoctor PDF; no content lost; no source in
which a break fails the render.

**Non-Goals:** the spacing around the two pieces.

## Decisions

### D1 — A page break is owed to what follows it

The planner already holds back the break before a chapter until something
follows it, so that it merges with a theme change and never makes a blank page.
A written `<<<` now joins it: it sets the same flag and is planned by the same
commit. Consecutive breaks, and a break before a chapter, become one; a break
that nothing follows is none, as today, the engine having dropped it as weak.

### D2 — A break on the edge of a group is planned outside it

While a group is planned, what is owed when its first item arrives cannot be
placed before that item, since the engine would drop it there. It is handed to
whatever holds the group, which places it before the group, or hands it on if
the group is itself first. What is still owed when the group ends is left to
what follows the group. A block's title is held back with the break, so the
two move together.

An example, sidebar or open block holding a page break and nothing else is not
planned at all: an empty box would be all there was to see.

In a list, only the first item hands its break out. One owed at the start or
end of any other item is planned at the end of the item before it, where the
engine keeps it: there is no place between two items to put one.

Theme changes and the marks of the page count are never planned inside a group
this way: they are set aside on entry and placed before the group.

### D3 — The emitter chooses the engine's form

The plan has one page break. The emitter knows whether it is inside a group and
writes `colbreak(weak: true)` there and `pagebreak(weak: true)` elsewhere. The
rule is the engine's, so it belongs with the engine's adapter.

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

- [The engine may change what a column break does on a page of one column] →
  Layout tests cover every kind of group and would show it.
- [A document in several columns would move to the next column, not page] →
  No theme has columns. One that gains them has to revisit D3.
