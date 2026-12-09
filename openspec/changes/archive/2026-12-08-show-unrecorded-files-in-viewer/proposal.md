# Proposal

## Why

The viewer's Changes screen is drawn only from the version store, so a memory
file that was never written through the memory tool has no record and never
appears there — and on the Files screen such a file shows only a line count,
with no date at all. Since memory is "just files", a root that is edited by
hand or by another tool reads as if new documents never arrived and old ones
were never created.

## What Changes

- **Changes also surfaces unrecorded files.** A memory file present in the
  memory root but with no version record appears in the feed as a `new` entry,
  dated from the filesystem, ordered with the recorded changes by that date.
  Its row shows no version, and selecting it opens the Reader at the file's
  current content.
- **Files shows a created date.** Every entry gains a created date: the first
  recorded version's time when the file has history, otherwise the filesystem's
  creation (birth) time, falling back to the last-modified time where the
  platform or filesystem does not provide one.
- **The viewer stays read-only.** Both additions only read the memory root; no
  memory file or version record is created, changed, or deleted, and the store
  keeps meaning "what the memory tool recorded".
- **The CLI `changes` command is unchanged** — this is a viewer change; the
  recorded log keeps its meaning.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `web-ui`: The Changes feed additionally lists memory files that have no
  version record as `new` entries dated from the filesystem, and the Files
  screen additionally shows each file's created date. Both remain read-only.

## Impact

- `src/web/mod.rs` — the changes payload gains filesystem-derived `new`
  entries; the per-file entry gains a created date.
- `src/web/app.js`, `src/web/app.css` — a `new` Changes row and a created stamp
  on the Files row.
- `src/inspect.rs` — a shared helper for unrecorded files, if one is needed;
  the CLI `changes` output stays store-only.
- `README.md` web-viewer section, updated on archive.
