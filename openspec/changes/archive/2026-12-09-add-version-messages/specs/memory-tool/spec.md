# Spec Delta

## MODIFIED Requirements

### Requirement: Single unified memory tool
The server SHALL expose exactly one tool named `memory` whose input schema requires `command` and `path`, declares `command` as the enum `view`, `create`, `str_replace`, `insert`, `delete`, `rename`, `describe`, `history`, `restore`, and declares `file_text`, `old_str`, `new_str`, `insert_line`, `insert_text`, `new_path`, `view_range`, `version`, `description`, and `message` as optional properties.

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

#### Scenario: Original commands are unchanged
- **WHEN** `view`, `delete`, or `rename` is called without `description` or `version`
- **THEN** the call behaves exactly as specified by the original command requirements

### Requirement: Per-command argument validation
The server SHALL validate that the optional fields required by the selected command are present and SHALL reject the call with a tool result that explains which field is missing when validation fails.

#### Scenario: Create without file_text
- **WHEN** the tool is called with `command: "create"` and no `file_text`
- **THEN** the result is an error result whose message names `file_text` as required for `create`

#### Scenario: str_replace without old_str
- **WHEN** the tool is called with `command: "str_replace"` and no `old_str`
- **THEN** the result is an error result whose message names `old_str` as required for `str_replace`

#### Scenario: Rename without new_path
- **WHEN** the tool is called with `command: "rename"` and no `new_path`
- **THEN** the result is an error result whose message names `new_path` as required for `rename`

#### Scenario: Describe without description
- **WHEN** the tool is called with `command: "describe"` and no `description`
- **THEN** the result is an error result whose message names `description` as required for `describe`

#### Scenario: Create without message
- **WHEN** the tool is called with `command: "create"`, a `file_text`, and no `message`
- **THEN** the result is an error result whose message names `message` as required for `create`

#### Scenario: str_replace without message
- **WHEN** the tool is called with `command: "str_replace"`, an `old_str`, a `new_str`, and no `message`
- **THEN** the result is an error result whose message names `message` as required for `str_replace`

#### Scenario: Insert without message
- **WHEN** the tool is called with `command: "insert"`, an `insert_line`, an `insert_text`, and no `message`
- **THEN** the result is an error result whose message names `message` as required for `insert`

### Requirement: Version argument validation for history and restore
The server SHALL accept `history` with only `command` and `path`, SHALL require `version` and `message` for `restore`, and SHALL reject calls missing the fields their command needs with a tool result naming the missing field.

#### Scenario: Restore without version
- **WHEN** the tool is called with `command: "restore"` and no `version`
- **THEN** the result is an error result naming `version` as required for `restore`

#### Scenario: Restore without message
- **WHEN** the tool is called with `command: "restore"` and a `version` but no `message`
- **THEN** the result is an error result naming `message` as required for `restore`

#### Scenario: History needs no extra fields
- **WHEN** the tool is called with `command: "history"` and only `path`
- **THEN** the call is valid and the version timeline is returned

## ADDED Requirements

### Requirement: A message records what a change did
The server SHALL accept a `message` on `create`, `str_replace`, `insert`, and `restore`, storing it with the version the command records. A message SHALL be a single non-empty line describing what that change did, SHALL be required for those commands, and SHALL NOT be inherited from the file's previous version. `describe` SHALL NOT accept a message; its `description` already states what the change is.

#### Scenario: A message is recorded with the version
- **WHEN** `create` writes a file with a `message`
- **THEN** the recorded version carries that message and `history` shows it

#### Scenario: A message is not inherited
- **WHEN** a file is created with one message and later edited with a different message
- **THEN** each record carries its own message and the edit does not carry the create's

#### Scenario: A message must be one non-empty line
- **WHEN** `create`, `str_replace`, `insert`, or `restore` is called with an empty or multi-line `message`
- **THEN** the result is an error result explaining the message must be a single non-empty line

#### Scenario: Restore records its message
- **WHEN** `restore` targets a version with a `message`
- **THEN** the appended record has cause `restore` and carries that message

#### Scenario: Describe records no message
- **WHEN** `describe` sets a file's description
- **THEN** the recorded version carries the description and no message

### Requirement: Tool description documents messages
The `memory` tool's description SHALL explain that a change may carry a short `message` describing what it did, that `create`, `str_replace`, `insert`, and `restore` require one, and that `describe` uses its `description` instead.

#### Scenario: Message guidance present
- **WHEN** the tool list is returned
- **THEN** the `memory` tool's description explains `message` and which commands require it
