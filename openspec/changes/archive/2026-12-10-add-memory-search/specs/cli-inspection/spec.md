# Spec Delta

## MODIFIED Requirements

### Requirement: Inspection commands are read-only
The inspection commands SHALL not modify memory: they SHALL not create or seed the memory root, SHALL not append version records, and SHALL not change any memory file. `search` MAY build or refresh the derived search index and download the embedding model under `~/.memorija`; the other inspection commands SHALL perform no filesystem changes at all.

#### Scenario: Inspection leaves no trace on a fresh machine
- **WHEN** `list`, `show`, `versions`, or `changes` is invoked on a machine where the memory root does not exist
- **THEN** after the process exits, neither the memory root nor the version store directory exists

#### Scenario: Search does not modify memory
- **WHEN** `search` is invoked, whether or not the derived index must be built
- **THEN** no memory file and no version record is created, changed, or deleted

## ADDED Requirements

### Requirement: Search subcommand finds files by meaning

The binary SHALL accept a `search <query> [path]` subcommand that prints the
memory files most similar in meaning to the query, ranked, each with its path and
an excerpt of its content, without starting the MCP server. An omitted scope
searches the whole memory root; a `path` scope narrows the search to files at or
under it.

#### Scenario: Searching the whole memory

- **WHEN** the binary is invoked as `memorija search "how do I deploy"`
- **THEN** the files most similar in meaning to the query are printed, ranked, each with its path and an excerpt, and the process exits with code zero

#### Scenario: Scoping the search to a directory

- **WHEN** the binary is invoked as `memorija search "deploy" projects/alpha`
- **THEN** only files at or under `projects/alpha` are considered

#### Scenario: A search with no match

- **WHEN** the query matches no memory file
- **THEN** no result lines are printed and the process exits with code zero

### Requirement: Search query is required

The `search` subcommand SHALL reject an invocation with no query with a usage
error and a non-zero exit code.

#### Scenario: Missing query

- **WHEN** the binary is invoked as `memorija search` with no query
- **THEN** the process exits non-zero with a usage error naming the missing query
