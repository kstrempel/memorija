# Proposal

## Why

A review of `memorija` surfaced several correctness edge cases, unnecessary I/O on read/search paths, and CLI ergonomics gaps: the web viewer's live poller misses external edits in subdirectories and drops `from=search` on document links; semantic search fails to split single lines exceeding `CHUNK_CHARS`, rewrites `index.jsonl` on no-op searches, and reads all candidate files before truncating to `limit`; version-store lookups parse full `.jsonl` histories when only the latest record is needed and can double-read legacy Windows keys; deleted files with recorded history cannot be restored; invalid calendar dates in `changes` silently roll forward; and there is no way to target an alternate memory root or request JSON output from inspection commands. Addressing these together makes the store safer, faster at scale, and easier to script and operate.

## What Changes

- **Web viewer live updates & link context**:
  - Extend `MovementSignal` in `src/web/mod.rs` to detect external file additions, edits, and deletions in subdirectories of the memory root, not only top-level entries.
  - Preserve `from=search` (alongside `from=files` and `from=changes`) in `api_file` and markdown link rewriting.
- **Semantic search chunking & performance**:
  - Split single lines longer than `CHUNK_CHARS` on character/word boundaries in `search::chunk` so long unwrapped paragraphs are not truncated by the 512-token model limit.
  - Skip rewriting `index.jsonl` in `search::refresh` when no file was added, removed, or modified.
  - Sort and truncate hits to `limit` in `search::rank` before calling `chunk_of` to read matching files from disk.
- **Version store & restore**:
  - Allow `restore` in `src/ops.rs` to recreate a deleted file (and its parent directories) when the path has recorded versions in the store.
  - Optimize `versions::latest_seq`, `versions::latest_description`, and callers (`effective_description`, `store_latest`, `collect_files`) to read only the last record without parsing the full `.jsonl` history, and deduplicate decoded keys in `scan_changes` / `store_latest` when both legacy `\` and canonical `/` store files exist.
- **CLI inspection & root configuration**:
  - Validate actual calendar dates (month lengths and leap years) in `inspect::parse_date` so invalid dates like `2026-02-31` are rejected.
  - Add `--json` output to `list`, `versions`, `changes`, and `search`.
  - Add a global `--root <path>` option and `MEMORIJA_ROOT` environment variable override (defaulting to `~/.memorija/memories`), keeping the shared embedding model cache under `~/.memorija/models` when a home directory is available.
  - Return `Err(...)` cleanly on `serve --http` bind failure instead of calling `std::process::exit(1)`.
  - Update `README.md` command count and table to include `search` (10 commands).

## Capabilities

### New Capabilities

_(none)_

### Modified Capabilities

- `web-ui`: Live updates detect external changes in subdirectories, and Reader document links preserve `from=search`.
- `memory-search`: Single lines exceeding `CHUNK_CHARS` are split into bounded chunks; unchanged indexes are not rewritten; ranking reads chunks only for top `limit` hits.
- `memory-versions`: Store reads for latest metadata avoid full-history parsing and avoid duplicate reads across legacy/canonical keys.
- `memory-tool`: `restore` supports recreating a deleted file that has recorded version history.
- `cli-inspection`: `changes` rejects invalid calendar dates; `list`, `versions`, `changes`, and `search` support `--json`.
- `memory-root`: Support `MEMORIJA_ROOT` and `--root` override while keeping `~/.memorija/memories` as the default.
- `cli`: Add global `--root <path>` option and consistent bind error handling on `serve --http`.

## Impact

- **Code**: `src/root.rs`, `src/cli.rs`, `src/main.rs`, `src/serve.rs`, `src/ops.rs`, `src/versions.rs`, `src/inspect.rs`, `src/search.rs`, `src/web/mod.rs`, `src/web/markdown.rs`.
- **Docs**: `README.md` (document `--root`/`MEMORIJA_ROOT`, `--json`, `restore` on deleted files, and the 10th command `search` in the command table).
- **Tests**: Unit and integration tests across the affected modules (`ops`, `versions`, `search`, `inspect`, `cli`, `web`, `tests/e2e.rs`).
