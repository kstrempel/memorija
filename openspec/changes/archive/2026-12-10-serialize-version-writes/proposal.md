# Proposal

## Why

Two writers touching the same memory file can corrupt the version store, and a
mutation can leave a file changed with no version record.

Observed 2026-12-10: two MCP writes to one memory file, issued together,
interleaved their appends. `versions::append` reads the existing records to pick
the next sequence number and then appends, with no lock, so the two writers
produced one garbled line in the store file — after which every later write to
that path failed until the store was repaired by hand.

Separately, `create`, `str_replace`, and `insert` write the memory file *before*
they append the version record, so when that append failed the file stayed
changed but unrecorded — the "every edit is versioned" promise, broken.

This is not hypothetical for the planned dreaming feature: a dream mass-rewrites
files while live sessions may be writing, which is the same race at scale.

## What Changes

- Serialize mutations with an advisory lock held for the whole mutation, so two
  writers cannot interleave a version-store append or a read-modify-write of one
  file. The lock is cross-process, so an MCP server, a second server, and the
  CLI stay consistent on one store.
- Make a mutation's file change and its version record all-or-nothing: the
  record is written first and rolled back if the file write fails, so a memory
  file is never changed without a record, and no record is left for a change
  that did not land.
- No new dependency: the standard library's advisory file lock
  (`std::fs::File::lock`) provides it.

Explicitly **not** changing: `delete` and `rename` still record no version (a
separate question, left for its own change); the `memory` tool's schema is
untouched; reads are not serialized, so `view`, `history`, and `search` stay
unblocked.

## Capabilities

### Modified Capabilities

- `memory-versions`: adds requirements that concurrent mutations are serialized,
  and that a file change and its version record are all-or-nothing.

## Impact

- **Code**: `src/versions.rs` (the lock and the append ordering) and
  `src/ops.rs` (acquire the lock for mutating commands; order the write and the
  record), plus tests.
- **Behavior**: unchanged for a single writer with a writable store; the change
  is visible only under concurrency or a store-write failure.
- **MCP surface**: none — no new tool, field, or command.
- **Docs**: a Development note in the README on the store's locking and
  atomicity.
