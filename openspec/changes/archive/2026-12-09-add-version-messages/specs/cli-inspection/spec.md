# Spec Delta

## MODIFIED Requirements

### Requirement: Versions subcommand shows a file's version timeline
The binary SHALL accept a `versions <file>` subcommand that prints the file's version records as a table of version number, UTC timestamp, cause, and message, ordered oldest first.

#### Scenario: Version table for an edited file
- **WHEN** `memorija versions notes.md` targets a file with three version records
- **THEN** the output lists all three with their version numbers, timestamps, causes, and messages, oldest first, and exits with code zero

#### Scenario: The table shows each change's message
- **WHEN** `memorija versions` targets a file whose records carry messages
- **THEN** each row shows that version's own message, and a record without one shows no message

#### Scenario: Versions of a file without records
- **WHEN** `memorija versions` targets a path that exists but was never changed through the tool
- **THEN** the process exits non-zero with an error naming the path

### Requirement: Changes subcommand shows a global change log
The binary SHALL accept a `changes [timespan]` subcommand that prints one line per version record across all files in the version store, newest first, each line showing the date, time, file path, cause, an added/removed line-count summary against the previous version, and the change's message.

#### Scenario: Recent changes across files
- **WHEN** the binary is invoked as `memorija changes 7d` and two different files were changed within the last seven days
- **THEN** the output shows both changes, newest first, each with date, time, path, cause, change summary, and message

#### Scenario: Timespan filters old records
- **WHEN** `memorija changes 24h` is invoked and the only recorded changes are older than 24 hours
- **THEN** no change lines are printed and the process exits with code zero
