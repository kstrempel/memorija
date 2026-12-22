# Spec Delta

## ADDED Requirements

### Requirement: Restore recreates deleted files with version history

The `restore` command SHALL succeed when the target path does not currently exist on disk as long as the path has recorded version history, recreating the file and any missing parent directories; `restore` SHALL still refuse a path that is currently an existing directory.

#### Scenario: Restore a deleted file

- **WHEN** `memory` is called with `command: "restore"`, `path`, `version`, and `message` for a file that was deleted after having versions recorded
- **THEN** the file is recreated with that version's content and description, and a new `restore` version is recorded

#### Scenario: Restore targeting a directory is refused

- **WHEN** `memory` is called with `command: "restore"` targeting an existing directory
- **THEN** the server returns an `isError` result stating the path is a directory
