## MODIFIED Requirements

### Requirement: Rendering is deterministic

Rendering the same source with the same configuration and the same given date
and time SHALL produce byte-identical PDF output, regardless of when it runs, on
which machine, under which locale, or in which order internal collections happen
to be traversed, unless the author chooses the machine's zone or its rules for a
named one. Where no date or time is given, output MAY differ only in the date
and time of the render and of the source file.

#### Scenario: Repeated renders match byte for byte

- **WHEN** the same source is rendered twice with the same configuration and the
  same given date and time
- **THEN** the two output files are byte-identical

#### Scenario: The embedded date is supplied, not observed

- **WHEN** a document that displays the current date is rendered twice with the
  same supplied date but at different wall-clock times
- **THEN** both outputs show the supplied date
- **AND** the two output files are byte-identical

#### Scenario: Two machines in two zones

- **WHEN** a document that prints `{localdatetime}` is rendered with the same
  given date and time where the zone is New York and where it is Kolkata, from
  files last changed at different times
- **THEN** the two output files are byte-identical

#### Scenario: Nothing is given

- **WHEN** a document that prints `{localtime}` is rendered at 10:00 and at 11:00
  with no date or time given
- **THEN** each output shows its own time, and nothing else on the page differs

## ADDED Requirements

### Requirement: A document can print when it was rendered

`{localdate}`, `{localtime}`, `{localdatetime}` and `{localyear}` SHALL give the
date and time of the render, and so SHALL `{docdate}`, `{doctime}`,
`{docdatetime}` and `{docyear}`. A date SHALL be `YYYY-MM-DD` and a time
`HH:MM:SS` followed by `UTC` where the offset is zero and by the offset as `+HHMM`
or `-HHMM` elsewhere. All of them SHALL describe one moment, in the machine's time
zone, unless something else is asked for.

#### Scenario: In a zone behind UTC

- **WHEN** a document that prints `{localdatetime}` is rendered in New York on 17
  December 2026 at 14:34:41
- **THEN** the page shows `2026-12-17 14:34:41 -0500`

#### Scenario: Summer time

- **WHEN** it is rendered there on 1 July 2026 at noon
- **THEN** the page shows `2026-07-01 12:00:00 -0400`

#### Scenario: A day ahead

- **WHEN** it is rendered in Kolkata when it is 19:34 UTC on 17 December 2026
- **THEN** every date among them is 18 December

#### Scenario: The zone is not known

- **WHEN** `TZ` names a time zone that does not exist
- **THEN** the render succeeds, and the time is in UTC

### Requirement: The command line can give the date and the time

`--date YYYY-MM-DD` SHALL give the date and `--time HH:MM[:SS]`, with an optional
`Z`, `+HH:MM` or `-HH:MM`, the time. A date without a time SHALL be midnight. A
time without a date SHALL be on the day of the render. A time without a zone, and
that midnight, SHALL be in the chosen zone, or in UTC where none is chosen. What
an option gives SHALL win over the document, its theme and the environment.

#### Scenario: Both

- **WHEN** a document is rendered with
  `--date 2026-08-16 --time 14:30:15+02:00`
- **THEN** `{localdatetime}` and `{docdatetime}` are `2026-08-16 14:30:15 +0200`

#### Scenario: A date alone

- **WHEN** it is rendered with `--date 2026-08-16`
- **THEN** `{localdatetime}` is `2026-08-16 00:00:00 UTC`, whatever the time is

#### Scenario: A time alone

- **WHEN** it is rendered with `--time 14:30`
- **THEN** `{localtime}` is `14:30:00 UTC` and `{localdate}` the day of the render

#### Scenario: The document says otherwise

- **WHEN** its header sets `:localtime: 08:00` and it is rendered with
  `--time 14:30`
- **THEN** `{localtime}` is `14:30:00 UTC`

#### Scenario: A time that does not exist

- **WHEN** it is rendered with `--time 25:00` or `--time noon`
- **THEN** the program stops before it reads the document, with the exit code of
  a malformed `--date`, and writes no file

### Requirement: The time zone can be chosen

`--timezone`, or else the header's `render-timezone`, SHALL choose the zone in
which every date and time of the render is given: `local`, `UTC`, an offset as
`+HH:MM` or `-HH:MM`, or the name of a zone the machine knows. A given time with a
zone of its own SHALL be converted to it. The years and the PDF's dates SHALL
follow.

#### Scenario: UTC

- **WHEN** a document is rendered in New York at 14:34:41 with `--timezone UTC`
- **THEN** `{localtime}` is `19:34:41 UTC`

#### Scenario: A named zone in the header

- **WHEN** a header sets `:render-timezone: Europe/Lisbon` and the document is
  rendered with `--date 2026-07-01 --time 12:00`
- **THEN** `{localdatetime}` is `2026-07-01 12:00:00 +0100`

#### Scenario: A time in another zone

- **WHEN** it is rendered with
  `--date 2026-08-16 --time 00:30+02:00 --timezone UTC`
- **THEN** `{localdatetime}` is `2026-08-15 22:30:00 UTC`

#### Scenario: A zone that does not exist

- **WHEN** `--timezone Nope/Nope` is given
- **THEN** the program stops with the exit code of a malformed `--date`, names the
  zone, and writes no file

#### Scenario: A document's zone that does not exist

- **WHEN** a header sets `render-timezone` to `Nope/Nope` or to
  `../../etc/passwd`
- **THEN** the report names the attribute, with its location
- **AND** the document is rendered as if it did not set it

### Requirement: The format of dates and times can be chosen

`--date-format`, or else the header's `render-date-format`, SHALL set how
`{localdate}` and `{docdate}` are printed, and `--time-format` or
`render-time-format` `{localtime}` and `{doctime}`. `{localdatetime}` and
`{docdatetime}` SHALL be the two with a space between. The years, what a document
sets itself, and the PDF's dates SHALL NOT change. With none set, the formats
SHALL be `%F` and `%T %Z`.

#### Scenario: A date in words

- **WHEN** a document is rendered with `--date 2026-08-06 --time 14:30`
  `--date-format '%A, %-d %B %Y' --time-format '%H:%M'`
- **THEN** `{localdatetime}` is `Thursday, 6 August 2026 14:30`
- **AND** `{localyear}` is `2026`

#### Scenario: A format in the header

- **WHEN** a header sets `:render-time-format: %H:%M` and nothing else is given
- **THEN** `{localtime}` and `{doctime}` are the time of the render without seconds
  or zone, and `{localdate}` is as without it

#### Scenario: A document's own time

- **WHEN** that header also sets `:localtime: 8 o'clock`
- **THEN** `{localtime}` is `8 o'clock`

#### Scenario: Characters that mean something

- **WHEN** the date format is `%d & <%m>` and the date 6 August
- **THEN** the page shows `06 & <08>`, and no formatting or rendering instruction
  results from it

#### Scenario: A format that is not valid

- **WHEN** a format is empty or contains `%Q`, or ends in a single `%`
- **THEN** from the command line the program stops with the exit code of a
  malformed `--date`
- **AND** from a header the attribute is reported, and the format is the one that
  would hold without it

### Requirement: A document can set its date and time attributes

A document SHALL be able to set each date and time attribute, from where it
stands on, and any text SHALL be accepted. The attribute SHALL win over the
theme, the environment and the clock, and not over the command line. The joined
attribute and the year SHALL follow a date or time that the document sets.

#### Scenario: A time in the header

- **WHEN** a header sets `:localtime: 08:00`, no option is given, and the day is 17
  December 2026
- **THEN** `{localtime}` is `08:00`, `{localdatetime}` is `2026-12-17 08:00`, and
  `{doctime}` is the time of the render

#### Scenario: Text that is no time

- **WHEN** a header sets `:localtime: soon`
- **THEN** `{localtime}` is `soon`, and the render succeeds

### Requirement: SOURCE_DATE_EPOCH gives the date and the time

Where the environment variable `SOURCE_DATE_EPOCH` holds a whole number, the
program SHALL use that many seconds after 1970-01-01 00:00 UTC in place of the
clock, in UTC unless a zone is chosen. Where it holds anything else but nothing,
the program SHALL stop.

#### Scenario: A reproducible build

- **WHEN** `SOURCE_DATE_EPOCH` is `1600000000` and the zone is New York
- **THEN** `{localdatetime}` is `2020-09-13 12:26:40 UTC`
- **AND** a second render gives the same bytes

#### Scenario: An option is given as well

- **WHEN** it is rendered with `--date 2026-08-16` too
- **THEN** `{localdatetime}` is `2026-08-16 00:00:00 UTC`

#### Scenario: It is not a number

- **WHEN** `SOURCE_DATE_EPOCH` is `abc`
- **THEN** the program stops, names the variable, and writes no file

### Requirement: The PDF says when it was made

The PDF's creation date SHALL be the date and time of the render, or what the
command line, the theme or the environment gives, or the header's
`:localdatetime:` where that is a date and no option is given. It SHALL carry its
offset from UTC. Where the header sets `reproducible`, the PDF SHALL have neither
this date nor a modification date.

#### Scenario: A given date and time

- **WHEN** a document is rendered with `--date 2026-08-16 --time 14:30:15+02:00`
- **THEN** a PDF reader shows 16 August 2026, 14:30:15 +02:00 as its creation date

#### Scenario: A date in the header

- **WHEN** a header sets `:localdatetime: 2001-02-03 04:05:06 +0200`
- **THEN** that is the creation date, also where `SOURCE_DATE_EPOCH` is set

#### Scenario: A date in words

- **WHEN** it sets `:localdatetime: Saturday, February 3, 2001` or
  `:localdatetime: 03/02/2001`
- **THEN** the creation date is 3 February 2001, midnight, in the zone of the render

#### Scenario: A header that is no date

- **WHEN** it sets `:localdatetime: soon` or `:localdatetime: tomorrow`
- **THEN** the creation date is that of the render
- **AND** the report names the attribute, with its location

#### Scenario: A time alone in the header

- **WHEN** it sets only `:localtime: 08:00`
- **THEN** the creation date is that of the render, and nothing is reported

#### Scenario: A document that wants none

- **WHEN** its header sets `reproducible` and no date is given
- **THEN** the PDF has neither date
- **AND** two renders at different times give the same bytes, if the document
  prints no date or time

### Requirement: The PDF says when its source was last changed

The PDF's modification date SHALL be the header's `:docdatetime:` where that is a
date and no option is given; or else what the command line, the theme or the
environment gives; or else the time the source file was last changed, in the zone
of the render. Where `:docdatetime:` is no date, or the file's time is not known,
it SHALL be the creation date of a document that sets nothing.

#### Scenario: A file

- **WHEN** a file last changed on 5 May 2020 at 10:00:41 UTC is rendered in New
  York, and nothing is given
- **THEN** the modification date is `2020-05-05 06:00:41 -04:00`

#### Scenario: SOURCE_DATE_EPOCH

- **WHEN** it is rendered with `SOURCE_DATE_EPOCH` set to `1600000000`
- **THEN** both dates are `2020-09-13 12:26:40 +00:00`

#### Scenario: A date in the header

- **WHEN** its header sets `:docdatetime: 1999-01-01`
- **THEN** the modification date is midnight of that day in New York

#### Scenario: A header that is no date

- **WHEN** its header sets `:docdatetime: soon`
- **THEN** the modification date is that of the render, and the render succeeds
- **AND** the report names the attribute, with its location

### Requirement: A date in the header is read as Asciidoctor reads it

Where a date is read from the header for the PDF, it SHALL be read as Ruby's
`Time.parse` reads it: numeric forms with the day before the month, names of months
and days in English, other words skipped. A part that is missing SHALL come from
the render's moment as there. A word that names a time relative to the present
SHALL NOT be read.

#### Scenario: Ambiguous numbers

- **WHEN** the text is `03/02/2001`
- **THEN** it is 3 February 2001

#### Scenario: A month that does not exist

- **WHEN** the text is `02/13/2001`
- **THEN** it is not a date, and is reported

#### Scenario: Missing parts

- **WHEN** the text is `3 Feb` or `10:30`, and the render is on 17 December 2026
- **THEN** it is 3 February 2026, or 17 December 2026 at 10:30

#### Scenario: Words that are not dates

- **WHEN** the text is `tomorrow`, `now`, `Saturday` or `noon`
- **THEN** it is not a date, and is reported

### Requirement: The PDF's properties are those of the reference

The PDF SHALL carry as author the document's `author`, or `authors` where there are
several; as subject `subject`; as keywords `keywords`; as creator `publisher`, else
the author; and as producer `producer`, else `adocpdf` with its version, which is
left out where the header sets `reproducible`. Each SHALL be plain text.

#### Scenario: A full header

- **WHEN** a header names two authors and sets `:subject: S`, `:keywords: a, b`
  and `:publisher: P`
- **THEN** a PDF reader shows both authors, `S`, `a, b`, `P` and `adocpdf` with
  its version

#### Scenario: Nothing set

- **WHEN** a document sets none of them
- **THEN** the creator is empty and the producer is `adocpdf` with its version

#### Scenario: Text that looks like PDF syntax

- **WHEN** a subject is `a) /Title (b <<`
- **THEN** a PDF reader shows it as typed, and the file is otherwise unchanged
