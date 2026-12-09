# Proposal

## Why

A memory file today has a path and a line count and nothing that says what it is *for*. The Files screen lists `projects/CatalogDBPoC/search-pipeline.md` with its size and version, and the reader must open it to learn its purpose; the model, on recall, gets the same path list and no sense of what each file holds. The one narrative the tool already records is *when* a file changed, never *what it is*.

A per-file description — one durable line, recorded with versions and changing rarely — closes that gap for both audiences: the human scanning the Files screen and the model deciding what to read. Because it is recorded per version, the viewer can also unfold a file's description history, showing how a file's purpose was redefined over time.

## What Changes

- Add an optional `description` field to the `memory` tool's input, honored by `create`, `str_replace`, and `insert`. When omitted, the recorded description is the file's current one, so a file keeps its description until it is changed.
- Add a `describe` command (path + description) that sets a file's description alone, recording a version whose content is unchanged. This is the backfill path for files that predate descriptions.
- Version records gain an optional `description`: the value in effect for that version. `history` entries carry it, and `view` of a directory annotates each file with it.
- `restore` restores the description along with the content of the target version.
- Descriptions are per path, like version history: a `rename` does not carry a file's description to the new path (documented limitation; same cutover as history identity).
- Web viewer: the Files screen shows each file's description as a muted second line, and its `▸` marker becomes a disclosure control that unfolds the file's description history (the versions where the description changed). The Reader shows the description under the path. The description history is fetched lazily so the all-files index stays cheap.
- `memorija list` shows each file's description.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `memory-tool`: `command` gains `describe`; `description` becomes an optional property; per-command validation covers `describe`; `view` directory listings and the tool description document descriptions.
- `memory-versions`: version records carry an optional `description`; a `describe` cause is added; `history` entries and `restore` include the description.
- `web-ui`: the Files screen shows descriptions and unfolds their history; the Reader shows the description; a lazily fetched description-history endpoint keeps the all-files index cheap.
- `cli-inspection`: `list` shows descriptions.

## Impact

- `src/args.rs` — new `Command::Describe`, `description` field on `MemoryArgs`, updated schema test and per-command validation.
- `src/ops.rs` — `describe` handler; description carried through `create`, `str_replace`, `insert`, `restore`; directory listing annotation.
- `src/versions.rs` — `description` on the record; `describe` cause.
- `src/web/mod.rs`, `src/web/app.js`, `src/web/app.css` — description in the Files entry, the unfold control and panel, the Reader header, the history endpoint.
- `src/inspect.rs` — `list` output.
- `README.md` (Usage/Features and Development) and `Cargo.toml` version bump, per the archive step.
- No new external dependencies; existing memory files and version records are read unchanged (a record with no `description` is simply a file with no description).
