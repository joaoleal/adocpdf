## ADDED Requirements

### Requirement: Media is reported only for what is not done

The system SHALL NOT report `:media: print` or `:media: screen`. It SHALL
report `:media: prepress`, saying that the blank pages that start a chapter
on a right-hand page and the alternating inner and outer margins are not
done.

#### Scenario: Print

- **WHEN** a document sets `:media: print` and names no theme
- **THEN** it is set in `default-for-print`, and `media` is not reported

#### Scenario: Prepress

- **WHEN** a document sets `:media: prepress`
- **THEN** `media` is reported, with what of prepress is not done

### Requirement: A box divided by a page is marked without slowing layout

The system SHALL mark the edges where a page divides a box as before, and the
cost of laying out a box SHALL NOT grow with the number of boxes in the
document.

#### Scenario: A box over two pages

- **WHEN** an example block runs from one page onto the next
- **THEN** dashes are drawn along its edges at the foot of the first page and
  the head of the second, as before

#### Scenario: Many boxes

- **WHEN** a document has 3,000 example blocks
- **THEN** it renders in about half the time it took with a script in every
  box, or less
