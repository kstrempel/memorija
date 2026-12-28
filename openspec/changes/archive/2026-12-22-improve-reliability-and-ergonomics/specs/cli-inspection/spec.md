# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Inspection commands support JSON output

The `list`, `versions`, `changes`, and `search` subcommands SHALL accept a `--json` flag that writes structured JSON to standard output instead of tab-delimited text.

#### Scenario: List with JSON output

- **WHEN** `memorija list --json` runs on an existing memory root
- **THEN** stdout is valid JSON containing the file entries with path, line count, latest version, and description

#### Scenario: Versions, changes, and search with JSON output

- **WHEN** `memorija versions <file> --json`, `memorija changes --json`, or `memorija search <query> --json` runs
- **THEN** stdout is valid JSON representing the same records or search hits as the text output
