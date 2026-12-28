# memory-versions Specification

## Purpose

Records the history of memory file changes as logical version records — path, content, cause, timestamp — appended on every mutation, so past states remain retrievable and the model can ask what changed and when. Records are storage-neutral data, kept out of the visible memory tree.

## Requirements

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

### Requirement: Version records are invisible in the memory tree
The server SHALL store version records outside the model-visible memory tree, so that directory listings, recursive views, and containment rules of the memory root never surface them as ordinary files.

#### Scenario: Root listing hides version storage
- **WHEN** `view` targets the memory root after many recorded mutations
- **THEN** the listing shows only the user's memory files and directories, with no version storage entries

#### Scenario: Records are not editable through the tool
- **WHEN** any of the six original commands targets a path inside the version storage
- **THEN** the operation is refused as if the path did not exist

### Requirement: Version causes distinguish change origins
The server SHALL record as the cause of a version the command that produced it (`create`, `str_replace`, `insert`), `describe` for versions created by `describe`, or `restore` for versions created by restore, so history entries state what kind of change each version represents.

#### Scenario: Causes match their commands
- **WHEN** a file is created, edited with `str_replace`, described, and restored to its first version
- **THEN** the four timeline entries show causes `create`, `str_replace`, `describe`, and `restore` respectively

### Requirement: Recorded paths use a canonical form
A version record's path SHALL be the memory file's path relative to the memory root with `/` separating segments, whatever platform wrote it. Decoding a store file name SHALL yield that form, including a name an earlier Windows build wrote with `\` separators, and a store file that exists only under the legacy `\` spelling SHALL still be read from and appended to, so history recorded before this rule stays available.

#### Scenario: A nested mutation records forward slashes
- **WHEN** a nested file such as `projects/alpha/notes.txt` is created on any platform
- **THEN** the appended record's path is `projects/alpha/notes.txt` and its store key encodes the same `/` separators

#### Scenario: A legacy Windows store stays readable
- **WHEN** the store holds records under a `%5C`-encoded name written by an earlier Windows build and history is read for the canonical `a/b.txt` path
- **THEN** those records are returned with their content, causes and timestamps unchanged

#### Scenario: Appending continues a legacy sequence
- **WHEN** a further mutation follows a legacy `\`-keyed record for the same file
- **THEN** the new record is appended beside the old ones with the next sequence number, and reading the canonical path returns the whole history in order

#### Scenario: Two spellings do not split a history
- **WHEN** a file under a nested path is recorded by an earlier Windows build and then edited after this rule takes effect
- **THEN** one history exists for the file, not one per separator spelling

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

### Requirement: Version records carry a message
Each version record SHALL carry an optional `message` set by the command that wrote it, describing what that change did. A message SHALL NOT be inherited from the file's previous version, and a record written before messages existed SHALL read as having no message.

#### Scenario: A message is per change
- **WHEN** a file is edited twice with different messages
- **THEN** each record carries its own message and neither inherits the other's

#### Scenario: A record without a message reads as none
- **WHEN** a version record written before messages existed is read
- **THEN** it reports no message and its content, cause, and timestamp are unchanged

### Requirement: Concurrent mutations are serialized

The server SHALL serialize mutations that share a version store, so that two
writers never interleave a version-store append or a read-modify-write of one
memory file. After any set of concurrent mutations, every record SHALL be
intact, each path's sequence numbers SHALL be contiguous from 1, and the store
SHALL parse.

#### Scenario: Concurrent edits to one file

- **WHEN** two or more mutations to the same memory file are issued at once
- **THEN** the store holds one intact record per mutation, its sequence numbers are contiguous, and the file's content matches the latest record

#### Scenario: Concurrent edits to different files

- **WHEN** mutations to different memory files are issued at once
- **THEN** each file's history is intact and the store parses with no interleaved line

#### Scenario: Writers in different processes

- **WHEN** two servers on one machine write to the same version store at once
- **THEN** their mutations are serialized as if one writer had done them in turn

### Requirement: A mutation records its change or changes nothing

A mutation that changes a memory file's content SHALL either write both the new
content and its version record, or leave the file and the store unchanged. When
the version record cannot be written, the file change SHALL be rolled back; a
change that cannot be written to the file SHALL leave no version record.

#### Scenario: A record that cannot be written leaves the file unchanged

- **WHEN** a mutation runs while the version store is not writable
- **THEN** the memory file's content is unchanged and no record is added

#### Scenario: A successful mutation lands both

- **WHEN** a mutation succeeds
- **THEN** the file holds the new content and the store holds the matching record

#### Scenario: A change that cannot be written adds no record

- **WHEN** a mutation cannot write the memory file
- **THEN** the file is unchanged and no version record is added for it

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
