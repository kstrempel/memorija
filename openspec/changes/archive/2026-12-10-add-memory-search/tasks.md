# Tasks

## 1. Dependency and build spike

- [x] 1.1 Add `fastembed` as an always-on dependency and a minimal local embed call; verify `cargo build` succeeds and a test embeds one string into a 384-dimension vector
- [x] 1.2 Verify the crate builds for the three remaining release targets (`x86_64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`), and that the pinned fastembed feature set and the Intel-macOS drop are recorded in the design

## 2. Index and model core (`memory-search`)

- [x] 2.1 Implement model loading with weights cached under `~/.memorija/models`; verify a test shows the first run downloads and a second run makes no network request (offline after cache)
- [x] 2.2 Implement markdown-aware chunking at the model's input limit with overlap; verify tests: a long file yields multiple chunks, a short file yields one
- [x] 2.3 Implement the index format — vectors keyed by `(path, seq)` in one `index.jsonl` whose first line records model identity, dimension, and chunking parameters (one file, so a refresh is a single atomic rename); verify a write-then-read round-trip test
- [x] 2.4 Implement rebuild-on-mismatch: verify tests that a changed model identity or changed chunking parameters causes a full rebuild before the next query
- [x] 2.5 Implement lazy incremental refresh comparing version `seq` and file mtime; verify tests: a changed file is re-embedded, an unchanged corpus is not, and a mutation through the memory tool performs no embedding
- [x] 2.6 Implement atomic index replacement; verify tests: a reader during a refresh sees a complete index, and two concurrent refreshes leave a valid, queryable index
- [x] 2.7 Implement ranking, file-level dedupe with the best-matching excerpt and line range, and scope filtering; verify tests covering the ranking, dedupe, scope, and empty-result scenarios in the `memory-search` spec

## 3. MCP `search` command (`memory-tool`)

- [x] 3.1 Add `search` to the command enum and `query` to the tool args, keeping `required` exactly `["command", "path"]`; verify the updated `src/args.rs` schema tests pass and the enum lists ten commands
- [x] 3.2 Dispatch `search` through the index module, with `path` as scope and a validation error naming `query` when it is missing; verify tests for a matching query, a missing query, a scoped query, and an empty result
- [x] 3.3 Document `search` in the `memory` tool description as part of recall; verify a test asserts the description explains search

## 4. CLI `search` subcommand (`cli-inspection`)

- [x] 4.1 Add `search <query> [path]` to CLI parsing and `memorija help`; verify `memorija help search` prints its usage and `memorija search` with no query exits non-zero with a usage error
- [x] 4.2 Implement ranked output with path and excerpt, searching the whole root when no scope is given; verify `memorija search "<query>"` returns ranked files on a seeded store, and a no-match query exits zero with no lines
- [x] 4.3 Confirm `search` never modifies a memory file or version record; verify a test asserts the memory root and version store are unchanged after a search that builds the index
- [x] 4.4 Document the `search` subcommand in the README's CLI section; verify the documented command runs as written

## 5. Web search surface (`web-ui`)

- [x] 5.1 Add a search API endpoint that reads the index (building it lazily if needed) and returns ranked files with excerpts; verify an API test returns ranked results for a seeded store
- [x] 5.2 Add the query control and results view, carry the query in the address, and open the Reader from a result; verify the query survives a reload and a result opens the file
- [x] 5.3 Show a clear "preparing the index" state when the first search must build it; verify the first-search flow shows results once ready instead of failing
- [x] 5.4 Verify the search surface keeps the Content-Security-Policy unchanged and requests nothing from a third-party origin, and that no memory file or version record changes; verify the existing web posture tests still pass with a search test added
- [x] 5.5 Document the viewer's search in the README's web section; verify the described behavior matches the running viewer

## 6. Integration checks

- [x] 6.1 End-to-end: create a memory through the MCP tool, then find it by meaning through both the CLI and the web viewer, and confirm offline search works once the model is cached
- [x] 6.2 Delete `~/.memorija/index` and confirm the next query rebuilds it and returns the same files, with no memory file or version record affected

## 7. Platform matrix follows the Intel-macOS drop (`ci-release`)

- [x] 7.1 Remove `x86_64-apple-darwin` from the build matrices in `.github/workflows/ci.yml` and `.github/workflows/release.yml` and change the release job's expected archive count from four to three; verify both workflows list exactly three targets
- [x] 7.2 Update the README platform table to drop the Intel macOS archive and state that macOS support is Apple-silicon only; verify the table matches the three supported targets
- [x] 7.3 Confirm the change validates with the added `ci-release` delta; verify `openspec validate add-memory-search --strict` passes

## Workflow follow-up

- Archive the change after review, updating `README.md` (user-facing features, usage, and any developer notes) and bumping the crate version in `Cargo.toml` per `AGENTS.md`.
