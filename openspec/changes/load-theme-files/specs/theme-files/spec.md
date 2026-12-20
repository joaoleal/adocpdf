## Purpose

Reading Asciidoctor PDF theme files, so that an author controls how a document
looks with the themes, names and habits they already have, and always learns
what a theme asked for and did not get.

## ADDED Requirements

### Requirement: An Asciidoctor PDF theme file works unchanged

The system SHALL read theme files in Asciidoctor PDF's theme language. A file
that Asciidoctor PDF 2.3 accepts SHALL be accepted without an edit, and each key
it sets SHALL have the same effect as there or be reported.

#### Scenario: A theme written for Asciidoctor PDF

- **WHEN** a theme that extends `default` sets `page: margin: [1in, 1in]` and
  `base: font-size: 12`
- **THEN** the document has those margins and that size
- **AND** nothing is reported for those keys

#### Scenario: Nested, flat and hyphenated keys

- **WHEN** one theme writes `base: {font-size: 12}` and another
  `base_font_size: 12`
- **THEN** both mean the same

#### Scenario: A deprecated name

- **WHEN** a theme sets `literal: font-color`
- **THEN** it has the effect of `codespan: font-color`
- **AND** the report says which name replaces it

#### Scenario: A file that is not YAML

- **WHEN** the document's theme file cannot be read as YAML
- **THEN** the report names the file, the line and what is wrong
- **AND** the document is rendered with the default theme

### Requirement: Values mean what they mean in Asciidoctor PDF

Values SHALL be read by that language's rules: lengths in `pt`, `in`, `mm`,
`cm`, `px`, `pc`, `%`, `vw` and `vh`; arithmetic with spaced operators and
`round`, `floor` and `ceil`; `$key` for a value set before; colours as three or
six hexadecimal digits with or without quotes or `#`, as RGB or CMYK lists, or
as `transparent`. A colour SHALL never be read as a number or a comment.

#### Scenario: Arithmetic on a variable

- **WHEN** a theme sets `base: font-size: 10` and
  `heading: h1-font-size: floor($base-font-size * 2.6)`
- **THEN** that heading is 26 points

#### Scenario: Colours that YAML would misread

- **WHEN** a theme writes `font-color: 000000`, `font-color: #333` or
  `font-color: 1e1e10`
- **THEN** each is that colour

#### Scenario: A variable of the author's own

- **WHEN** a theme sets `brand: blue: 0000AA` and uses `$brand-blue`
- **THEN** the value is used, and `brand_blue` is not reported

#### Scenario: A variable that does not exist

- **WHEN** a value names `$nope`
- **THEN** the report names it, with its file and line
- **AND** the key keeps the value it would have without that line

#### Scenario: A value that means nothing after a parent's `~`

- **WHEN** `brand` sets `base: font-color: ~`, and a theme that extends it
  sets `base: font-color: zzz`
- **THEN** the text is drawn as under `brand`, and the key is reported

#### Scenario: A value that means nothing after a parent's

- **WHEN** `brand` sets `base: font-size: 12`, and a theme that extends it sets
  `base: font-size: abc`
- **THEN** the text is 12 points, and the key is reported with its file and
  line

### Requirement: A theme names the language words are divided in

`base_hyphens` SHALL name a language as the reference's hyphenation library
names it, `en_us` or `de`, with a hyphen read as an underscore and any case.
`true`, an empty name and any value but text SHALL mean the document's `lang`,
read the same way; `en`, and a document with no `lang`, SHALL mean `en_us`.

#### Scenario: A language as the reference names it

- **WHEN** a theme sets `base: hyphens: en_us` and justified text
- **THEN** the PDF is written, and long words are divided at the end of a
  line by English rules

#### Scenario: The document's language

- **WHEN** a document sets `:lang: de` and its theme sets `base: hyphens: true`
- **THEN** words are divided by German rules

#### Scenario: A document's language the reference does not know

- **WHEN** a document sets `:lang: xx` and its theme sets `base: hyphens: true`
- **THEN** the report names the key, with its file and line, and the language
- **AND** the PDF is written, with the value the key would have without that
  line

#### Scenario: A language the parent theme gave

- **WHEN** `brand` sets `base: hyphens: de`, and a theme that extends it sets
  `base: hyphens: en-GB`
- **THEN** words are divided by German rules, and the key is reported

#### Scenario: A language the reference does not know

- **WHEN** a theme sets `base: hyphens: en-GB`
- **THEN** the report names the key, with its file and line
- **AND** the key keeps the value it would have without that line
- **AND** the PDF is written

#### Scenario: A language with no rules for dividing words here

- **WHEN** a theme sets `base: hyphens: id`
- **THEN** the report says once that words in it are not divided
- **AND** the PDF is written, with no word divided

### Requirement: A theme can extend others

`extends` SHALL name one theme or several, loaded in order before the file's
own keys: a theme that ships with the system, a file beside this one when it
begins with `./`, or a file in the themes directory. Each SHALL be loaded once
unless marked `!important`. A theme that extends nothing SHALL begin from the
few values Asciidoctor PDF begins from, and not from the default theme.

#### Scenario: A chain

- **WHEN** `b` extends `./a-theme.yml`, which extends `default`
- **THEN** the keys of `b` win over those of `a`, and those over the default's

#### Scenario: Nothing extended

- **WHEN** a theme extends nothing and sets one colour
- **THEN** headings have no margins and no size of their own, as there

#### Scenario: A theme that extends itself

- **WHEN** two theme files extend each other
- **THEN** the render ends, each having been loaded once

#### Scenario: What is extended does not exist

- **WHEN** a document's theme extends a theme that cannot be found
- **THEN** the report names it and the file that asked for it
- **AND** the document is rendered with the default theme

### Requirement: The document and the command line choose the theme

The document's theme SHALL be the one `--theme` names, or else the header's
`pdf-theme`, or else the default, which is `default-for-print` where `media` is
not `screen`. A name SHALL mean `NAME-theme.yml` in `pdf-themesdir`, or where
there is none a theme that ships with the system; a name ending in `.yml` SHALL
mean that file. `{docdir}` SHALL be the document's directory.

#### Scenario: A theme by name

- **WHEN** a header sets `pdf-themesdir` to "themes" and `pdf-theme` to "my"
- **THEN** `themes/my-theme.yml` is used

#### Scenario: The document's directory in each place

- **WHEN** a header sets `pdf-theme` to `{docdir}/themes/my-theme.yml`
- **THEN** `themes/my-theme.yml` beside the document is used, whatever
  `pdf-themesdir` says

- **WHEN** a header sets `pdf-fontsdir` to `{docdir}/fonts;{docdir}/more`
- **THEN** fonts are looked for in both directories beside the document

- **WHEN** a header sets `pdf-theme` to `{docdir}/themes/custom`, a name and
  not a file
- **THEN** the name is reported as a theme that cannot be found, and the
  default theme is used, as in Asciidoctor PDF

#### Scenario: The command line wins

- **WHEN** a document whose header sets `pdf-theme` to `themes/my-theme.yml` is
  rendered with `--theme default-sans`
- **THEN** the theme that ships under that name is used

#### Scenario: The command line's name in the themes directory

- **WHEN** a header sets `pdf-themesdir` and the document is rendered with
  `--theme default-sans`
- **THEN** `default-sans-theme.yml` is looked for in that directory, as there,
  and where it is not found the default theme is used and the report says so

#### Scenario: The command line's file in the themes directory

- **WHEN** a header sets `pdf-themesdir` and the document is rendered with
  `--theme look.yml`
- **THEN** `look.yml` in that directory is used, as there; without
  `pdf-themesdir`, `look.yml` where the program runs is used

#### Scenario: A theme that cannot be found

- **WHEN** a document names a theme that does not exist
- **THEN** it is rendered with the default theme
- **AND** the report names the theme and the attribute's location

### Requirement: A theme brings its own fonts

A theme's font catalog SHALL give a family its faces for normal, bold, italic
and bold italic text, from files found in `pdf-fontsdir`, or in the theme's own
directory, or among the fonts that ship with the system. The family SHALL be
known by the name the catalog gives it, whatever the file calls itself. The
fonts of the machine SHALL never be used.

#### Scenario: A font of the author's

- **WHEN** a theme's catalog names `Brand` with four files in `pdf-fontsdir` and
  sets `base: font-family: Brand`
- **THEN** body text is set in those files' faces, which are in the PDF

#### Scenario: A style the family lacks

- **WHEN** a family has only a normal face and the document has bold text
- **THEN** the render fails, naming the family and the style, as there

#### Scenario: A family nobody provides

- **WHEN** a theme sets the family `Nope`, which no catalog names and no PDF has
  built in
- **THEN** the render fails before layout, naming the family and the key

#### Scenario: A file that is not a font

- **WHEN** a catalog names a file that cannot be read as a font
- **THEN** the render fails, naming the file

### Requirement: Helvetica, Times and Courier are always there

A theme SHALL be able to name `Helvetica`, `Times-Roman` and `Courier` in four
styles without a catalog. Each SHALL be set in an embedded face whose characters
are as wide as the named one's, with every character that Asciidoctor PDF can
print in it. A catalog that gives one of these names its own files SHALL win.

#### Scenario: A theme without a catalog

- **WHEN** a theme extends nothing and sets `base: font-family: Helvetica`
- **THEN** the text is set in a sans-serif face that is in the PDF, and nothing
  is reported

#### Scenario: A line breaks at the same width

- **WHEN** a line of Helvetica text is measured in both programs
- **THEN** the widths of its characters are equal

### Requirement: Symbol and ZapfDingbats are reported, not used

Where a theme names `Symbol` or `ZapfDingbats` and no catalog provides it, the
system SHALL report the key with its file and line and SHALL keep the family the
theme would otherwise have. The render SHALL NOT stop for it.

#### Scenario: A theme in Symbol

- **WHEN** a theme extends `default` and sets `base: font-family: Symbol`
- **THEN** the document is rendered in Noto Serif
- **AND** the report names `base_font_family`, the file and the line

#### Scenario: A catalog that provides it

- **WHEN** that theme's catalog gives `Symbol` four files
- **THEN** the text is set in them and nothing is reported

### Requirement: Themes with fallback fonts print more scripts

Where a theme names fallback families, a character its family lacks SHALL be set
in the first of them that has it. The command-line program SHALL carry the
families that Asciidoctor PDF's own themes name. Where a build does not, the
theme SHALL still load, and the report SHALL name what is missing.

#### Scenario: Japanese text

- **WHEN** a document with `日本` is rendered by the program with the theme
  `default-with-font-fallbacks`
- **THEN** both characters are printed

#### Scenario: A build without them

- **WHEN** that is done where those fonts are left out
- **THEN** the render succeeds and the report names the two families

### Requirement: What a theme asks for and does not get is reported

For each key an author's own theme file sets, the system SHALL report a value
that means nothing, a key it knows but does not act on yet, and a key it does
not know and no value uses, each with its file and line. Keys of the themes
that ship with the system SHALL NOT be reported. A report SHALL NOT stop the
render.

#### Scenario: A misspelled key

- **WHEN** a theme sets `base: font-colr`
- **THEN** the report names `base_font_colr`, the file and the line

#### Scenario: A key for a construct that is not rendered yet

- **WHEN** a theme sets `table: border-color`
- **THEN** the report says the key has no effect yet

#### Scenario: The default theme's own keys

- **WHEN** a theme extends `default` and sets nothing else
- **THEN** nothing is reported

### Requirement: The keys are published

The system SHALL publish every key of Asciidoctor PDF's theming guide and say of
each whether it is honoured, waits for a construct, or cannot be honoured and
why. The list SHALL NOT claim a key is honoured where setting it changes
nothing.

#### Scenario: A claim is checked

- **WHEN** the list says a key is honoured
- **THEN** a document rendered with that key changed differs from one without

### Requirement: A theme can give the date and the time

The document's theme SHALL be able to set date, time, zone and formats with the
keys `date`, `time`, `timezone`, `date-format` and `time-format` under `render`,
written as for the options of those names and with or without quotes. They SHALL
stand below the command line and the document, and above `SOURCE_DATE_EPOCH` and
the clock. A section's theme SHALL NOT set any.

#### Scenario: A theme with both

- **WHEN** the document's theme gives `2026-08-16` and `14:30:00+02:00`
- **THEN** `{localdatetime}` is `2026-08-16 14:30:00 +0200`
- **AND** two renders at different times give the same bytes

#### Scenario: The command line gives the date

- **WHEN** that document is rendered with `--date 2026-01-02`
- **THEN** `{localdatetime}` is `2026-01-02 14:30:00 +0200`

#### Scenario: The document sets an attribute

- **WHEN** that document sets `:localtime: 08:00`
- **THEN** `{localtime}` is `08:00`

#### Scenario: A zone and a format

- **WHEN** the theme also sets `timezone: UTC` and `date-format: '%-d %B %Y'`
- **THEN** `{localdatetime}` is `16 August 2026 12:30:00 UTC`
- **AND** the PDF's creation date is the same moment

#### Scenario: The document sets the zone

- **WHEN** the header of that document sets `:render-timezone: +01:00`
- **THEN** `{localtime}` is `13:30:00 +0100`

#### Scenario: A zone that does not exist

- **WHEN** a theme sets `timezone: Nope/Nope`
- **THEN** the report names the key, with its file and line
- **AND** the zone is the one that would hold without that line

#### Scenario: A value that is no date

- **WHEN** a theme gives `render: date: soon`
- **THEN** the report names the key, with its file and line
- **AND** the date is the one that would hold without that line

### Requirement: A hostile theme file cannot harm a render

A theme file SHALL be data only. Its text SHALL reach the page as text and its
values only as checked values. Files, their number, their nesting, their aliases
and their arithmetic SHALL each be limited, and a file over a limit SHALL be
refused with an error that names it.

#### Scenario: Text that looks like an instruction

- **WHEN** a theme's bullet or delimiter holds the layout engine's own syntax
- **THEN** it prints as literal text

#### Scenario: Aliases that multiply

- **WHEN** a small theme file expands through aliases to millions of values
- **THEN** it is refused quickly, naming the file

#### Scenario: A font name that is not a name

- **WHEN** a theme's family name holds a quote and a bracket
- **THEN** it is refused as a name, and reaches no instruction
