## ADDED Requirements

### Requirement: Theme and font files are confined to the project root

A theme file, a theme it extends, and a font file SHALL be read only from inside
the project root, judged by where the path resolves. This SHALL hold for paths
from the command line, a document's attributes and a theme file alike. What
ships with the system is not a file and SHALL need no path. An escaping path
SHALL stop the render, naming the root and the key or attribute that asked.

#### Scenario: A theme beside the document

- **WHEN** `pdf-theme` names a file inside the root
- **THEN** it is read

#### Scenario: A theme that extends out of the root

- **WHEN** a theme file has `extends: ../../secret.yml` and that resolves
  outside the root
- **THEN** the render fails before any read of it
- **AND** the error does not say whether the file exists

#### Scenario: A font through a symbolic link

- **WHEN** a catalog names a file in the root that is a link to one outside it
- **THEN** the render fails, and the target is not read

#### Scenario: A remote font

- **WHEN** a catalog names a URL
- **THEN** no request is made, and the render fails naming it
