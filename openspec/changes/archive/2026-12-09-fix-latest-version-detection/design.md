# Design

## Context

See `proposal.md` — Why. Two places turn a sorted feed into a "latest version",
and both read the first entry for a path:

- `src/web/mod.rs::sort_feed` orders the feed `recorded_at` descending, then path
  ascending, then **`seq` ascending**. `snapshot` then builds its `latest` map by
  keeping the first record it meets per path, and that value becomes
  `FileEntry.latest_version` — the Files screen's version cell and the value the
  client compares against when offering a newer version.
- `src/web/app.js` groups the Changes feed with `groupChangesByPath` and uses
  `group[0]` as the row's `latest`: its `seq` is the row's badge and its
  `readerAddress(..., latest.seq, ...)` is the row's link. `renderTimeline` marks
  `changes[0].seq` as current.

`recorded_at` is `YYYY-MM-DDTHH:MM:SSZ` — one-second resolution — and the memory
tool writes many versions per second (a real file: 94 records across 20 distinct
timestamps, one second holding `seq 74..87`). So the newest second is a tie
group, the ascending `seq` tie-break puts its *lowest* version first, and "first
per path" becomes `v74` for a file at `v87`.

`/api/file` is unaffected because it derives `latest_version` from the store read
(`versions::read(...).last()`), and the store file is append-ordered by seq.

Constraints: the viewer stays read-only and its CSP unchanged; no new dependency;
no change to the version store, the record format, the memory tool, or the CLI.

## Goals / Non-Goals

**Goals:**

- Every surface that reports a file's latest version reports its highest recorded
  version number.
- The feed is genuinely newest-first, including inside one second.
- The derivation is explicit, so a later ordering change cannot reintroduce the
  bug.

**Non-Goals:**

- Changing `recorded_at`'s resolution or the record format. Sub-second timestamps
  would be a store change and would not fix the ordering contract anyway.
- The Changes screen's timespan scoping of the timeline (design D5 of
  `group-changes-by-file`), which is separate behaviour and stays as it is.
- Sorting the timeline or the index client-side by version. One ordering rule,
  applied once, on the server.

## Decisions

**D1 — The tie-break breaks newest-version-first.** `sort_feed`'s last key becomes
`b.seq.cmp(&a.seq)`. `seq` is assigned per path in recording order, so inside a
second the highest `seq` is the newest record; the feed's "newest first" contract
then holds at every resolution. *Alternative considered:* leave the order and fix
only the consumers — rejected, because the timeline would still render a shared
second oldest-first, so the displayed order would keep contradicting the contract
the feed advertises.

**D2 — "Latest" becomes an explicit reduction, not a position.** `snapshot`
reduces each path's records to its highest `seq` for the `latest` map (its
`earliest` sibling already reduces to the lowest `seq`, so the pattern is
established), and the client takes the highest `seq` of the row's group for the
badge, the link and the row's time, and for the timeline's current marker, rather
than `group[0]` / `changes[0]`. *Alternative considered:* rely on D1 alone —
rejected: the bug exists precisely because "the first entry is the latest" is an
unstated assumption, and one ordering change would silently break it again.

The row's time follows the same record, so the badge, the link and the timestamp
all describe the file's latest version. The row's *order* in the feed still comes
from the group's first appearance (the newest change), so a file does not move
when its newest record changes.

**D3 — The client keeps taking the group's highest version, not the index's.**
The Changes row is rendered from the feed, and the feed is what the screen holds
for every filter, so the row derives its version from its own group. `state.files`
is not consulted; the two agree because both are reductions over the same records.

**D4 — No API, payload or store change.** The fix is one sort key, two reductions,
and the marker. `FeedEntry` and `FileEntry` keep their shapes, so the SSE payload
and both list endpoints are unchanged.

## Risks / Trade-offs

- [The displayed order inside a second flips from ascending to descending `seq`]
  → Intended: newest-first is what the feed and the timeline claim, and it is what
  makes the timeline's first row the current version.
- [A store whose `seq` and `recorded_at` disagree (a hand-edited JSONL, a restored
  file)] → The badge, link and time follow the highest `seq`; the row's position
  still follows `recorded_at`. Both are honest about the records; no special case.
- [Two files changing in the same second] → Unaffected: the secondary key is path,
  and the reduction is per path.
- [The client and the server could drift apart again] → Both now reduce to the
  highest `seq`, and a test asserts the same-second case through `/api/changes`,
  `/api/files` and the served `app.js`.

## Migration Plan

None. The change is read-only and touches no stored data, so rollback is reverting
the commit. On archive, note the invariant in the `README.md` Development section
and bump the crate version (patch — a bug fix).

## Open Questions

None.
