# Spec Delta

## MODIFIED Requirements

### Requirement: Restore creates a new version from a past one

The server SHALL, for `restore` on a memory file with a `version` referencing one of that file's records (whether the file currently exists or was previously deleted), set the file's content and description to that record's values by writing the file (creating missing parent directories) and appending a new version record whose cause is `restore` and whose message is the message the command supplied; existing records SHALL not be changed, removed, or reordered.

#### Scenario: Restoring to an earlier version

- **WHEN** `restore` targets a file's version 2 out of four records
- **THEN** the file's content equals version 2's content and `history` shows a fifth entry with cause `restore`

#### Scenario: Restoring a deleted file

- **WHEN** a file with recorded versions was deleted and `restore` targets one of its recorded versions
- **THEN** the file is recreated at its path with that version's content and description, and a new `restore` version record is appended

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

### Requirement: Latest-record lookups avoid full-history parsing

The store SHALL determine a path's latest sequence number and latest description by reading only the final record rather than parsing every historical record.

#### Scenario: File with many versions

- **WHEN** `list`, `search`, or a mutation queries only the latest sequence or description of a file with many recorded versions
- **THEN** only the final record is parsed

### Requirement: Store scans deduplicate legacy and canonical keys

When scanning the version store across all paths, the store SHALL NOT read or emit duplicate records if both a legacy `\`-keyed store file and a canonical `/`-keyed store file exist for the same path.

#### Scenario: Both legacy and canonical store files exist

- **WHEN** a version store contains both a `%5C`-encoded legacy file and a `%2F`-encoded canonical file for the same logical path
- **THEN** a store scan emits that path's records once without duplicating the canonical history
