## ADDED Requirements

### Requirement: An admonition is labelled with its caption

The system SHALL label an admonition with its caption: the block's `caption`
attribute, else the document's `note-caption`, `tip-caption`,
`important-caption`, `caution-caption` or `warning-caption` where the block
stands, else `Note`, `Tip`, `Important`, `Caution` or `Warning`. The theme's
`admonition_label_text_transform` SHALL set its case. The caption SHALL be
printed as written.

#### Scenario: A theme that changes no case

- **WHEN** a theme that extends nothing labels a note
- **THEN** the label is `Note`

#### Scenario: The default theme

- **WHEN** the default theme labels a note
- **THEN** the label is `NOTE`

#### Scenario: A caption of the document's

- **WHEN** the document sets `:tip-caption: Hinweis` before a tip, under a
  theme that changes no case
- **THEN** the tip is labelled `Hinweis`

#### Scenario: A caption of the block's

- **WHEN** a note has `[NOTE,caption=Eigen]`
- **THEN** it is labelled `Eigen`

#### Scenario: A caption with markup characters

- **WHEN** a caption is `*Bold* & <x>`
- **THEN** the label is those characters, with nothing bold

#### Scenario: A caption capitalised

- **WHEN** a theme capitalises labels and a caption is `ǆungla`
- **THEN** the label is `ǅungla`, the title case of its first letter

#### Scenario: A Georgian capital capitalised

- **WHEN** a theme capitalises labels and a caption is `ᲐA`
- **THEN** the label is `აa`, as the reference prints it
