## Context

Checked on 2026-12-17: Asciidoctor 2.0.26 with Asciidoctor PDF 2.3.24 in the
pinned container, our branch at `939d3f6`, `asciidoc-parser` 0.31.3, Typst
0.15.1.

Today `Clock::today` gives a `Date` without time or zone. The parser is given
that day's midnight as its `ReferenceTime`, hence `00:00:00 UTC`. The renderer
gives the date to Typst, and the PDF has neither `CreationDate` nor `ModDate`.

**The attributes, rendered in the reference:**

| Given | Printed |
|---|---|
| no zone set | `{localtime}` is `19:34:41 UTC` |
| `TZ=America/New_York` | `14:34:41 -0500` |
| `TZ=Asia/Kolkata` | `+0530`, and `{localdate}` is already the next day |
| `TZ=Nope/Nope` | UTC |
| `SOURCE_DATE_EPOCH=1600000000` | all eight from it, `2020-09-13 12:26:40 UTC`, whatever `TZ` is |
| `SOURCE_DATE_EPOCH=abc` | stops |
| `-a localtime=12:00:00` | `12:00:00`, no zone; `{localdatetime}` follows; `{doctime}` does not |
| `-a localdate=2001-02-03` | `{localyear}` and `{localdatetime}` follow |
| `:localtime: 08:00` in the header | `{localtime}` only; `{localdatetime}` keeps the render's |
| the same with `-a localtime=12:00` | `12:00`: the command line wins |

**The PDF's dates, rendered there** from a file last changed on 2020-05-05 at
10:00:41 UTC, with `TZ=America/New_York`:

| Given | `CreationDate` | `ModDate` |
|---|---|---|
| nothing | the render, `-05'00'` | the file, `20200505060041-04'00'` |
| no `TZ` | the render, `+00'00'` | the file, `20200505100041+00'00'` |
| the document from standard input | the render | the render |
| `SOURCE_DATE_EPOCH=1600000000` | `20200913122640+00'00'` | the same |
| `:reproducible:` in the header, or `-a` | none | none, also with `SOURCE_DATE_EPOCH` |
| `:reproducible:` below the header | the render | the file |
| `-a localdate`, `localtime`, `docdate`, `doctime` | those given | those given |
| `:localdatetime: 2001-02-03 04:05:06 +0200` in the header | that, also over `SOURCE_DATE_EPOCH` | the file |
| `:docdatetime: 1999-01-01` in the header | the render | that day's midnight, local |
| `:docdatetime: soon`, or unset | the render | the render |
| `:localdate:`, `:localtime:`, `:docdate:` in the header | the render | the file |
| `:localdatetime:` below the header | the render | the file |

So each is what its attribute says at the end of the header, read as a date; what
cannot be read is the time of the render.

### What knows the zone

`std` gives seconds in UTC and nothing else. **`jiff` 1.1.1**, approved:

| | |
|---|---|
| Features | `std`, `tz-system`, `tzdb-zoneinfo`; defaults off |
| Packages | `jiff` and `jiff-core` on Linux; 4 new ones in the lock file |
| Licence | Unlicense OR MIT; `cargo deny check licenses bans sources` passes with our `deny.toml` |
| Oldest Rust | 1.85; compiled with our 1.92 |
| Zone data on Linux and macOS | **reads** the system's, in `/usr/share/zoneinfo` and `/etc/localtime`; bundles nothing |
| On Windows | has none to read; `tzdb-bundle-platform` puts `jiff-tzdb` 1.0.0 into the program there and only there. The data made a Linux program 257 KB larger when forced in. We build for Linux only, so not enabled, and **unverified** |
| In WASM | not compiled, see D10 |

Run with seven values of `TZ`, a POSIX rule and an unknown zone among them: equal
to the reference. `TimeZone::get` finds `Europe/Lisbon` and refuses `Nope/Nope`,
an empty name, `../../../etc/passwd`, `/etc/passwd` and `Europe/../UTC`, since it
looks a name up in a list of what it found. `chrono` 0.4.46 was tried too: about
40 packages over all platforms, and an unknown `TZ` gives the machine's zone.

**Spike for `ModDate`.** Typst writes a creation date and cannot write a
modification date. An update that repeats the file's information dictionary with
both was appended to one of our PDFs, 292 bytes; `pdfinfo` reads both dates, and
the text is unchanged.

## Goals / Non-Goals

**Goals.** The reference's output with nothing set; every part can be given; the
same given values, the same bytes.

**Non-Goals.** See the proposal.

## Decisions

**D1. A moment, in the domain.** `Moment` is a `Date`, a time to the second and an
offset from UTC in minutes, each checked when built; an `Instant` is seconds since
1970 in UTC. `Clock::today` becomes three operations: the present instant, an
instant as a moment in a zone, and a date and time in a zone as a moment.
`RenderDocument` asks for the present once, so no render straddles two seconds.
`FixedClock` holds an instant and the machine's zone as an offset.

**D2. Date and time.** The date is the first one given in the order of D4, or the
clock's. The time is the first one given. Where none is, but a date is, it is
midnight; else it is the clock's. A given time without a zone, and that midnight,
are in the zone chosen by D3, or in UTC where none is.

**D3. The zone.** `local`, `UTC`, an offset such as `+02:00`, or a name such as
`Europe/Lisbon`. Whatever the moment came from is shown in it: with
`--time 14:30+02:00 --timezone UTC`, `{localtime}` is `12:30:00 UTC`, and the date
may change with it. With none chosen, the clock's moment is in the machine's zone,
which honours `TZ`; a given time keeps its own; `SOURCE_DATE_EPOCH` is in UTC. All
three are what the reference does.

A zone a document or theme names is limited to 64 letters, digits, `_`, `+`, `-`
and `/` before it gets to the port.

**D4. One order,** for date, time, zone and each format alike:

| | Source | Date and time | Zone and format |
|---|---|---|---|
| 1 | command line | `--date`, `--time` | `--timezone`, `--date-format`, `--time-format` |
| 2 | document | `:localtime: 08:00` and its kin, each itself, from where it stands | `render-timezone`, `render-date-format`, `render-time-format` in the header |
| 3 | its theme (`load-theme-files`, D14) | `render: date`, `time` | `render: timezone`, `date-format`, `time-format` |
| 4 | `SOURCE_DATE_EPOCH` | both, in UTC | |
| 5 | neither | the clock | the machine's zone, the reference's format |

It is the order of `--theme`, `pdf-theme` and the default, and that of every
presentation setting: a document overrides its theme. The command line first, and
an attribute before the environment, is the reference's as well.

The document's names start with `render-` because the theme's do, and an attribute
is named after the key it overrides.

**D5. What each changes.**

| | `localdate` `docdate` | `localyear` `docyear` | `localtime` `doctime` | `localdatetime` `docdatetime` | the PDF's dates |
|---|---|---|---|---|---|
| a date given | yes | yes | midnight, if no time is | yes | yes |
| a time given | no | no | yes | yes | yes |
| the zone | yes | yes | yes | yes | yes |
| the date format | yes | no | no | its half | no |
| the time format | no | no | yes | its half | no |

`{localdatetime}` is `{localdate}`, a space and `{localtime}`, as in the reference;
a year is always four digits. An attribute a document sets is printed as typed and
never formatted. One that an option gives cannot be changed by the document: the
first two columns and the joined ones for `--date`, the third and the joined ones
for `--time`. Where a document sets `:localtime:`, `{localdatetime}` follows, which
the user approved.

**D6. Formats.** A small `strftime` of our own, in the domain, so that a WASM host
prints the same:

`%Y %y %m %d %e %j %B %b %A %a %H %I %M %S %p %F %T %z %:z %Z %%`, and `%-d`,
`%-m`, `%-H`, `%-I` without the leading zero.

They mean what they do in Ruby, with names in English; but `%Z` is `UTC` at offset
zero and `+HHMM` elsewhere, which is how the reference prints a zone. So the
defaults are `%F` and `%T %Z`. Anything else after a `%`, an empty format, and one
longer than 200 characters are invalid. `jiff` can format, but then the port would
have to, and every host with it.

**D7. Invalid values.** On the command line a zone or format that is not valid, a
zone the machine does not know included, stops the program as a malformed `--date`
does. In a document it is reported with its location, and what D4 says next
counts, as for every setting. In a theme, by the approved rule: reported, and the
inherited value kept. An unknown `TZ` is UTC, without a word, as in the reference.

**D8. When the document is parsed twice.** The header's three attributes are known
only after the parse that needs them. So where the date and time attributes would
come out other than the first parse had them, the document is parsed once more.
`load-theme-files` uses the same step, and there is never a third parse. The
formatted texts enter the parser as a document's own attribute values would, so
`&` and `<` in a format are characters.

**D9. The PDF's dates.** As measured above, through `pdf_view`, the last step over
the file that `fix-captions-titles-and-outline` adds:

- `CreationDate` is the header's `:localdatetime:`, if it can be read as a date,
  else the render's moment, with what was given.
- `ModDate` is the header's `:docdatetime:`, if it can be read; where a date or time
  is given, or `SOURCE_DATE_EPOCH` is set, that; else the time the file was last
  changed. A given time alone is on the file's day. Text that cannot be read gives
  the render's moment.
- An option wins over the header for both. `:localdate:`, `:localtime:` and
  `:docdate:` change neither, as in the reference, although `{localdatetime}`
  follows them here.
- `reproducible` in the header leaves out both.

What counts as a date is D12. A text that is none is reported with the attribute's
location, and the render's moment is used, as the reference uses it silently.

Typst writes the first through `PdfOptions::timestamp`, into its XMP data as well.
`ModDate` is added to a copy of the information dictionary, in the update; the XMP
data has none, and nor has the reference's file any XMP data. The file's time comes
by a new operation of `SourceStore`, which takes a `SandboxedPath`. A host without
one returns none, and the render's moment is used, as the reference does for
standard input.

**D10. WASM.** `adocpdf-wasm` may not depend on `adocpdf-host`, so it has no clock,
and `std`'s panics there. A binding will bring its own `Clock`. The browser knows
the present, its zone and every named one, so it needs neither `jiff` nor zone
data. `jiff` does have a feature for it (`js`, with bundled data), should that be
preferred. Nothing here is compiled for WASM.

**D11. `SOURCE_DATE_EPOCH` replaces the clock.** The command line crate reads it
and builds a `FixedClock` from it. Nothing further in knows. A value that is not a
whole number, or names no day between the years 1 and 9999, stops the program
with the exit code of a malformed `--date`. Empty means not set.

**D12. Reading a date written in words: Ruby's rules, ported.** The reference reads
`:localdatetime:` and `:docdatetime:` with Ruby's `Time.parse`. 88 texts were read
by it in the pinned container, and by five crates (2026-12-17):

| | Version, licence | Built on | Same as Ruby, of the 69 it reads | Read differently | Not read | Read, where Ruby refuses |
|---|---|---|---|---|---|---|
| `dtparse` | 2.0.1, Apache-2.0 | chrono, rust_decimal, lazy_static | 46 | 14 | 9 | 5 |
| `parse_datetime` (uutils) | 0.18.0, MIT | **jiff 1**, winnow, num-traits | 37 | 8 | 24 | 10 |
| `interim` | 0.2.3, MIT | chrono, logos | 19 | 9 | 41 | 10 |
| `dateparser` | 0.3.1, MIT | chrono, regex, anyhow | 15 | 15 | 39 | 1 |
| `anydate` | 0.5.0, MIT OR Apache-2.0 | chrono | 8 | 26 | 35 | 4 |

- `dtparse` reads the most, but `03/02/2001` as 2 March where Ruby reads 3
  February, `Feb 2001` as the 17th, and it **prints to standard output** when it
  meets a zone name such as `CET`. With the day first, it reads `2001-02-03` as 2
  March. Its last release was in August 2024, marked as passively maintained.
- `parse_datetime` is maintained, by the project that rewrites GNU `date`, and is
  the one built on `jiff`. It reads `03/02/2001` as 2 March too, misses `3rd Feb
  2001`, `2001.02.03` and `Feb 2001`, and reads `tomorrow`, `last friday` and `3`
  relative to the present.
- Every one reads relative words that Ruby refuses: `tomorrow`, `now`, `Saturday`.

**Decision: a reader of our own, after Ruby's `Date._parse`,** in
`adocpdf-adapters` with `std` only. It reads what Ruby reads and nothing else,
which is "the option that supports more formats", since every crate above misses a
fifth of them or more, and it reads the ambiguous ones as the reference does. It is
deterministic by construction: what is missing is taken from the render's moment,
as Ruby takes it from `Time.now`, and no word means a time relative to that.

| Text | Read as, in New York |
|---|---|
| `2001-02-03 04:05:06 +0200`, `20010203T040506Z`, `Sat, 03 Feb 2001 04:05:06 GMT` | that moment |
| `3 Feb 2001`, `3rd Feb 2001`, `February 3, 2001`, `Saturday, February 3, 2001`, `3-Feb-2001`, `2001 Feb 3` | 3 February 2001, midnight |
| `03/02/2001`, `03.02.2001`, `3.2.2001`, `03-02-2001` | **3 February**: day first, as Ruby |
| `02/13/2001` | not a date (Ruby: no month 13) |
| `01-02-03` | 3 February 2001 |
| `Feb 2001` | 1 February 2001 |
| `3 Feb` | 3 February of the render's year |
| `10:30`, `2:30 pm` | that time on the render's day |
| `Draft 3 Feb 2001`, `Updated on February 3, 2001 by Ann` | 3 February 2001: other words are skipped |
| `2001-02-30`, `31 Feb 2001` | 2 and 3 March: Ruby rolls over |
| `2001-02-03 04:05:06 CET`, `… America/New_York` | the zone of D3: Ruby knows only American zone names, `UTC`, `GMT`, `Z` and military letters |
| `tomorrow`, `now`, `Saturday`, `noon`, `2001`, `2001-02`, `soon`, `v1.2` | not a date |

The full list, with Ruby's reading of each, is the test's input, and a property
compares the reader with Ruby on generated texts in the pinned container. Ruby's
`date` is under the Ruby licence or BSD-2-Clause; the reader is written from its
behaviour and tests, not translated from its C source.

**D13. The PDF's other properties.** The user decided to match them, with our own
name as producer. Read at the end of the header, as there:

| Property | From |
|---|---|
| `Author` | `author`, or `authors` where there are several |
| `Subject` | `subject` |
| `Keywords` | `keywords` |
| `Creator` | `publisher`, else the author, else empty |
| `Producer` | `producer`, else `adocpdf 0.1.0`; with `reproducible`, `adocpdf` |

Each as plain text, with references read once more, as the reference's `sanitize`
does. They go into the same copy of the information dictionary as `ModDate`, as
UTF-16 hexadecimal strings, and `Author` and `Keywords` also into Typst's
`document()` so that its XMP data agrees. The title is planned in
`match-remaining-text-differences`.

## Boundaries

- **Dependency direction.** `jiff` is added to `adocpdf-host`, a frameworks crate,
  and to no other; `adocpdf-core` and `adocpdf-domain` stay on `std`. The
  environment is read at the composition root only.
- **Determinism.** With the date and time given and no zone chosen, or a fixed one,
  every byte is fixed: the file's time is then not used. `local` asks for the
  machine's zone, and a named zone for the machine's rules about it. AGENTS.md is
  to say: "Determinism: the same input and the same given date and time produce
  byte-identical output. Nothing else may depend on the time, the zone, locale,
  ambient machine state, or map iteration order. All enter through the `Clock`
  and `SourceStore` ports."
- **Injection.** A format is an author's text and is printed as content, through
  `string_literal`. The PDF's dates are printed from checked numbers. The
  properties of D13 are an author's text inside the update: they are written only
  as hexadecimal strings, so no byte of theirs is PDF syntax, and a property states
  that through a real file.
- **Sandbox.** `jiff` opens the machine's zone files, as the C library does. A name
  from a document or theme is checked (D3) and then looked up in a list, so it
  cannot become a path. The file's time is read for a `SandboxedPath` only.

## Risks / Trade-offs

- [A document without a given date no longer gives the same bytes twice] → as the
  reference; README names the ways: `--date`, with or without `--time`,
  `SOURCE_DATE_EPOCH`, and `reproducible` where no date is printed.
- [Two checkouts of a file give two values of `ModDate`] → the same.
- [A minimal container has no zone data, so `Europe/Lisbon` is unknown there] → the
  message says that the machine has no rules for it; an offset always works.
- [A test forgets to give the time] → the end-to-end tests run with
  `SOURCE_DATE_EPOCH` unset and `TZ` set to a zone that is never UTC, so a test
  that depends on either fails everywhere and not only at midnight.

## Migration Plan

One branch, undone by reverting it. Builds that use `--date` need no change.

## Approved by the user

On 2026-12-17:

- `{localtime}` gives the time of the render, in the reference's format and the
  machine's zone, and both can be chosen. `jiff` may be used.
- `--time` beside `--date`, `SOURCE_DATE_EPOCH`, and the names `render: date` and
  `render: time` in a theme, where zone and format join them.
- The PDF's creation and modification dates match the reference, and so do its
  properties, with `adocpdf` as producer.
- A date in words is read as the reference reads it; one that cannot be read is
  reported.
- **`{docdate}`, `{doctime}`, `{docdatetime}` and `{docyear}` are the render's.**
  Example: a file last changed in May 2020 gives 2026-12-17 here and 2020-05-05
  in the reference.
- **`{localdatetime}` follows a document's own `:localtime:`.** Example:
  `:localtime: 08:00` gives `2026-12-17 08:00` here and the time of the render,
  `2026-12-17 14:41:55 -0500`, in the reference. The same holds for `:localdate:`,
  `:docdate:`, `:doctime:` and the years.

## Differences from Asciidoctor PDF

For `docs/asciidoctor-pdf-differences.md`, when this change lands.

- **Out of "Open problems":** `{localtime}` is always midnight; the PDF has no
  creation or modification date; `SOURCE_DATE_EPOCH` is not read.
- **Into, or staying in, "Kept on purpose":** the last two approved above.
- **Into "The PDF is the same, we only report more":** a `:localdatetime:` or
  `:docdatetime:` that is no date.
- **Out of "Open problems":** the PDF's properties.
- **Not a difference, but ours alone:** `--date`, `--time`, `--timezone`,
  `--date-format`, `--time-format`, the three `render-` attributes and the theme's
  keys. With none of them, the output is the reference's.

## Open Questions

None. Decided by the user on 2026-12-17: the PDF's properties match the reference
with our name as producer (D13); dates in words are read leniently, as the
reference reads them (D12), and what cannot be read is reported.
