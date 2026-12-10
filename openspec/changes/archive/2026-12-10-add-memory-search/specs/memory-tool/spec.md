# Spec Delta

## MODIFIED Requirements

### Requirement: Single unified memory tool
The server SHALL expose exactly one tool named `memory` whose input schema requires `command` and `path`, declares `command` as the enum `view`, `create`, `str_replace`, `insert`, `delete`, `rename`, `describe`, `history`, `restore`, `search`, and declares `file_text`, `old_str`, `new_str`, `insert_line`, `insert_text`, `new_path`, `view_range`, `version`, `description`, `message`, and `query` as optional properties.

#### Scenario: Client discovers the tool
- **WHEN** an MCP client lists the server's tools
- **THEN** exactly one tool named `memory` is returned, with a description mentioning persistent memory files and an input schema whose `required` array is exactly `["command", "path"]`

#### Scenario: Tool description guides usage
- **WHEN** the tool list is returned
- **THEN** the `memory` tool's description explains that paths are relative to the memory root and what each command does

#### Scenario: Versioning commands are present in the schema
- **WHEN** the tool's input schema is inspected
- **THEN** `command` includes the values `history` and `restore`, and `version` is declared as an optional property

#### Scenario: Description command is present in the schema
- **WHEN** the tool's input schema is inspected
- **THEN** `command` includes the value `describe`, and `description` is declared as an optional property

#### Scenario: Message property is present in the schema
- **WHEN** the tool's input schema is inspected
- **THEN** `message` is declared as an optional property and the `required` array is still exactly `["command", "path"]`

#### Scenario: Search command is present in the schema
- **WHEN** the tool's input schema is inspected
- **THEN** `command` includes the value `search`, `query` is declared as an optional property, and the `required` array is still exactly `["command", "path"]`

#### Scenario: Original commands are unchanged
- **WHEN** `view`, `delete`, or `rename` is called without `description` or `version`
- **THEN** the call behaves exactly as specified by the original command requirements

## ADDED Requirements

### Requirement: Search command recalls files by meaning

The server SHALL accept `command: "search"` with a `query`, interpret `path` as the
scope to search under, and return the memory files whose content best matches the
query, ranked by similarity, each naming its path and an excerpt. A `search` call
without a `query` SHALL be rejected with an error result naming `query`.

#### Scenario: A search finds a relevant file

- **WHEN** the tool is called with `command: "search"` and a `query` describing a topic a memory file covers
- **THEN** the result lists that file, ranked by how well it matches, with an excerpt of its content

#### Scenario: Search without a query

- **WHEN** the tool is called with `command: "search"` and no `query`
- **THEN** the result is an error result naming `query` as required for `search`

#### Scenario: Search is scoped by path

- **WHEN** the tool is called with `command: "search"`, a `query`, and a `path` naming a subdirectory
- **THEN** only files at or under that directory are considered

#### Scenario: A search with no match

- **WHEN** the tool is called with `command: "search"` and a `query` no memory file matches
- **THEN** the result is an empty list with no error

### Requirement: Tool description documents search

The `memory` tool's description SHALL explain that `search` finds memory files by
meaning rather than by name, and SHALL direct the model to use it to recall
relevant memories, in addition to viewing the memory root.

#### Scenario: Search guidance present

- **WHEN** the tool list is returned
- **THEN** the `memory` tool's description explains the `search` command and when to use it
