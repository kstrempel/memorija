# Design

## Context

The viewer has two independent data sources today (see `proposal.md` — Why):
the **Changes** screen is fed by the version store through
`inspect::scan_changes`, while the **Files** screen walks the memory root in
`web::file_entries`. `file_entries` already computes, per path, whether the
store has a record (`latest_version` / `last_changed` are `None` when it does
not), and `updates_json` already builds the file index for every SSE push — so
the unrecorded set is one map lookup away, not a second walk.

Constraints that shape the approach:

- The viewer is read-only (spec: `web-ui`, "Web subcommand starts a read-only
  viewer"); it may not write the store to make a file "known".
- The Content-Security-Policy and the `paths::resolve` sandbox must not widen.
- Timestamps are stored as `YYYY-MM-DDTHH:MM:SSZ` strings and compared
  lexicographically; there is no date library (`versions::format_utc` /
  `civil_from_days` are the only formatting tools).
- The CLI `changes` command shares `inspect::scan_changes` and must keep its
  meaning: the recorded log.

## Goals / Non-Goals

**Goals:**

- The Changes feed lists a memory file with no version record as a `new` entry
  dated from the filesystem, merged into the recorded feed by date.
- The Files screen shows a created date for every file.
- One payload shape serves the initial fetch and every SSE push, so the two
  screens cannot drift.
- No store write, no CSP change, no new dependency.

**Non-Goals:**

- Recording (adopting) unrecorded files into the store — that is a write path
  and a separate change.
- Changing the CLI `changes` output; it stays store-only.
- Detecting an in-place *content* edit to an unrecorded nested file faster than
  the existing poller does (see Risks).
- Any change to the version-record format or to `paths::resolve`.

## Decisions

**D1 — Synthesize `new` entries in the web layer, not in `scan_changes`.**
`inspect::scan_changes` stays the store-only scan the CLI uses; `src/web/mod.rs`
builds the feed by mapping recorded changes and appending filesystem-only ones.
*Alternative:* extend `scan_changes` with an "include unrecorded" flag — rejected,
it would change CLI semantics and couple the CLI to the filesystem.
*Alternative:* merge client-side from `/api/changes` + `/api/files` — rejected,
the initial `/api/changes` fetch carries no file list, so the two load paths
(initial fetch vs SSE push) would diverge.

**D2 — A web-local feed entry with an optional version.** `/api/changes` and the
SSE payload return entries shaped `{ recorded_at, path, cause, added, removed,
seq }` where `seq` is nullable: a recorded change carries its sequence, a `new`
entry carries `null` and `cause: "new"`, `added` = its line count, `removed` =
0. The client renders `v<seq>` for recorded rows and `—` for `new` rows, and
omits `version` from the Reader link for `new`. `inspect::ChangeRecord` is left
untouched so the CLI is unaffected. *Alternative:* make `ChangeRecord.seq` an
`Option` — rejected, it leaks the viewer's concern into the shared CLI type.

**D3 — Merge and order by the stored timestamp string.** Recorded changes and
synthesized `new` entries are concatenated and sorted by `recorded_at`
descending, then path, then seq — the existing tiebreak. A file can only be in
one set (once it has a record it is no longer `new`), so there is no duplicate
row. The client's timespan and path filters keep working unchanged because a
`new` entry carries a real `recorded_at` string.

**D4 — Created date: first record when recorded, filesystem otherwise.**
`FileEntry` gains `created: Option<String>`. For a recorded file it is the seq-1
record's `recorded_at`. For an unrecorded file it is `Metadata::created()`
formatted with `versions::format_utc`, falling back to `Metadata::modified()`
when the platform or filesystem reports no creation time (Linux without a
usable `statx` birth time). Both are computed from `symlink_metadata` so a
symlink is never followed; a non-regular file yields `created: None`, matching
`lines: None`. *Alternative:* always use `modified()` — rejected, it is the last
write, not the creation. *Alternative:* write a first-sighting record — rejected,
it breaks read-only.

**D5 — Files row shows one timestamp.** A file with recorded history shows the
time of its last recorded change (for a single version that is also its
creation); a file with no record shows its created time from the filesystem.
The value is a bare `YYYY-MM-DD HH:MM` stamp with no label. The version cell is
always rendered (empty when the file has no record) so the lines, version, and
date columns line up whether or not a version is shown. Pure presentation, no
payload consequence beyond D4.

**D6 — Reuse the existing poll and walk.** `updates_json` already walks the root
for the Files index; the Changes feed reuses that same result rather than
walking again. `MovementSignal` is unchanged: a created or removed file moves
the store pair or the root's top-level shape, which is what already drives the
SSE push.

## Risks / Trade-offs

- **Two sources can disagree** — the feed mixes store rows with filesystem
  rows, and `cause: "new"` is not a store value. → Mitigation: style the `new`
  row distinctly and keep the store as the recorded source of truth; the spec
  delta states the feed now has both kinds.
- **Creation time unavailable** — `Metadata::created()` errors on some
  platforms/filesystems. → Mitigation: fall back to `modified()`, covered by the
  "still shows a date" scenario.
- **Unrecorded content edits are not pushed promptly** — the poller watches the
  root's top-level shape, so editing a nested unrecorded file in place may not
  move a watched mtime. → Mitigation: accepted for now; if it matters, widen
  `root_signal` to a recursive newest-mtime walk at the cost of a larger poll.
- **Cost** — the Changes payload now depends on the file walk. → Mitigation:
  the walk already runs for every push for the Files index; the added work is
  one metadata call per file.

## Migration Plan

None. The change is read-only: no store or memory-file migration, and rollback
is reverting the commit. On archive, update the `README.md` web-viewer section
and bump the crate version.

## Open Questions

- Whether the Files row hides the created stamp when it equals the last-changed
  date, or always shows both. Cosmetic; safe to settle during implementation.
