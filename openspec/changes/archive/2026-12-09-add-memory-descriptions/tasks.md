# Tasks

## 1. Record model

- [x] 1.1 Add an optional `description` to the version record in `src/versions.rs`, read and written beside `cause`, and backward-compatible with records that lack it; verify with unit tests that an old record reads as no description and a new one round-trips through write and read
- [x] 1.2 Add the `describe` cause to the cause set and thread it through record writing; verify a record written with cause `describe` reports that cause when the timeline is read

## 2. Tool surface

- [x] 2.1 Add `Command::Describe` to the enum in `src/args.rs` and `description: Option<String>` to `MemoryArgs`; verify the enum test lists nine commands and the schema test accepts `description` as an optional property with `required` still `["command", "path"]`
- [x] 2.2 Add per-command validation so `describe` requires `description`, with an error naming the field; verify with a validation test mirroring the existing per-command cases
- [x] 2.3 Update the tool description text in `src/main.rs` to document `description` and `describe`; verify the description tests assert the new guidance and the existing recall/capture/layout guidance is unchanged

## 3. Command behavior

- [x] 3.1 Make `create`, `str_replace`, and `insert` write the passed `description` or inherit the previous version's; verify inheritance across an edit and an explicit override with unit tests
- [x] 3.2 Implement `describe`: append a version whose content is the file's current content and cause is `describe`, and error on a missing path; verify set-alone, re-describe, and describe of a file with no records
- [x] 3.3 Make `restore` set the content and description from the target record; verify a restore reverts the description and a restore-back is undoable
- [x] 3.4 Include each entry's description in `history` output; verify a timeline whose description changed shows the value per version and a description-only change appears as an entry
- [x] 3.5 Annotate `view` directory listings with each file's description when it has one; verify one listing with described and undescribed files, and that single-file `view` numbering is unchanged
- [x] 3.6 Confirm `rename` writes no record and carries no description; verify the new path reports no description while the old path's records remain

## 4. CLI

- [x] 4.1 Show each file's description in `memorija list` when it has one; verify a listing with described and undescribed files against a seeded root, and that `list` stays read-only

## 5. Web viewer

- [x] 5.1 Carry the latest description into the Files entry (`FileEntry`) from the records already scanned, leaving the rest of `/api/files` unchanged; verify the index payload has the latest description and no history
- [x] 5.2 Add `GET /api/descriptions?path=…` returning the versions where the description changed (version, date, cause, description), resolved through the same `paths::resolve` sandbox; verify unknown and escaping paths are refused and a described file returns its changes newest first
- [x] 5.3 Render the description as a muted second line on each Files row in the viewer's terminal style, with ellipsis; verify a described row and an undescribed row, and that the row's line count, version, and timestamp are unchanged
- [x] 5.4 Make the `▸` marker a disclosure button for files with description history, restructuring the row into a link plus a button so the path still opens the Reader; verify Enter/Space toggles it, the arrow-key row navigation reaches it, and a file with no history keeps a static marker
- [x] 5.5 Unfold the description panel lazily on first open, newest first with the current entry marked, and refresh an open panel when the description changes; verify against a seeded store and by asserting the fetch happens only on open
- [x] 5.6 Show the description under the path in the Reader header; verify a file with and a file without a description
- [x] 5.7 Verify the viewer stays read-only and the CSP is unchanged: no memory file or record is written by any description view, and the served policy matches the existing one

## 6. Integration checks

- [x] 6.1 Add an end-to-end test through `serve`/`ops::run`: create with a description, edit inheriting it, describe to change it alone, history showing both, restore reverting it, and a directory view listing it; verify the whole sequence in one test
- [x] 6.2 Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test`, and `cargo build` and confirm all pass clean

## Workflow follow-up

- On archive, update `README.md` (Usage/Features and Development) and bump the crate version in `Cargo.toml`, per AGENTS.md.
- Archive the change after review, then verify the archived result.
