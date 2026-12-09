# Spec Delta

## MODIFIED Requirements

### Requirement: Single unified memory tool
The server SHALL expose exactly one tool named `memory` whose input schema requires `command` and `path`, declares `command` as the enum `view`, `create`, `str_replace`, `insert`, `delete`, `rename`, `describe`, `history`, `restore`, and declares `file_text`, `old_str`, `new_str`, `insert_line`, `insert_text`, `new_path`, `view_range`, `version`, and `description` as optional properties.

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

#### Scenario: Original commands are unchanged
- **WHEN** any of `view`, `create`, `str_replace`, `insert`, `delete`, or `rename` is called without `description` or `version`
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

### Requirement: View shows directory listings
The server SHALL return a recursive listing of the directory when `view` targets a directory, annotating each file with its line count and its description when it has one, and each directory as a branch in the tree, and SHALL ignore `view_range` in this case.

#### Scenario: Directory listing
- **WHEN** `view` targets a directory containing two files and one subdirectory with a file
- **THEN** the result shows the tree of all three files and the subdirectory, with line counts for each file

#### Scenario: Directory listing carries descriptions
- **WHEN** `view` targets a directory whose files include some with a description and some without
- **THEN** each described file shows its description and each undescribed file shows none, alongside line counts for all

#### Scenario: view_range ignored for directories
- **WHEN** `view` targets a directory with `view_range: [1, 5]`
- **THEN** the full recursive listing is returned without error

## ADDED Requirements

### Requirement: A description records what a file is
The server SHALL accept an optional `description` on `create`, `str_replace`, and `insert`, storing it with the version they record, and SHALL inherit the file's current description when it is omitted. `describe` with a `path` and a `description` SHALL set the file's description by recording a version whose content is the file's current content and whose cause is `describe`.

#### Scenario: A description is set on create
- **WHEN** `create` writes a file with a `description`
- **THEN** the recorded version carries that description and `history` shows it

#### Scenario: An edit inherits the description
- **WHEN** `str_replace` or `insert` edits a described file without a `description`
- **THEN** the new version carries the file's existing description, unchanged

#### Scenario: An edit overrides the description
- **WHEN** `str_replace` edits a described file with a new `description`
- **THEN** the new version carries the new description and the timeline records the change

#### Scenario: Describe sets the description alone
- **WHEN** `describe` targets an existing file with a new `description`
- **THEN** the file's content is unchanged and a version with cause `describe` and the new description is recorded

#### Scenario: Describe on a missing file fails
- **WHEN** `describe` targets a path that does not exist
- **THEN** the result is an error result naming the missing path

### Requirement: Tool description documents descriptions
The `memory` tool's description SHALL explain that a memory file may carry a description of what it is, that `describe` sets a file's description, and that the mutating commands accept a `description`.

#### Scenario: Description guidance present
- **WHEN** the tool list is returned
- **THEN** the `memory` tool's description explains `description` and `describe`
