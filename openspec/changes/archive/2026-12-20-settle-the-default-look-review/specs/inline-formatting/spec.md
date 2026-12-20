## ADDED Requirements

### Requirement: Copied text of a highlight is the text

The system SHALL keep what holds a highlighted word to its neighbours out of
the text a reader copies, and keep the lines where they break.

#### Scenario: A highlighted word before a full stop

- **WHEN** a paragraph has `#word#.`
- **THEN** the copied text reads `word.`, with no U+2060

#### Scenario: Still held together

- **WHEN** a highlighted word is followed by a full stop at the end of a line
- **THEN** the full stop stays on the line of the word
