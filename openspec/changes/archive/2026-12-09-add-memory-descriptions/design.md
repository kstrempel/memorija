# Design

## Context

Memorija is a single-crate Rust MCP server: one dispatch (`ops::run`) over plain files under `~/.memorija/memories`, with a JSONL version store beside the root (`~/.memorija/versions/`) and a read-only web viewer that polls that store. See proposal.md — Why.

The relevant existing decision is `add-memory-versioning`: records are `{ path, seq, content, cause, recorded_at }`, appended on content changes, storage-neutral, and **per path** — a rename starts a fresh history. This change extends that record additively.

## Goals / Non-Goals

**Goals:**
- One durable, human- and model-readable line per file saying what it is.
- Description history for free, derived from records already read.
- No change to how memory files are stored on disk; no description in file content.

**Non-Goals:**
- An agent-authored per-version change note ("what this edit did"). The record already carries `cause` and a derived `+N -M`; a prose note is deferred.
- Description identity across renames (same cutover point as history identity).
- Any change to the Changes feed shape.

## Decisions

### `description` is a field on the version record, not a second store

A record becomes `{ path, seq, content, cause, recorded_at, description? }`. The description is the value in effect for that version.

- Why not a separate description log: the repo has one structured store the viewer already polls, keys, and sandboxes; a second store would need the same treatment and would have to be joined back to versions anyway to say "this description came with v3". On the record, the join is free and the history is a filter over records already read.
- Cost: a `describe` records a version, so it appears in the version strip and the Changes feed as a `describe` entry with `+0 -0`. Descriptions change a handful of times per file, so this is a couple of lines, not noise.
- Alternatives rejected: frontmatter in the file (a description edit becomes a content edit, pollutes diffs and line counts, and old values are unversioned); a separate store (machinery above).

### A mutation inherits the description it does not set

`create`, `str_replace`, `insert` write the passed `description` when given, else copy the previous version's description, so a file's description is "in effect" until explicitly changed and never silently blanks on an ordinary edit.

### `describe` sets the description alone

`describe` (path + description) appends a version whose `content` is the file's current content and whose `cause` is `describe`. It is the only new command and the only record written without a content change besides restore-onto-itself. It is required to backfill files that predate descriptions, and it works on a file with no records (a file created out-of-band).

### `restore` restores the description with the content

Restoring to version N sets the file's content **and** description to record N's values, recording a new version with cause `restore`. A restore is "go back to that state", so reverting the purpose line with the content is the consistent reading.

### Descriptions are per path, like history

A `rename` does not carry a description (nor history) to the new path; the old path's records remain. This keeps `rename` writing no record, matching the existing `add-memory-versioning` decision, and defers identity-across-paths to the same "dreaming" cutover. Alternative considered: append a `rename` version at the destination carrying the current content and description — rejected here for the larger semantics change and the awkward case of directory renames (one record per moved file). Flagged as the escape hatch if review prefers it.

### The Files screen unfolds descriptions; the index stays cheap

The collapsed row shows the latest description as a muted second line (chosen in review). The `▸` marker becomes a real disclosure button — today it is decorative CSS (`.row::before`), and the whole row is one `<a>`, so the row becomes a container: the twisty button on the left, the link on the path. Clicking the twisty unfolds a panel listing the versions where the description changed (`vN · date · cause · description`, newest first, current marked); clicking the path still opens the Reader.

The panel is fetched lazily on first unfold (`GET /api/descriptions?path=…`), not added to `/api/files`, which is the hot path pushed over SSE every second. An open panel refreshes when its description changes, reusing the existing movement signal.

## Risks / Trade-offs

- [`describe` and description-only edits appear in the version strip and Changes feed] → Accepted; labelled by cause `describe` with `+0 -0`. Descriptions change rarely.
- [Descriptions lost on rename] → Consistent with history's per-path rule; documented as a scenario. Revisit with the identity model.
- [Inheritance bloats each record with a repeated description] → Negligible; records already hold full content.
- [The row's structure changes from one `<a>` to a link + a button] → Small accessibility/keyboard work; the viewer's arrow-key row navigation must include the twisty.

## Migration Plan

No data migration: the field is additive and optional. A record without `description` reads as "no description"; existing `history`, `restore`, the viewer, and the CLI behave as before until a description is set. Rollback removes the field and the `describe` command, leaving memory files and records readable.

## Open Questions

- Whether `describe` versions should be hidden from the Reader's content version strip (shown only in the description panel) or shown there as today's `+0 -0` entries. First cut: show them, labelled.
- Exact second-line truncation on the Files screen (single line with ellipsis vs. wrapping to two).
