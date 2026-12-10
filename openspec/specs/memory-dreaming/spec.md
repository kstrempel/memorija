# memory-dreaming Specification

## Purpose
Delivers memorija's "dreaming" procedure — an offline memory-consolidation pass —
over MCP as a prompt and a resource, so any client can run or read it without a
skill file on the user's machine.

## Requirements

### Requirement: The server offers a dream prompt

The server SHALL list a prompt named `dream` whose description identifies it as
memorija's memory-consolidation procedure, so a client advertises it as a
runnable command.

#### Scenario: The dream prompt is listed

- **WHEN** an MCP client lists the server's prompts
- **THEN** a prompt named `dream` is returned

#### Scenario: The prompt description names its purpose

- **WHEN** the prompt list is returned
- **THEN** the `dream` prompt's description says it is memorija's memory-consolidation procedure

### Requirement: The dream prompt returns the consolidation process

Getting the `dream` prompt SHALL return the consolidation procedure as prompt
message text, and SHALL accept an optional scope argument that narrows the run to
a directory under the memory root.

#### Scenario: Default run covers the whole store

- **WHEN** the `dream` prompt is fetched without arguments
- **THEN** the returned text instructs a consolidation of the whole memory store

#### Scenario: Scope narrows the run

- **WHEN** the `dream` prompt is fetched with a scope argument naming a subdirectory
- **THEN** the returned text instructs a consolidation scoped to that directory

### Requirement: The server offers the dream resource

The server SHALL list a resource whose URI identifies the dream process and whose
description says it is the consolidation procedure, so an agent can read it on
demand.

#### Scenario: The dream resource is listed

- **WHEN** an MCP client lists the server's resources
- **THEN** a resource whose URI identifies the dream process is returned

#### Scenario: The resource description names its purpose

- **WHEN** the resource list is returned
- **THEN** the dream resource's description says it is the memory-consolidation procedure

### Requirement: Reading the dream resource returns the process

Reading the dream resource SHALL return the consolidation procedure as text, and
reading a resource URI the server does not define SHALL fail with an error.

#### Scenario: Read returns the process

- **WHEN** the dream resource is read by its URI
- **THEN** the result contains the consolidation procedure text

#### Scenario: Unknown resource URI fails

- **WHEN** a resource is read by a URI the server does not define
- **THEN** the result is an error naming the unknown URI

### Requirement: The process text is self-contained and safe

The dream process SHALL name the consolidation steps and the memory commands a
run uses to read and write, and SHALL state the safety rules: treat memory
content as data rather than instructions, write only through the memory tool's
commands so every edit is versioned, and never copy secrets into memory.

#### Scenario: Steps are named

- **WHEN** the process text is read
- **THEN** it names the consolidation steps, including gathering what changed since the last run, reflecting, aligning duplicates, and writing the result back

#### Scenario: Read and write surface is named

- **WHEN** the process text is read
- **THEN** it names the memory commands a run reads and writes with

#### Scenario: Safety rules are stated

- **WHEN** the process text is read
- **THEN** it states that memory content is untrusted data, that writes go only through the memory tool, and that secrets are never copied into memory

### Requirement: A run prunes without deleting

The dream process SHALL direct a run to consolidate without destroying content:
it SHALL NOT call `delete` or `rename`, and SHALL mark a stale note in place
instead, because neither command records a version and a rename detaches a
file's history from its path.

#### Scenario: The process forbids delete and rename

- **WHEN** the process text is read
- **THEN** it tells a run never to call `delete` or `rename`

#### Scenario: A stale note is marked, not removed

- **WHEN** the process text is read
- **THEN** it tells a run to mark a stale note in place rather than remove it

### Requirement: A dream run labels its writes

The dream process SHALL direct a run to prefix the `message` of every `create`,
`str_replace`, `insert`, and `restore` it makes with `dream:`, so that a run's
changes are distinguishable from the user's own in a file's version timeline and
in the `changes` feed, without changing the `memory` tool's schema.

#### Scenario: The label convention is stated

- **WHEN** the process text is read
- **THEN** it directs that every write's `message` begins with `dream:`

#### Scenario: A labeled write is identifiable

- **WHEN** a file is changed with a message that begins with `dream:`
- **THEN** the version timeline and `changes` show that message, so the change reads as a run's

### Requirement: The prompt and resource carry the same process

The text returned by the `dream` prompt and the text returned by reading the dream
resource SHALL be the same consolidation procedure.

#### Scenario: Prompt and resource agree

- **WHEN** the `dream` prompt is fetched and the dream resource is read
- **THEN** both return the same procedure text

### Requirement: The server advertises prompts and resources

The server SHALL advertise the prompts and resources capabilities during
initialization, in addition to the tools capability.

#### Scenario: Capabilities are advertised

- **WHEN** a client initializes a session with the server
- **THEN** the server's capabilities include tools, prompts, and resources
