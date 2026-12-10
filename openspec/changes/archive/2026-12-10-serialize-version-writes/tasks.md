# Tasks

## 1. Serialize mutations with a lock

- [x] 1.1 Add `versions::lock(store)` returning an RAII guard that holds an exclusive `std::fs::File::lock` on `<store>/.lock` (creating the store directory first). Verify with a test that a second acquisition on the same store does not proceed until the first guard drops, and that the lock file is not named `*.jsonl` (so the store scans ignore it).
- [x] 1.2 Acquire the guard in `ops::run_in` for the mutating commands (`create`, `str_replace`, `insert`, `delete`, `rename`, `describe`, `restore`) and not for reads. Verify with a test that a `view` completes while another thread holds the store lock, and that a mutation still succeeds.

## 2. Make the file change and its record all-or-nothing

- [x] 2.1 Make `append` return a pending-record guard that commits on success and truncates the store file back to its previous length on drop, and order each mutating command to append the record before writing the memory file. Verify with tests: with the memory file unwritable, the mutation adds no record; with the store unwritable, the memory file's content is unchanged and no record is added.
- [x] 2.2 Add the regression test for the observed failure: many threads issuing `str_replace` on one file at once. Verify the store parses, its sequence numbers are contiguous from 1, no line is garbled, and the file's content equals the latest record's content.

## 3. Documentation

- [x] 3.1 Add a Development note in `README.md` on the version store's advisory lock and all-or-nothing writes (including the local-filesystem caveat). Verify the note matches the code.

## 4. Integration

- [x] 4.1 Add an end-to-end MCP test that issues two concurrent tool calls against the same memory file and verifies the store parses with one intact record per call and the file matching the latest record. Verify the test passes.

## Workflow follow-up

- Bump the crate patch version in `Cargo.toml` per AGENTS.md (a bug fix).
- Re-check `README.md` for user-facing changes before archiving.
- Archive the change.
