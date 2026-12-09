# Spec Delta

## MODIFIED Requirements

### Requirement: Files screen shows per-file metadata

The Files screen SHALL show, for each file, its description when it has one, its line count, its latest recorded version, and one timestamp. A file with recorded history SHALL show the time of its last recorded change; a file with no record SHALL show the time it was created, taken from the filesystem's creation time, falling back to its last-modified time when no creation time is available.

#### Scenario: Metadata for a recorded file

- **WHEN** the Files screen lists a file with recorded versions
- **THEN** its line count, latest version, and last change time are shown alongside its path, and no separate created time

#### Scenario: Metadata for a file without history

- **WHEN** the Files screen lists a file with no recorded versions
- **THEN** it is listed with its line count and its created time taken from the filesystem, and no version or last change time

#### Scenario: A file without a filesystem creation time still shows a time

- **WHEN** the platform or filesystem provides no creation time for a file
- **THEN** the file's last-modified time is shown as its created time rather than no time

#### Scenario: A described file shows its description

- **WHEN** the Files screen lists a file whose latest version carries a description
- **THEN** the description is shown alongside the path, muted, without crowding the line count, version, and timestamp

#### Scenario: An undescribed file shows no description

- **WHEN** the Files screen lists a file with no description
- **THEN** it is listed with its path, line count, version, and timestamp only, with no empty description line

## ADDED Requirements

### Requirement: Files screen unfolds a file's description history

The Files screen SHALL offer a keyboard-operable disclosure control that unfolds a file's description history when its description changed across versions, listing those versions newest first with version, timestamp, cause, and description, the current one marked. The control SHALL NOT prevent the path from opening the Reader; a file whose description never changed SHALL show a static marker.

#### Scenario: Unfolding the history

- **WHEN** the user activates the disclosure control on a file whose description changed three times
- **THEN** the panel lists those three versions newest first, each with version, time, cause, and description, the current one marked

#### Scenario: The path still opens the Reader

- **WHEN** the user activates the file's path rather than the disclosure control
- **THEN** the Reader opens at the file's latest version, as before

#### Scenario: Keyboard operation

- **WHEN** the disclosure control has focus and the user presses Enter or Space
- **THEN** the description history toggles open or closed

#### Scenario: No history to unfold

- **WHEN** a file has no description, or its description never changed
- **THEN** its marker is not an active disclosure control

### Requirement: Description history loads only when unfolded

The viewer SHALL fetch a file's description history only when its disclosure is first opened, SHALL resolve the request through the same memory-root sandbox as the rendered content, and SHALL keep the all-files index free of per-file description history.

#### Scenario: The index stays small

- **WHEN** the Files screen is loaded
- **THEN** the index payload carries each file's latest description only, not its description history

#### Scenario: The sandbox still applies

- **WHEN** a description history is requested for a path that escapes the memory root by traversal or a symlink
- **THEN** the request is refused as it is for the rendered content

### Requirement: An open description history stays current

While a description history is unfolded, the viewer SHALL update it when that file's description changes, without the user reloading the page.

#### Scenario: A description change while unfolded

- **WHEN** a file's description changes while its history is unfolded
- **THEN** the panel gains the new entry within a few seconds without user action

### Requirement: Reader shows the file's description

The Reader SHALL show the shown file's description under its path, when the file has one.

#### Scenario: Reader header carries the description

- **WHEN** the Reader opens a file whose latest version carries a description
- **THEN** the description is shown under the path in the Reader's header

### Requirement: Descriptions keep the viewer read-only

Showing a description and unfolding its history SHALL NOT create, change, or delete any memory file or version record, and SHALL NOT widen the viewer's Content-Security-Policy.

#### Scenario: No memory is changed

- **WHEN** the user views a description or unfolds its history
- **THEN** no memory file or version record is created, changed, or deleted

#### Scenario: The policy stays as it was

- **WHEN** the page that offers the description controls is requested
- **THEN** its Content-Security-Policy is unchanged from the rest of the viewer
