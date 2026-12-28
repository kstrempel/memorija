# Design

## Context

See `proposal.md` for the motivation and list of targeted fixes across `web-ui`, `memory-search`, `memory-versions`, `memory-tool`, `cli-inspection`, `memory-root`, and `cli`. All changes stay within the existing single-crate Rust architecture and preserve on-disk compatibility with existing `~/.memorija/memories`, `~/.memorija/versions/*.jsonl`, and `~/.memorija/index/index.jsonl` stores.

## Goals / Non-Goals

**Goals:**
- Keep the web viewer's SSE live updates accurate for nested directories and preserve `from=search` across document links.
- Ensure semantic search indexes oversized single lines without silent truncation, avoids redundant index rewrites, and avoids reading unreturned files from disk.
- Avoid O(history) parsing on latest-version metadata lookups, deduplicate legacy/canonical store scans, and allow `restore` on deleted files with version history.
- Validate calendar dates strictly, add `--json` to inspection commands, and support `--root` / `MEMORIJA_ROOT` without duplicating the embedding model cache.

**Non-Goals:**
- Changing the `.jsonl` version-store format or introducing a database.
- Adding `delete` or `rename` tombstones to the version store (beyond allowing `restore` on a deleted path whose history already exists).
- Adding authentication or write capabilities to the web viewer.

## Decisions

### 1. Recursive metadata walk for `MovementSignal::root_signal`
- **Choice**: Walk `root` recursively in `root_signal`, skipping hidden entries (`.` prefix) and symlinks, accumulating entry count and max `mtime_nanos` across all files and directories.
- **Alternative**: OS file-watcher (`notify` crate). Rejected to avoid adding a new platform-specific dependency and event-debouncing complexity when the 1-second metadata poll already satisfies the spec and works uniformly across platforms.

### 2. Splitting oversized single lines in `search::chunk`
- **Choice**: In `pack_section`, when a single line's character length + 1 exceeds `max_chars`, split it into chunks of at most `max_chars` characters, breaking at the last whitespace before `max_chars` when available (or at `max_chars` chars otherwise). Each sub-chunk keeps the line's 1-based `start_line` and `end_line`.
- **Alternative**: Token-based splitting with a tokenizer. Rejected because `fastembed` does not expose its internal tokenizer cleanly and `CHUNK_CHARS = 1600` is already calibrated for the 512-token limit.

### 3. Skipping no-op `index.jsonl` writes and deferring `chunk_of` in `search`
- **Choice**: Track `dirty` in `refresh` (set when `meta` mismatched, any file is embedded, or any cached path disappeared from `memory_files`), and call `write_index` only when `dirty` is true. In `rank`, sort and `truncate(limit)` on `(score, &ChunkRecord)` before calling `chunk_of`.
- **Rationale**: Eliminates O(index_size) JSON serialization on unchanged searches and O(corpus) file reads on broad queries.

### 4. Tail-reading the last record in `versions`
- **Choice**: Add a `read_last_record(file: &Path)` helper using `BufReader` + `Seek` from the end of the `.jsonl` file (reading backwards in 8 KiB blocks until a newline precedes the final non-empty line, falling back to full read for small files) and expose `latest_meta(store, rel) -> Result<Option<(u64, Option<String>)>, String>`. Use `latest_seq` / `latest_meta` in `ops::effective_description`, `search::collect_files`, and `inspect::store_latest`.
- **Alternative**: Maintaining a sidecar `.meta` file per path. Rejected to keep the store single-file-per-path and avoid sync/locking complexity.

### 5. Deduplicating legacy `\` and canonical `/` store keys
- **Choice**: In `inspect::scan_changes` and `inspect::store_latest`, track a `HashSet<String>` of decoded canonical `rel` keys so if both `%5C` and `%2F` files exist, the path is processed once.

### 6. Restoring deleted files in `ops::restore`
- **Choice**: In `ops::restore`, allow `symlink_metadata(&target.path)` to return `NotFound` (still rejecting if it exists and `is_dir()`). `record_at` looks up the version in the store by `rel_key`, and `commit_change` writes the file via `write_new_content` (which creates missing parent directories).
- **Rationale**: Version records already survive deletion in `~/.memorija/versions/`; removing the live-file existence check makes accidental deletions recoverable without changing the store format.

### 7. Calendar date validation via civil round-trip
- **Choice**: In `inspect::parse_date`, convert `(year, month, day)` to epoch days with `days_from_civil` and immediately convert back with `versions::civil_from_days`. Reject if the round-tripped `(y, m, d)` differs from the input.
- **Rationale**: Exact Gregorian validation (including leap years) in 3 lines with zero new dependencies.

### 8. `--root` / `MEMORIJA_ROOT` and shared model cache
- **Choice**: Add a global `#[arg(long, global = true)] root: Option<PathBuf>` on `Cli` and resolve `cli_root -> env("MEMORIJA_ROOT") -> $HOME/.memorija/memories`. Keep `store_dir(root)` and `index_dir(root)` beside `root`, while `models_dir(root)` uses `~/.memorija/models` when `HOME`/`USERPROFILE` is set and falls back to `beside(root, "models")` otherwise.
- **Rationale**: Lets users switch memory stores without re-downloading the 130 MB `bge-small-en-v1.5` weights per store.

### 9. `--json` flag on inspection commands
- **Choice**: Add `#[arg(long)] json: bool` to `List`, `Versions`, `Changes`, and `Search` subcommands, serializing structured structs with `serde_json::to_string_pretty`.

## Risks / Trade-offs

- **Recursive `root_signal` on very large memory trees** → The walk only stats metadata (`read_dir` + `metadata`) and skips hidden dirs, which is sub-millisecond for thousands of markdown files.
- **Tail-seeking on `.jsonl` with multi-line/corrupt trailing bytes** → Trim trailing empty lines when scanning backwards; if a single record exceeds the initial buffer chunk, loop backwards until `\n` or start-of-file.
- **`models_dir` using `HOME` when `--root` is set** → Existing tests that isolate `HOME` to a temp dir continue to isolate `models_dir` as well; tests that pass `--root` directly without touching `HOME` will use the user's cached model if present (or `SEARCH_OVERRIDE` in unit tests).
