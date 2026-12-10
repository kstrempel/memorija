# Spec Delta

## MODIFIED Requirements

### Requirement: Mutations append version records
The server SHALL append a version record whenever a command changes the content of a memory file (`create`, `str_replace`, `insert`), capturing the path, the resulting full content, the causing command, the message, the description in effect, and the time of the change. Each record SHALL be immutable after it is written.

#### Scenario: Edit history accumulates
- **WHEN** a file is created, then modified twice by `str_replace` and `insert`
- **THEN** the file has three version records: one per change, each with its own cause, message, timestamp, and description

#### Scenario: The message travels with the record
- **WHEN** a mutation records a version with a message
- **THEN** that version's message is stored with it and is returned by `history` and by the change log

#### Scenario: Records survive later changes
- **WHEN** any later mutation or restore follows an earlier record
- **THEN** the earlier record's content, cause, message, description, and timestamp are unchanged

### Requirement: History shows a per-file version timeline
The server SHALL return, for `history` on an existing memory file, that file's version records as a timeline ordered from oldest to newest, each entry showing its version number, timestamp, cause, its message, the description in effect, and a compact change summary against the previous version.

#### Scenario: Timeline for an edited file
- **WHEN** `history` targets a file with three version records
- **THEN** the result lists all three in chronological order with version number, timestamp, cause, message, description, and change summary

#### Scenario: Timeline includes messages
- **WHEN** `history` targets a file whose versions carry messages
- **THEN** each entry shows that version's own message, so what each change did is visible in the timeline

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
The server SHALL, for `restore` on an existing memory file with a `version` referencing one of that file's records, set the file's content and description to that record's values by appending a new version record whose cause is `restore` and whose message is the message the command supplied; existing records SHALL not be changed, removed, or reordered.

#### Scenario: Restoring to an earlier version
- **WHEN** `restore` targets a file's version 2 out of four records
- **THEN** the file's content equals version 2's content and `history` shows a fifth entry with cause `restore`

#### Scenario: A restore records its message
- **WHEN** `restore` targets a version with a message
- **THEN** the appended record carries that message alongside its `restore` cause

#### Scenario: Restore reverts the description
- **WHEN** `restore` targets a file's version whose description differs from the current one
- **THEN** the file's content and description equal that version's, and `history` shows a new entry with cause `restore` carrying that description

#### Scenario: Restore is itself undoable
- **WHEN** a restore to an earlier version is followed by a restore to the latest prior version
- **THEN** the file's content equals that version's content and both restores appear in the timeline

#### Scenario: Restore with an unknown version
- **WHEN** `restore` targets a version number the file has no record for
- **THEN** the file is unchanged and the result is an error result naming the file's available version range

## ADDED Requirements

### Requirement: Version records carry a message
Each version record SHALL carry an optional `message` set by the command that wrote it, describing what that change did. A message SHALL NOT be inherited from the file's previous version, and a record written before messages existed SHALL read as having no message.

#### Scenario: A message is per change
- **WHEN** a file is edited twice with different messages
- **THEN** each record carries its own message and neither inherits the other's

#### Scenario: A record without a message reads as none
- **WHEN** a version record written before messages existed is read
- **THEN** it reports no message and its content, cause, and timestamp are unchanged
