# Spec Delta

## MODIFIED Requirements

### Requirement: Mutations append version records
The server SHALL append a version record whenever a command changes the content of a memory file (`create`, `str_replace`, `insert`), capturing the path, the resulting full content, the causing command, the description in effect, and the time of the change. Each record SHALL be immutable after it is written.

#### Scenario: Edit history accumulates
- **WHEN** a file is created, then modified twice by `str_replace` and `insert`
- **THEN** the file has three version records: one per change, each with its own cause, timestamp, and description

#### Scenario: Records survive later changes
- **WHEN** any later mutation or restore follows an earlier record
- **THEN** the earlier record's content, cause, description, and timestamp are unchanged

### Requirement: History shows a per-file version timeline
The server SHALL return, for `history` on an existing memory file, that file's version records as a timeline ordered from oldest to newest, each entry showing its version number, timestamp, cause, the description in effect, and a compact change summary against the previous version.

#### Scenario: Timeline for an edited file
- **WHEN** `history` targets a file with three version records
- **THEN** the result lists all three in chronological order with version number, timestamp, cause, description, and change summary

#### Scenario: Timeline includes descriptions
- **WHEN** `history` targets a file whose description changed across its versions
- **THEN** each entry shows the description in effect for that version, so the description changes are visible in the timeline

#### Scenario: History on a path without records
- **WHEN** `history` targets a path that does not exist or has never been recorded
- **THEN** the result is an error result naming the path

#### Scenario: History is per path
- **WHEN** a file is moved to a new path with `rename`
- **THEN** the new path has no version records; history does not follow the file across paths

#### Scenario: Descriptions do not follow a rename
- **WHEN** a described file is moved to a new path with `rename`
- **THEN** the new path has no version records and therefore no description; the old path's records remain

### Requirement: Restore creates a new version from a past one
The server SHALL, for `restore` on an existing memory file with a `version` referencing one of that file's records, set the file's content and description to that record's values by appending a new version record whose cause is `restore`; existing records SHALL not be changed, removed, or reordered.

#### Scenario: Restoring to an earlier version
- **WHEN** `restore` targets a file's version 2 out of four records
- **THEN** the file's content equals version 2's content and `history` shows a fifth entry with cause `restore`

#### Scenario: Restore reverts the description
- **WHEN** `restore` targets a file's version whose description differs from the current one
- **THEN** the file's content and description equal that version's, and `history` shows a new entry with cause `restore` carrying that description

#### Scenario: Restore is itself undoable
- **WHEN** a restore to an earlier version is followed by a restore to the latest prior version
- **THEN** the file's content equals that version's content and both restores appear in the timeline

#### Scenario: Restore with an unknown version
- **WHEN** `restore` targets a version number the file has no record for
- **THEN** the file is unchanged and the result is an error result naming the file's available version range

### Requirement: Version causes distinguish change origins
The server SHALL record as the cause of a version the command that produced it (`create`, `str_replace`, `insert`), `describe` for versions created by `describe`, or `restore` for versions created by restore, so history entries state what kind of change each version represents.

#### Scenario: Causes match their commands
- **WHEN** a file is created, edited with `str_replace`, described, and restored to its first version
- **THEN** the four timeline entries show causes `create`, `str_replace`, `describe`, and `restore` respectively

## ADDED Requirements

### Requirement: Version records carry a description
Each version record SHALL carry an optional `description` — the file's description as of that version — which a mutation sets from its argument or inherits from the previous version, and which `describe` sets directly. A record written before descriptions existed SHALL read as having no description.

#### Scenario: Description travels with versions
- **WHEN** a described file is edited without a new description
- **THEN** the new record carries the same description as the previous record

#### Scenario: A description-only version
- **WHEN** `describe` changes a file's description
- **THEN** a new record is appended whose content equals the previous record's content, whose cause is `describe`, and whose description is the new value

#### Scenario: Records without descriptions stay readable
- **WHEN** a version record written before descriptions existed is read
- **THEN** it reports no description and its content, cause, and timestamp are unchanged
