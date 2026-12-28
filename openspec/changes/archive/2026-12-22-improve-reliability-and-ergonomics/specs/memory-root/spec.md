# Spec Delta

## MODIFIED Requirements

### Requirement: Memory root location and creation

The server SHALL use `--root` when provided, otherwise `MEMORIJA_ROOT` when set and non-empty, and otherwise `~/.memorija/memories` as its memory root, and SHALL create that directory at startup when it does not exist.

#### Scenario: First launch

- **WHEN** the server starts with no `--root` or `MEMORIJA_ROOT` and `~/.memorija/memories` does not exist
- **THEN** the directory is created and the server starts normally

#### Scenario: Existing root is reused

- **WHEN** the server starts and the resolved memory root already exists with files in it
- **THEN** the existing files are left untouched and remain visible to the `memory` tool

#### Scenario: Environment variable override

- **WHEN** `MEMORIJA_ROOT` is set to a directory path
- **THEN** the server, web viewer, and inspection commands use that directory as the memory root while keeping the shared embedding model cache under `~/.memorija/models` when a home directory is available
