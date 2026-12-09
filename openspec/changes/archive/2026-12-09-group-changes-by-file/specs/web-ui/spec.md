# Spec Delta

## MODIFIED Requirements

### Requirement: Main page shows the changes feed newest first

The Changes screen SHALL show one row per memory file that has a recorded change in the selected timespan, ordered by most recent change, newest first, instead of one row per change. Each row SHALL show the file's path, its current description when it has one, its latest version, and its last-change time, and SHALL offer a disclosure that unfolds the file's changes. A memory file the store has no record of SHALL appear as a `new` entry with a static marker. The feed SHALL NOT be grouped by day.

#### Scenario: Feed reflects recorded changes

- **WHEN** the version store contains several recorded changes for a file and one for another
- **THEN** the Changes screen shows one row per file, newest change first, and no day headings

#### Scenario: A file's several edits are one row

- **WHEN** a file has three recorded changes
- **THEN** the feed shows one row for it, not three rows

#### Scenario: Unrecorded file appears as a new entry

- **WHEN** the memory root contains a file that has no version record and the Changes screen is shown
- **THEN** the feed lists it as a `new` entry with its path, its filesystem date, and its size, ordered among the files by that date

#### Scenario: A new entry opens the file's current content

- **WHEN** the user selects a `new` entry
- **THEN** the Reader opens that file at its current content and offers no version strip

#### Scenario: A row opens the latest version

- **WHEN** the user selects a file's row rather than its disclosure
- **THEN** the Reader opens that file at its latest version

#### Scenario: A described file shows its description in the feed

- **WHEN** the Changes screen lists a file that has a description
- **THEN** the file's current description is shown under its path, muted, without crowding the version and time

#### Scenario: An undescribed file shows no description line

- **WHEN** the Changes screen lists a file that has no description
- **THEN** its row shows its path, version, and time only, with no empty description line

#### Scenario: Fresh machine shows an empty state

- **WHEN** the version store contains no records and the memory root contains no files
- **THEN** the Changes screen shows an empty-state message instead of a feed and no error

## ADDED Requirements

### Requirement: A file's disclosure unfolds its version timeline

On the Changes and Files screens, a file's disclosure control SHALL unfold that file's recorded changes as a timeline, newest first: version, time, cause, change size, and the description when that version changed it, the latest version marked current. The control SHALL be keyboard-operable, and Space SHALL toggle the selected row's timeline. The control SHALL NOT prevent the path from opening the Reader, and a file with no recorded version SHALL show a static marker instead.

#### Scenario: Unfolding a file's timeline

- **WHEN** the user activates the disclosure control on a file with three versions
- **THEN** the panel lists those versions newest first, each with version, time, cause, and change size, the latest marked current

#### Scenario: A single-version file still unfolds

- **WHEN** the user activates the disclosure control on a file with one version
- **THEN** the panel shows that version with its time, cause, and change size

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

### Requirement: The timeline needs no per-file fetch and stays current

The viewer SHALL derive a file's timeline from the changes feed it already holds for every screen, so the all-files index SHALL carry no per-file change history and the viewer SHALL make no per-file history request. While a timeline is unfolded, the viewer SHALL update it when that file changes, without the user reloading the page.

#### Scenario: The index stays free of per-file history

- **WHEN** the Files screen is loaded
- **THEN** the index payload carries each file's latest description only, not its version history

#### Scenario: An unfolded timeline stays current

- **WHEN** a file gains a version while its timeline is unfolded
- **THEN** the panel gains the new entry within a few seconds without user action

## REMOVED Requirements

### Requirement: Files screen unfolds a file's description history

**Reason**: Replaced by the file's version timeline, which the disclosure now unfolds on both the Changes and Files screens.

**Migration**: Unfold a file's timeline from its disclosure on either screen; description changes appear as timeline rows.

### Requirement: Description history loads only when unfolded

**Reason**: The timeline is derived from the changes feed already pushed to every screen, so no per-file history request exists.

**Migration**: None; the all-files index still carries no per-file history.

### Requirement: An open description history stays current

**Reason**: Superseded by the same currency guarantee for the unfolded version timeline.

**Migration**: None; an unfolded timeline still updates live.
