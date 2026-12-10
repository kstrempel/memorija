# Spec Delta

## MODIFIED Requirements

### Requirement: Reader browses a file's versions

The Reader SHALL render a file at its latest version by default and SHALL offer the file's recorded versions for selection. A selected past version SHALL be visibly marked as historical and SHALL offer a return to the latest version.

#### Scenario: Version strip from recorded history

- **WHEN** the Reader opens a file with recorded versions
- **THEN** its recorded versions are offered for selection, with the latest one selected

#### Scenario: A version control names its change

- **WHEN** a version offered for selection carries a message
- **THEN** that version's control names the message when the user inspects it, and a version without a message shows its cause and change size instead

#### Scenario: Past version is rendered

- **WHEN** the user selects a past version
- **THEN** the file's content as of that version is rendered, and the screen marks it as a past version with a way back to the latest

#### Scenario: Returning to the latest version

- **WHEN** the user follows the return-to-latest action from a past version
- **THEN** the file's current content is rendered and no past-version marking remains

#### Scenario: Change row opens that version

- **WHEN** the user selects a change in the Changes screen
- **THEN** the Reader opens that file at the version the change recorded

#### Scenario: File without recorded history

- **WHEN** the Reader opens a file with no recorded versions
- **THEN** its current content is rendered and no version strip is offered

### Requirement: A file's disclosure unfolds its version timeline

On the Changes and Files screens, a file's disclosure control SHALL unfold that file's recorded changes as a timeline, newest first: version, time, cause, change size, message, and the description when that version changed it, the latest version marked current. The control SHALL be keyboard-operable, and Space SHALL toggle the selected row's timeline. The control SHALL NOT prevent the path from opening the Reader, and a file with no recorded version SHALL show a static marker instead.

#### Scenario: Unfolding a file's timeline

- **WHEN** the user activates the disclosure control on a file with three versions
- **THEN** the panel lists those versions newest first, each with version, time, cause, change size, and message, the latest marked current

#### Scenario: The message appears in the timeline

- **WHEN** a version in the timeline carries a message
- **THEN** that row shows the message, and a version without one shows no message

#### Scenario: A single-version file still unfolds

- **WHEN** the user activates the disclosure control on a file with one version
- **THEN** the panel shows that version with its time, cause, change size, and message

#### Scenario: The description appears in the timeline

- **WHEN** a version in the timeline changed the file's description
- **THEN** that row shows the description, and versions that left it unchanged show none

#### Scenario: The path still opens the Reader

- **WHEN** the user activates the file's path rather than the disclosure control
- **THEN** the Reader opens at the file's latest version, as before

#### Scenario: Keyboard operation

- **WHEN** the disclosure control has focus and the user presses Enter or Space
- **THEN** the timeline toggles open or closed

#### Scenario: Space toggles the selected row

- **WHEN** a row is selected in the Changes or Files list and the user presses Space
- **THEN** that file's timeline toggles open or closed

#### Scenario: No timeline to unfold

- **WHEN** a file has no recorded version
- **THEN** its marker is not an active disclosure control
