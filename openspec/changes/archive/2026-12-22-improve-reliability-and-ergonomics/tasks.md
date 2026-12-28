# Tasks

## 1. Web Viewer Live Updates and Search Link Context

- [x] 1.1 Update `MovementSignal::root_signal` in `src/web/mod.rs` to walk subdirectories recursively (skipping hidden entries and symlinks) and add a unit/integration test verifying that creating, editing, or deleting a file in a subdirectory triggers a `MovementSignal` change.
- [x] 1.2 Update `api_file` in `src/web/mod.rs` to preserve `from=search` (in addition to `from=files` and `from=changes`) when rewriting internal markdown links, and add a test verifying `from=search` is retained on linked documents.

## 2. Semantic Search Chunking and Performance

- [x] 2.1 Update `pack_section` in `src/search.rs` to split single lines exceeding `max_chars` into bounded chunks (preferring whitespace boundaries), and add unit tests covering oversized single lines and multi-byte UTF-8 characters.
- [x] 2.2 Track a `dirty` flag in `search::refresh` (`src/search.rs`) so `write_index` is skipped when no files were added, removed, or modified, and add a test verifying the index file's modification time or content is untouched on an unchanged repeat search.
- [x] 2.3 Update `search::rank` (`src/search.rs`) to sort and `truncate(limit)` before calling `chunk_of`, and add a test confirming results and excerpts remain identical when more than `limit` files exceed `MIN_SCORE`.

## 3. Version Store Lookups and Deleted-File Restore

- [x] 3.1 Add tail-reading (`read_last_record` / `latest_meta`) in `src/versions.rs` so `latest_seq`, `latest_description`, `ops::effective_description`, `search::collect_files`, and `inspect::store_latest` read only the final record without parsing full `.jsonl` histories, with unit tests verifying multi-version files and trailing newlines.
- [x] 3.2 Deduplicate decoded canonical keys in `inspect::scan_changes` and `inspect::store_latest` (`src/inspect.rs`) so a store containing both legacy `\` and canonical `/` files for one path does not double-read or emit duplicate records, verified by a unit test.
- [x] 3.3 Update `ops::restore` (`src/ops.rs`) to allow restoring a deleted file that has recorded version history (recreating parent directories and writing the restored file, while still rejecting existing directories), and add unit tests for restoring a deleted file and rejecting a directory.

## 4. CLI Root Override, Date Validation, JSON Output, and Clean Errors

- [x] 4.1 Add `MEMORIJA_ROOT` resolution in `src/root.rs` and global `--root <path>` in `src/cli.rs`, wire the resolved root through `src/main.rs`, `src/serve.rs`, `src/web/mod.rs`, and `src/inspect.rs`, and keep `search::models_dir` at `~/.memorija/models` when a home directory is set; add unit tests for precedence (`--root` > `MEMORIJA_ROOT` > `~/.memorija/memories`).
- [x] 4.2 Update `inspect::parse_date` (`src/inspect.rs`) to validate round-trip civil dates via `versions::civil_from_days`, and add unit tests verifying invalid dates like `2026-02-31` and `2025-02-29` are rejected while `2024-02-29` is accepted.
- [x] 4.3 Add `--json` flag to `List`, `Versions`, `Changes`, and `Search` in `src/cli.rs` and `src/inspect.rs`, and add unit tests verifying valid JSON output for each subcommand.
- [x] 4.4 Update `serve::run_server` (`src/serve.rs`) to return `Err(...)` instead of calling `std::process::exit(1)` on `TcpListener::bind` failure, and update `README.md` to document `--root`/`MEMORIJA_ROOT`, `--json`, `restore` on deleted files, and `search` in the command table/count.

## 5. Verification

- [x] 5.1 Run `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` (outside sandbox if `ort-sys` needs network/cache) and verify all checks pass.

## Workflow follow-up

- Archive the change with `openspec-archive-change` (which also updates `README.md` and bumps the crate version in `Cargo.toml` per `AGENTS.md`).
