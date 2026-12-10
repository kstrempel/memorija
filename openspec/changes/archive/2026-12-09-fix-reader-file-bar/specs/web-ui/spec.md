# Spec Delta

## ADDED Requirements

### Requirement: A long version history stays reachable

The Reader's version navigation SHALL keep a file's first recorded versions, its
latest versions, and the version on screen visible, and SHALL offer every
recorded version — including those it does not show as a chip — through a control
in the bar. Reaching a version SHALL NOT require horizontal scrolling.

#### Scenario: The ends and the shown version stay visible

- **WHEN** a file has more recorded versions than the bar can show
- **THEN** its first versions, its latest versions, and the version on screen are
  shown as chips

#### Scenario: The collapsed versions are reachable

- **WHEN** the user opens the version control
- **THEN** every recorded version is offered, and choosing one shows it in the
  Reader

#### Scenario: A shown version in the collapsed range is pulled out

- **WHEN** the Reader shows a recorded version that the elision would hide
- **THEN** that version is shown as a chip and marked as the version on screen

#### Scenario: A short history is shown whole

- **WHEN** every recorded version fits in the bar
- **THEN** they are all shown as chips and no collapse control is offered

#### Scenario: No sideways scrolling

- **WHEN** a file has a long recorded history
- **THEN** the visible chips and the collapse control fit the bar's width without
  horizontal scrolling

## MODIFIED Requirements

### Requirement: Reader shows the file's description

The Reader SHALL show the shown file's description under its path, in full, when
the file has one.

#### Scenario: Reader header carries the description

- **WHEN** the Reader opens a file whose latest version carries a description
- **THEN** the description is shown under the path in the Reader's header

#### Scenario: A long description is readable in full

- **WHEN** the file's description is longer than the bar is wide
- **THEN** the whole description is readable under the path, wrapping rather than
  ending in an ellipsis
