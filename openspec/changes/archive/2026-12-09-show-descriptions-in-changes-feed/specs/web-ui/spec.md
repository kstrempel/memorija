# Spec Delta

## MODIFIED Requirements

### Requirement: Main page shows the changes feed newest first

The Changes screen SHALL show a feed of changes, ordered newest first and grouped by day: every recorded change (time, file path, cause, change size) from the version store, and every memory file that has no version record as a `new` entry (time, file path, size) drawn from the memory root. Each row SHALL also show the file's current description, muted, under its path, when the file has one. A `new` entry shows no version and opens the file's current content.

#### Scenario: Feed reflects recorded changes

- **WHEN** the version store contains records for several files across several days
- **THEN** the Changes screen lists those changes newest first with time, path, cause, and change size, under day headings

#### Scenario: Unrecorded file appears as a new entry

- **WHEN** the memory root contains a file that has no version record and the Changes screen is shown
- **THEN** the feed lists it as a `new` entry with its path, its filesystem date, and its size, ordered among the recorded changes by that date

#### Scenario: A new entry opens the file's current content

- **WHEN** the user selects a `new` entry
- **THEN** the Reader opens that file at its current content and offers no version strip

#### Scenario: A described file shows its description in the feed

- **WHEN** the Changes screen lists a change for a file that has a description
- **THEN** the file's description is shown under its path, muted, without crowding the time, cause, change size, and version

#### Scenario: An undescribed file shows no description line

- **WHEN** the Changes screen lists a change for a file that has no description
- **THEN** its row shows its time, path, cause, change size, and version only, with no empty description line

#### Scenario: Fresh machine shows an empty state

- **WHEN** the version store contains no records and the memory root contains no files
- **THEN** the Changes screen shows an empty-state message instead of a feed and no error
