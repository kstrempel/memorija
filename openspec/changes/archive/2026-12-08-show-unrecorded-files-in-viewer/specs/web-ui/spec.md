# Spec Delta

## MODIFIED Requirements

### Requirement: Main page shows the changes feed newest first

The Changes screen SHALL show a feed of changes, ordered newest first and grouped by day: every recorded change (time, file path, cause, change size) from the version store, and every memory file that has no version record as a `new` entry (time, file path, size) drawn from the memory root. A `new` entry shows no version and opens the file's current content.

#### Scenario: Feed reflects recorded changes

- **WHEN** the version store contains records for several files across several days
- **THEN** the Changes screen lists those changes newest first with time, path, cause, and change size, under day headings

#### Scenario: Unrecorded file appears as a new entry

- **WHEN** the memory root contains a file that has no version record and the Changes screen is shown
- **THEN** the feed lists it as a `new` entry with its path, its filesystem date, and its size, ordered among the recorded changes by that date

#### Scenario: A new entry opens the file's current content

- **WHEN** the user selects a `new` entry
- **THEN** the Reader opens that file at its current content and offers no version strip

#### Scenario: Fresh machine shows an empty state

- **WHEN** the version store contains no records and the memory root contains no files
- **THEN** the Changes screen shows an empty-state message instead of a feed and no error

### Requirement: Files screen shows per-file metadata

The Files screen SHALL show, for each file, its line count, its latest recorded version, and one timestamp. A file with recorded history SHALL show the time of its last recorded change; a file with no record SHALL show the time it was created, taken from the filesystem's creation time, falling back to its last-modified time when no creation time is available.

#### Scenario: Metadata for a recorded file

- **WHEN** the Files screen lists a file with recorded versions
- **THEN** its line count, latest version, and last change time are shown alongside its path, and no separate created time

#### Scenario: Metadata for a file without history

- **WHEN** the Files screen lists a file with no recorded versions
- **THEN** it is listed with its line count and its created time taken from the filesystem, and no version or last change time

#### Scenario: A file without a filesystem creation time still shows a time

- **WHEN** the platform or filesystem provides no creation time for a file
- **THEN** the file's last-modified time is shown as its created time rather than no time
