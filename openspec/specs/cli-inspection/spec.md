# cli-inspection Specification

## Purpose

Defines the binary's human-facing inspection commands — `list`, `show`, `versions`, and `changes` — which let a person examine the memory tree and its version history directly from the shell. All four are read-only: they report on the memory root and version store without ever modifying either.

## Requirements

### Requirement: List subcommand shows all memory files
The binary SHALL accept a `list` subcommand that prints a recursive listing of every file and directory in the memory root, each file shown with its line count, its available version range, and its description when it has one, without starting the MCP server.

#### Scenario: Listing a populated memory root
- **WHEN** the binary is invoked as `memorija list` and the memory root contains nested files
- **THEN** the output names every file, including files in subdirectories, each with its line count and the range of version numbers recorded for it, and the process exits with code zero

#### Scenario: Listing shows descriptions
- **WHEN** the binary is invoked as `memorija list` and the memory root contains files with and without descriptions
- **THEN** each described file shows its description and each undescribed file shows none, alongside line counts and version ranges

#### Scenario: Listing with no memory yet
- **WHEN** the binary is invoked as `memorija list` and the memory root does not exist
- **THEN** the process prints `no memories yet`, exits with code zero, and does not create or seed the memory root

### Requirement: Show subcommand prints a memory file
The binary SHALL accept a `show <file>` subcommand that prints one memory file's content, and SHALL accept an optional version number argument that selects the file's recorded content at that version instead of the live file.

#### Scenario: Showing the live file
- **WHEN** the binary is invoked as `memorija show notes.md` for an existing memory file
- **THEN** the file's current content is printed and the process exits with code zero

#### Scenario: Showing a past version
- **WHEN** the binary is invoked as `memorija show notes.md 2` and the file has a version 2 record
- **THEN** the content recorded for version 2 is printed, not the live content

#### Scenario: Showing an unknown version
- **WHEN** the binary is invoked with a version number the file has no record for
- **THEN** the process exits non-zero with an error naming the file's available version range

#### Scenario: Showing a missing file
- **WHEN** the binary is invoked as `memorija show` for a path that does not exist in the memory root
- **THEN** the process exits non-zero with an error naming the path

### Requirement: Show renders markdown on a terminal
The `show` subcommand SHALL render the file as styled markdown when standard output is a terminal, and SHALL print the file's raw content when standard output is piped. A `--raw` flag SHALL force raw output and a `--render` flag SHALL force rendered output regardless of stdout type.

#### Scenario: Rendering on a terminal
- **WHEN** `memorija show notes.md` runs with standard output connected to a terminal
- **THEN** the markdown is printed in rendered, styled form

#### Scenario: Piping falls back to raw
- **WHEN** `memorija show notes.md` runs with standard output piped to another process
- **THEN** the file's raw content is printed, containing no terminal styling

#### Scenario: Explicit flags override detection
- **WHEN** `show` is invoked with `--raw` on a terminal, or with `--render` into a pipe
- **THEN** the forced behavior is used: raw output in the first case, rendered output in the second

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

### Requirement: Changes timespan grammar
The `changes` subcommand SHALL accept a timespan of a duration suffix (`<n>h`, `<n>d`, `<n>w`, `<n>m`), an absolute `YYYY-MM-DD` date meaning since that day's start, a `START..END` date range, or `all`; a missing timespan SHALL default to the last 7 days. An unparseable timespan or an invalid calendar date (such as `2026-02-31` or `2025-02-29`) SHALL be rejected with a usage error.

#### Scenario: Duration suffixes
- **WHEN** `changes` is invoked with `24h`, `7d`, `2w`, or `3m`
- **THEN** only records whose timestamp falls within that rolling window before now are shown

#### Scenario: Absolute date and range
- **WHEN** `changes` is invoked with `2026-11-01`, only records from that day's start are shown; with `2026-10-01..2026-10-31`, only records within the range are shown

#### Scenario: Default timespan
- **WHEN** `changes` is invoked without a timespan
- **THEN** the result is identical to invoking it with `7d`

#### Scenario: Invalid calendar date is rejected
- **WHEN** `changes` is invoked with `2026-02-31` or `2025-02-29`
- **THEN** the process exits non-zero with a usage error naming the invalid value

#### Scenario: Invalid timespan is rejected
- **WHEN** `changes` is invoked with a value matching none of the accepted forms
- **THEN** the process exits non-zero with a usage error naming the invalid value

### Requirement: Inspection commands are read-only
The inspection commands SHALL not modify memory: they SHALL not create or seed the memory root, SHALL not append version records, and SHALL not change any memory file. `search` MAY build or refresh the derived search index and download the embedding model under `~/.memorija`; the other inspection commands SHALL perform no filesystem changes at all.

#### Scenario: Inspection leaves no trace on a fresh machine
- **WHEN** `list`, `show`, `versions`, or `changes` is invoked on a machine where the memory root does not exist
- **THEN** after the process exits, neither the memory root nor the version store directory exists

#### Scenario: Search does not modify memory
- **WHEN** `search` is invoked, whether or not the derived index must be built
- **THEN** no memory file and no version record is created, changed, or deleted

### Requirement: Inspection output spells paths with forward slashes
Every path an inspection command prints for a memory file or directory SHALL use `/` between segments on every platform, whether the path comes from walking the memory tree or from a record the version store holds. A directory entry SHALL keep its trailing `/`.

#### Scenario: Listing a nested tree on Windows
- **WHEN** `memorija list` runs on Windows against a root holding `projects/alpha/notes.txt`
- **THEN** the output names `projects/`, `projects/alpha/` and `projects/alpha/notes.txt` with their line counts and version ranges

#### Scenario: Viewing a directory on Windows
- **WHEN** `memorija view /memories` runs on Windows against the same tree
- **THEN** each entry is spelled with `/`, so a path copied from the output addresses the same file on the same machine

#### Scenario: The change log normalises old records
- **WHEN** `memorija changes` reads a record an earlier Windows build wrote with `\` separators
- **THEN** the row still names the file with `/` segments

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

### Requirement: Inspection commands support JSON output

The `list`, `versions`, `changes`, and `search` subcommands SHALL accept a `--json` flag that writes structured JSON to standard output instead of tab-delimited text.

#### Scenario: List with JSON output

- **WHEN** `memorija list --json` runs on an existing memory root
- **THEN** stdout is valid JSON containing the file entries with path, line count, latest version, and description

#### Scenario: Versions, changes, and search with JSON output

- **WHEN** `memorija versions <file> --json`, `memorija changes --json`, or `memorija search <query> --json` runs
- **THEN** stdout is valid JSON representing the same records or search hits as the text output
