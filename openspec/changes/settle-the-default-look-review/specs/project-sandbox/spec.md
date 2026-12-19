## ADDED Requirements

### Requirement: Only regular files are read

The system SHALL refuse to read a document, a theme file or a font file that
resolves to something that is neither a regular file nor a directory, such as
a FIFO, a socket or a device, before opening it, with an error saying it is
not a regular file.

#### Scenario: A FIFO named as the document

- **WHEN** the document named is a FIFO inside the project root
- **THEN** the render fails at once, saying the document is not a regular file

#### Scenario: A FIFO named as a theme

- **WHEN** a document names a theme file that is a FIFO
- **THEN** the theme is reported as unusable for that reason, the default
  theme is used, and the render ends

#### Scenario: A regular file

- **WHEN** the document is a regular file, or a link to one
- **THEN** it is read as before

### Requirement: Only a regular file or a new file is written

The system SHALL refuse to write an output path that resolves to something
that exists and is neither a regular file nor a directory, before opening it,
with an error saying it is not a regular file.

#### Scenario: A FIFO named as the output

- **WHEN** the output named is a FIFO inside the project root
- **THEN** the render fails at once, saying the output is not a regular file

#### Scenario: A font that is a FIFO

- **WHEN** a theme's font catalog names a font file that is a FIFO
- **THEN** the render fails at once, naming the theme, the font file and that
  it is not a regular file, without calling it the input
