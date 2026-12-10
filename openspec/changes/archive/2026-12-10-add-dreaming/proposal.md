# Proposal

## Why

memorija now finds memories by meaning (lexical + vector search), which is the
primitive the long-planned "dreaming" idea was waiting on: an offline pass that
consolidates the memory store — merging duplicates, correcting stale notes,
tightening the index, pruning dead threads. The agreed direction is that
dreaming stays **out of the binary as an LLM**: users have different providers,
so the process is a skill run by a scheduled task on the user's own model.

What the user does not want is a skill file to place and maintain on their
laptop. The process should travel with the server they already run. memorija is
an MCP server, so it can carry the skill itself — as a prompt and a resource —
and every client gets it on connect, with nothing to install.

## What Changes

- Add an MCP **prompt** `dream` to the memorija server. Clients surface prompts
  as commands (OpenCode: `/memorija:dream`), so a user can run a consolidation
  by hand or point a scheduled task at it. The prompt takes an optional scope
  argument so a run can target the whole store or one project.
- Add an MCP **resource** `memorija://dream` carrying the same process text, so
  any agent — including one woken by a scheduled task with no human at the
  keyboard — can read it with the client's resource-read tool and follow it.
- Compile the process text into the binary. It needs no files on disk, no
  network, and no separate install step; it is versioned with the server.
- Direct every write a run makes to carry a `dream:`-prefixed message, so a
  run's changes are identifiable in a file's version timeline and the `changes`
  feed without a change to the `memory` tool's schema.
- Document the prompt, the resource, and a scheduled-task recipe in the README.

Explicitly **not** changing: no LLM and no scheduler are added to memorija; no
new tool is added and the `memory` tool's schema is untouched; the process text
is instructions only and never runs on its own.

## Capabilities

### New Capabilities

- `memory-dreaming`: the dream process delivered over MCP as a prompt and a
  resource, so a client can run or read the consolidation procedure without a
  local skill file.

### Modified Capabilities

_None._ The change is additive: existing tools, the `memory` tool schema, and
every current surface keep their behavior.

## Impact

- **Code**: `src/main.rs` (prompt router and resource handlers, server
  capabilities), a new module holding the process text, and tests covering the
  prompt and resource listings/reads.
- **MCP surface**: the server advertises prompts and resources in addition to
  tools. Additive; existing clients that only use tools are unaffected.
- **Docs**: README gains the prompt/resource and a scheduled-task recipe.
- **Dependencies**: none new; `rmcp` already provides the prompt and resource
  plumbing.
