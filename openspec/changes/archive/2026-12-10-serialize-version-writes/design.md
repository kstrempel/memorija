# Design

## Context

See `proposal.md` — Why. The state that shapes the approach:

- `versions::append` (`src/versions.rs`) reads `latest_seq` for the path, builds
  the record, then opens the store file in append mode and writes one JSON line.
  Nothing guards the read-then-append, and nothing guards the file against a
  second writer.
- The mutating commands in `ops.rs` (`create`, `str_replace`, `insert`,
  `describe`, `restore`) write the memory file first and call `record_change`
  afterwards. `ops::run_in(store, root, args)` is the single dispatch point;
  `view`, `history`, and `search` are the read-only commands.
- The toolchain is Rust 1.99, so `std::fs::File::lock` (stable since 1.89) gives
  an advisory lock with no dependency — consistent with the project's
  minimal-deps habit.
- Both store scans (`inspect.rs`) filter entries by the `.jsonl` extension, so a
  file of another name inside the store directory is invisible to them.
- `search.rs` guards its in-process model/index with a `Mutex` and writes the
  index by temp-file-then-rename, so the derived index is already its own,
  separate concern.

## Goals / Non-Goals

**Goals**

- Two writers on one store cannot interleave; the store stays parseable and each
  path's sequence stays contiguous.
- A memory file is never changed without a record, and no record is written for
  a change that did not land.
- No new dependency; reads are unaffected.

**Non-Goals**

- No change to what `delete` and `rename` record (they still record nothing).
- No schema or surface change to the `memory` tool.
- Not serializing reads, the derived search index, or the web viewer.

## Decisions

**D1 — Serialize with a standard-library advisory lock on `<store>/.lock`.**
A mutation acquires an exclusive `std::fs::File::lock()` on one lock file per
store and holds it for the whole mutation, released when the guard drops (the
lock is tied to the open file description). The file has no `.jsonl` extension,
so the store scans ignore it, and it lives beside the memory root, outside the
memory tree. Alternatives: a process-local `Mutex` (rejected — it does not cover
two servers, or a server and the CLI, which is exactly the observed failure's
shape once more than one process is involved); a lock file per recorded path
(rejected — more files for no benefit at this scale); the `fs2`/`fs4` crate
(rejected — `std` covers it, and the project avoids dependencies it can).

**D2 — Append the record first, and roll it back if the file write fails.**
The mutation writes its version record, then the memory file; if the file write
fails, the just-appended record is truncated back to the store file's previous
length. So the failure window can only ever show a record whose content is about
to land, never a changed file with no record. Concretely, `append` returns a
pending-record guard that commits on success and truncates on drop. Alternatives:
write the file then append, rolling the content back on an append failure
(rejected — it needs each command to keep the previous content and still leaves
the store able to lag the file); no rollback (rejected — that is the bug).

**D3 — The lock covers mutating commands only.**
`ops::run_in` takes the guard for `create`, `str_replace`, `insert`, `delete`,
`rename`, `describe`, and `restore`; `view`, `history`, and `search` run
lock-free, so a reader never waits behind a writer. `delete` and `rename` take
the lock even though they record nothing, so a tree change cannot race a
writer's read-modify-write of the same path.

**D4 — The lock is taken when dispatch reaches a mutating command.**
`ops::run_in` acquires the guard for a mutating command before it dispatches;
argument validation lives inside each command, so a call that is later rejected
holds the lock only briefly. The store directory is created before locking, so
the lock file's parent exists.

## Risks / Trade-offs

- **[Advisory locks are unreliable on some network filesystems]** → The store is
  local by default (`~/.memorija`); note the limitation rather than work around
  it.
- **[A lock-free reader can briefly see a pending record that is then rolled
  back]** → The window is tiny and exists only when a file write fails; the
  rollback truncates to the previous length, so the store returns to its exact
  prior state.
- **[A mutation waits while another holds the lock]** → Mutations are short
  (one file, one line); the wait is bounded by the other mutation's file write.
- **[A leftover lock file]** → Harmless: the lock is released when the process
  exits or the guard drops; the file's mere presence is not a lock.
- **[The derived search index is not covered]** → Out of scope; it already writes
  by temp-file-then-rename, and a stale index is corrected on the next refresh.
- **[`delete`/`rename` still record no version]** → Deliberately out of scope; it
  is a separate, larger question about what a deletion means in the history.

## Migration Plan

No data migration. The behavior is unchanged for a single writer with a writable
store; the new code path only matters under concurrency or a store-write
failure. Reverting the change restores the previous behavior.

## Open Questions

- Whether `delete` and `rename` should record a version, and how a deletion
  appears in a path-keyed history. Its own change; the specs here do not depend
  on it.
- Whether the advisory lock should also cover the derived search index once
  dreaming mass-rewrites files. Deferred; the index already tolerates concurrent
  writers.
