## MODIFIED Requirements

### Requirement: What a document stands for is bounded

The system SHALL refuse a document whose text, once its attribute references
are replaced, is longer than its source by more than the render's
`reference-growth` limit; a document whose references could stand for more
than its `reference-estimate` limit. By default these limits are 1 MiB and
16 MiB. It SHALL refuse a document with more than 2,000 attribute entries,
a limit that is fixed and cannot be set. Each refusal SHALL name the limit
passed and its value; a limit that can be set SHALL also be named with how
to raise it.

#### Scenario: A long attribute referred to many times

- **WHEN** a 66 KB document refers 20,000 times to a 4 KB attribute, with no
  limit given
- **THEN** it is refused in under 2 seconds, before it is parsed, naming
  the limit of 16 MiB

#### Scenario: Fewer references to a long attribute

- **WHEN** a document refers 300 times to a 4 KB attribute, with no limit
  given
- **THEN** it is refused, naming the limit of 1 MiB

#### Scenario: A few references

- **WHEN** a document refers ten times to a 4 KB attribute
- **THEN** it renders

#### Scenario: Many attribute entries

- **WHEN** a document has 2,001 attribute entries, with no limit given
- **THEN** it is refused before it is parsed, naming the limit of 2,000

#### Scenario: A limit raised from the command line

- **WHEN** a document whose references could stand for 20 MiB is rendered
  with `--limit reference-estimate=32MiB --limit reference-growth=32MiB`
- **THEN** it is not refused for either limit

#### Scenario: The entry limit cannot be set

- **WHEN** the command line has `--limit attribute-entries=3000`
- **THEN** the program exits with the usage code, naming the unknown limit

#### Scenario: A limit lowered from the command line

- **WHEN** a document of ten references to a 4 KB attribute is rendered with
  `--limit reference-growth=1024`
- **THEN** it is refused, naming the limit of 1024 bytes

## ADDED Requirements

### Requirement: Settling conditionals is bounded by a limit that can be set

The system SHALL settle a document's conditionals at most as many times as
the render's `conditional-rounds` limit, 16 by default, as it does today
with a fixed 16. The limit SHALL be set as any other.

#### Scenario: More rounds allowed

- **WHEN** a document is rendered with `--limit conditional-rounds=32`
- **THEN** its conditionals are settled up to 32 times

#### Scenario: No rounds given

- **WHEN** a document is rendered without that limit
- **THEN** its PDF is byte-identical to the one rendered before this change

### Requirement: A render's limits are set from outside it

The system SHALL take each configurable limit of a render from the request,
with today's value as its default. It SHALL NOT let a document or a theme
change one. It SHALL refuse a request that names an unknown limit, gives a
value that is not a whole number of the limit's unit, or names a limit twice,
before reading any file. Identical inputs with identical limits SHALL produce
identical output.

#### Scenario: No limit given

- **WHEN** a document is rendered without any `--limit`
- **THEN** every limit has the value it had before this change, and the PDF is
  byte-identical to the one rendered before this change

#### Scenario: An unknown limit

- **WHEN** the command line has `--limit reference-grwoth=10`
- **THEN** the program exits with the usage code, naming the unknown limit and
  listing the known ones, and reads no file

#### Scenario: A value that is not a number

- **WHEN** the command line has `--limit font-files=many` or
  `--limit font-files=-1`
- **THEN** the program exits with the usage code, naming the limit and the
  value

#### Scenario: A limit given twice

- **WHEN** the command line has `--limit font-files=10 --limit font-files=20`
- **THEN** the program exits with the usage code, naming the limit

#### Scenario: A document cannot raise a limit

- **WHEN** a document whose text outgrows its source by 2 MiB also sets
  `:reference-growth: 4MiB`, `:limit-reference-growth: 4MiB` and
  `:adocpdf-limits: reference-growth=4MiB`
- **THEN** it is refused, naming the limit of 1 MiB

#### Scenario: Sizes with a unit

- **WHEN** the command line has `--limit reference-growth=2MiB`
- **THEN** the limit is 2,097,152 bytes, and `2KiB` and a bare `2048` are read
  as 2,048 bytes
