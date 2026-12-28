# Spec Delta

## ADDED Requirements

### Requirement: Global memory root option

The binary SHALL accept a global `--root <path>` option before or after any subcommand to select the memory root directory for that invocation, taking precedence over `MEMORIJA_ROOT` and `~/.memorija/memories`.

#### Scenario: CLI inspection with explicit root

- **WHEN** `memorija --root /path/to/memories list` is invoked
- **THEN** `list` inspects `/path/to/memories` without touching `~/.memorija/memories`

#### Scenario: Bare invocation with explicit root

- **WHEN** `memorija --root /path/to/memories` is invoked with no subcommand
- **THEN** it starts `serve --stdio` against `/path/to/memories`

### Requirement: HTTP bind failure returns a clean error

When `serve --http` cannot bind the requested address, it SHALL report the error to standard error and return a non-zero exit code through normal error propagation rather than calling `process::exit`.

#### Scenario: Port already in use

- **WHEN** `memorija serve --http --port <port>` is invoked for a port already bound by another process
- **THEN** the command prints an error naming the address and exits non-zero cleanly
