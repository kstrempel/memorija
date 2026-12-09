# Spec Delta

## MODIFIED Requirements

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
