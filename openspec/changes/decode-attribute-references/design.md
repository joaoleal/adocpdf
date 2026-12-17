# Design

## Context

See proposal.md for the motivation. Measured on this branch with a throwaway
program, and against Asciidoctor PDF 2.3.24 (Asciidoctor 2.0.26) by rendering
the same sources and reading the PDF's text.

### The cause

The parser replaces `{nbsp}` by its value, `&#160;`, after the step that escapes
special characters. A reference that arrives this way is not recognised as one.
The tree for `A{nbsp}B` is:

```text
Text "A"
Raw  "&"      origin: Substitution   location: {nbsp}
Text "#160;"                         location: {nbsp}
Text "B"
```

`Raw` means that the bytes go to the output as they are. In HTML that is enough,
since a browser reads `&#160;`. `Builder::node` takes both nodes as text, and
the page shows the code. A reference typed directly is a `CharRef::Entity`,
which the builder resolves.

### What Asciidoctor does

Two kinds of value behave differently, and the difference decides every case:

- A **predefined** value is stored as `&#160;` and is never escaped. It is a
  reference in the output whatever else the block does.
- A value **from an attribute entry** is escaped when it is set: `:co: &#167;`
  is stored as `&amp;#167;`. The replacements step turns `&amp;#167;` back into
  `&#167;`, and treats a backslash before it as an escape. A block without that
  step prints `&#167;`.

| Source (`:co: &#167;`, `:esc: \&#167;`) | Today | Asciidoctor PDF |
|---|---|---|
| `{co}`, `{rsquo}`, `{cpp}` | `&#167;`, `&#8217;`, `C&#43;&#43;` | `§`, `’`, `C++` |
| `:x: &amp;#167;`, `{x}` | `&amp;#167;` | `&#167;` |
| `{esc}` | `\&#167;` | `&#167;` |
| `{amp}#167;`, `{amp}lt;` | `&#167;`, `&lt;` | `§`, `<` |
| `{backslash}{nbsp}` | `\&#160;` | `\` and a no-break space |
| listing, `subs=attributes`: `{co}`, `{cpp}`, `&#167;` | all three as codes | `&#167;`, `C++`, `§` |
| listing, `subs=attributes+`: `{co}`, `{cpp}` | `&#167;`, `C&#43;&#43;` | `&amp;#167;`, `C&#43;&#43;` |
| `image:x.png[A & B]` | `A &amp; B` | `A & B` |

Twenty-five values of `subs` were then compared in five kinds of block, 125
cases. Resolving every reference agreed with Asciidoctor PDF except in the
second kind of value, and there the exceptions were the blocks without
replacements, as the model above says. (The remaining differences are in the
parser and listed under Upstream.)

## Goals / Non-Goals

**Goals:**

- Asciidoctor PDF's result for every predefined attribute and for both kinds of
  value, without making any source that prints correctly today print wrongly.

**Non-Goals:**

- Reproducing Asciidoctor's double escaping under `subs=attributes+`.

## Decisions

### D1: Recognise the pair where the tree is walked

`Builder::nodes` looks at each node together with its next sibling. A raw `&`
from a substitution followed by text that starts with a reference is that
reference. The character goes into the text, the rest of the text node follows,
and both nodes are consumed. Anything else is mapped as before.

The character is written once and never looked at again, so `&amp;#167;` gives
`&#167;`. Only siblings are paired: `*{amp}*#167;` stays as it is, as in
Asciidoctor. The loop takes a shorter slice each time, so no mutant can make it
run forever.

This reads a reference from two text-bearing nodes the tree already marks as raw
output. No structure is read from a string, and the result is one character of
text. `leading_reference` is shared with `resolve_references`, so typed,
attribute-borne and attribution references all follow one rule.

*Alternative: resolve references in the gathered text when it is flushed.*
Simpler to write, and wrong. By then `&#167;` from a passthrough, an escape and
an attribute are the same characters, so the first two would be resolved too.

### D2: Keep a reference literal exactly where Asciidoctor does

This matters only when the text before it ends in a backslash, or when the block
leaves replacements out. The question is then whether the value came from an
attribute entry. The raw node's location is the source text it replaced, such as
`{co}`, and a parser with no document loaded knows the predefined values. If
such a parser has a value containing `&` for that name, the attribute is
predefined. This asks the parser instead of copying its table, so a predefined
attribute added later is covered.

- Entry-defined, after a backslash: the backslash goes and the reference stays.
- Entry-defined, replacements omitted: the text stays as it is.
- Predefined, or an ampersand typed in a block that does not escape: resolved.

The parser gives that location for each value except in a block it took an
indent off, where every node has the whole block as its location. Nothing then
says which attribute a value came from, so it is treated as the document's. In
an indented literal paragraph with `subs=attributes` this leaves `{cpp}` a code,
as it prints today.

A backslash counts only if it was written as one. `&#92;` is a resolved
character, so `:x: &#92;&#167;` prints `\§`. The property in tasks.md 1.3 found
this while the change was being written.

*Alternative: resolve always.* A listing with `subs=attributes` prints
`{co}` correctly today and would then print `§`: a regression.

### D3: Read `subs` to learn whether replacements follow attributes

The parser applies a block's `subs` and does not expose the resolved list
(`substitution_group()` returns the default, and the function that resolves a
custom one is `pub(crate)`). A new module, `substitutions`, answers the one
question needed. It follows Asciidoctor's `resolve_subs`: names and groups in
order, `+name`, `name+` and `-name` as modifiers of the block's default, first
occurrence kept.

The answer is passed as `Replacements::Applied` or `Replacements::Omitted` to
`map_inlines_under`. `map_inlines` keeps its signature and means `Applied`, so
other callers, including those on `render-document-structure`, are unaffected.
Paragraphs, quotations and verbatim blocks pass their own answer. Headings,
titles and terms have no `subs`. An admonition paragraph is always `Applied`,
because the parser ignores `subs` there.

*Alternative: never resolve entry-defined references in a block with `subs`.*
Shorter, but `subs=normal` on a listing and `subs=-macros` on a paragraph would
go on printing codes.

### D4: Text carried as a string is resolved whole

The alternative text of an image or icon, the label of a button, keys, a menu
path, and the target of a link or cross-reference with no text of its own reach
the builder as strings. The parser gives them in output form: typed `A & B`
arrives as `A &amp; B`, `&#167;` as itself, and an escaped `\&#167;` as
`&amp;#167;`. `resolve_references` gives the right answer for all three, and for
a value spliced in raw. It was checked against Asciidoctor PDF for each.

Where replacements are omitted these strings are left as they are today.

A passthrough that names its substitutions keeps its author's text and is not
touched, nor is mathematical notation: Asciidoctor PDF prints both as written.

### D5: Filling leaves no-break spaces alone

`fill` collapses a run of whitespace holding a newline, and `finish` trims
trailing whitespace. Both use Unicode's definition, which includes U+00A0,
U+2007 and U+202F. Those three mean "do not break here", so they are no longer
treated as whitespace there. A typed no-break space gains the same protection.
The set is exactly the spaces Unicode gives the line-breaking class GL.

The engine was checked directly: over 59 indents, two words joined by `{nbsp}`
or by `-{wj}` were never divided, and the same words joined by a space or by
`{zwsp}` were. `{zwsp}` and `{wj}` draw no glyph.

## Boundaries

- **Injection**: an attribute's value is content and reaches the output only
  through `markup::string_literal`. A test sends `"`, `\` and `#` this way.
- **Determinism**: the parser asked in D2 is built with no document and reads
  nothing.
- **Sandbox**: untouched.
- **Dependency direction**: nothing new; the architecture guard sees no change.

## Upstream

For `asciidoc-parser`, recorded here and **not posted**:

1. A reference inside an attribute's value is split into a raw `&` and text. A
   `CharRef::Entity` there, as for a typed one, would remove D1 and D2.
2. A block's resolved substitutions are not exposed, which is why D3 exists.
3. `subs` on an admonition paragraph is ignored: `[subs=none]` before
   `NOTE: {cpp}` still replaces the attribute. Asciidoctor prints `{cpp}`.
4. In a block whose indent is removed, every inline node has the block's span as
   its location.
5. The one-letter names for passthroughs (`a`, `n`) are accepted in a block's
   `subs`. Asciidoctor rejects them there with a warning.

## Remaining differences from Asciidoctor PDF

All but the first print today as they will after this change:

- An entry that sets its value with `pass:[\&#167;]` prints `&#167;`;
  Asciidoctor PDF prints `\§`. Today it prints `\&#167;`, also wrong.
- In a block without replacements, a reference an entry takes from `pass:[…]` or
  from a predefined attribute (`:x: a{nbsp}b`) stays a code. The tree does not
  say how the value was built.
- In an indented literal paragraph without replacements, a predefined attribute
  stays a code (D2).
- In `[quote, Ann {co}]`, with no quotes around the name, Asciidoctor PDF prints
  the code of an entry-defined reference. It prints `§` here, and for
  `[quote, 'Ann {co}']` both do. The parser's string is the same for both, the
  limit `fix-attribution-plain-text` accepted.
- `{cxx}` prints `C++`. The released Asciidoctor does not know it; the language
  does.
- `\&hellip;` in an entry keeps its backslash, because the name is not one we
  resolve.

## Risks / Trade-offs

- [D3 repeats a rule the parser owns] → One function answering one question,
  tested against the 125 measured cases' outcomes. If it is wrong, an
  entry-defined reference in a block with unusual `subs` prints as a code or as
  a character; nothing else depends on it.
- [A later parser represents these references differently] → If it sends
  `CharRef::Entity`, the builder already resolves that. The tests go through the
  real parser.
