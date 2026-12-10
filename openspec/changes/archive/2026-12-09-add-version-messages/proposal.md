# Proposal

## Why

The web viewer's version timeline (and `history` / `versions` / `changes` output) shows a change's cause (`create`, `str_replace`, …), its `+N -M` size, and the file's description — but nothing about *what that particular change did or why*. A row like `v12 · str_replace · +1 -1` is a verb and a size; it cannot tell the user that the appended line logged a favicon fix. The model already writes a per-file `description` ("what the file is"), which is sticky and inherited; the missing axis is a per-change note ("what this change did"), the commit-message the user asked for.

## What Changes

- Version records gain an optional `message`: a short, single-line note describing what the change did. Unlike `description`, a message is per-change and never inherited from the previous version.
- `create`, `str_replace`, `insert`, and `restore` **require** a `message` argument. A call that omits it is rejected as a recoverable error naming the missing field. **BREAKING** for any caller that does not send `message`.
- `describe` does not take a message: its `description` already says what the change is.
- `delete` and `rename` are unchanged and record no version; tracking them is out of scope for this change.
- The `memory` tool description documents the new field and what a good message is.
- The per-file timeline surfaces each change's message: in the web viewer's timeline rows and version-chip tooltips, in `memorija versions`, and in `memorija changes`.
- Records written before this change read as having no message; their rows keep today's cause + size fallback.

## Capabilities

### New Capabilities

<!-- None: the behavior extends capabilities the project already has. -->

### Modified Capabilities

- `memory-tool`: the `memory` tool's schema declares `message` as an optional property, and per-command validation requires it for `create`, `str_replace`, `insert`, and `restore`; the tool description explains the field and what a message should say.
- `memory-versions`: each version record carries an optional `message`, set by the mutation that wrote it and never inherited; the `history` timeline shows each entry's message.
- `web-ui`: a file's timeline rows and version-chip tooltips show each change's message.
- `cli-inspection`: the `versions` table and the `changes` log show each change's message.

## Impact

- `src/args.rs` — add `message` to `MemoryArgs` and the tool input schema.
- `src/ops.rs` — require `message` on `create` / `str_replace` / `insert` / `restore`; thread it into the appended record.
- `src/versions.rs` — `Record` gains `message: Option<String>` (serde default, JSONL stays append-only and backward-compatible).
- `src/inspect.rs` — `ChangeRecord` gains `message`; `versions` and `changes` text output gain a column.
- `src/web/app.js` — timeline fifth column and `versionTitle` tooltip.
- `src/main.rs` — the tool description gains a messages paragraph.
- `README.md` and the crate version bump land at archive, per project convention.
- Existing version stores need no migration; older records read as having no message.
