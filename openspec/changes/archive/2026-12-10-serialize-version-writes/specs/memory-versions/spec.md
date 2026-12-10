# Spec Delta

## ADDED Requirements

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
