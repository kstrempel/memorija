# Design

## Context

See `proposal.md` — Why. Three facts shape the approach:

- The viewer pushes the **same** payload to every screen. `updates_json` (the SSE
  event and the `GET /api/events` body) is `{changes, files}` for the whole
  store, and `applyPush` in `src/web/app.js` assigns both to `state.changes` and
  `state.files` on whichever screen is open. So the all-time change feed is
  already in the browser everywhere.
- `inspect::scan_changes` already yields, per record, the **per-version**
  description and a `description_changed` flag. `snapshot` in `src/web/mod.rs`
  keeps only the file's *current* description on `FeedEntry` and drops both.
- The Files screen's disclosure is the only consumer of
  `GET /api/descriptions`, fetched lazily and cached in `state.historyData`.

Constraints: the viewer stays read-only and its CSP unchanged (spec: `web-ui`,
"Web subcommand starts a read-only viewer"); no new dependency; no change to the
memory tool, the version store, or the CLI.

## Goals / Non-Goals

**Goals:**

- Group the Changes feed by file and unfold a file's timeline from one
  keyboard-operable disclosure, identical in meaning on both screens.
- Derive the timeline from data the client already holds, so no per-file
  history request exists.
- Keep the all-files index free of per-file change history.

**Non-Goals:**

- Server-side grouping or a new endpoint for the timeline.
- Changing the Reader's version strip or the CLI `history`.
- Preserving day headings in the Changes feed.

## Decisions

**D1 — Group client-side, over the feed already held.** The Changes screen
groups `state.changes` by path; the Files screen reads the same array filtered
by path. No server change to the feed's shape beyond D2. *Alternative:* group in
`snapshot` and emit a `ChangeGroup` per file — rejected: it would restructure the
payload the timeline still needs per change, for no gain, and the client already
has the data.

**D2 — `FeedEntry` gains the per-version description and the changed flag.**
`snapshot` sets `version_description` from the record's own `description` and
`description_changed` from the scan, keeping the existing `description` (the
file's current one) for the collapsed row. Both values already exist in
`ChangeRecord`; the change is to stop dropping them.

**D3 — One timeline renderer, no per-file fetch.** A file's timeline is
`state.changes.filter(path)` rendered newest first: version, time, cause,
`+N -M`, and the description when that row changed it, the latest marked
current. `GET /api/descriptions`, `DescriptionsResponse`, `description_history`,
`api_descriptions`, and `FileEntry.description_changes` are removed, along with
the client's lazy `loadHistory`/`state.historyData` machinery.

**D4 — The disclosure appears whenever a file has a recorded version.**
`latest_version` already *is* the version count (seq is per-path, 1-based,
never removed), so `description_changes` is not replaced by a new field — the
condition becomes `latest_version !== null`. A single-version file therefore
unfolds its one change, whose cause and size the collapsed row does not show; a
`new` entry, which has no record, keeps the static marker. *Alternative:*
require two or more versions so a lone row never repeats the collapsed one —
rejected as surprising, since the control looked broken on a file that plainly
had a version.

**D5 — Scope of the unfold.** On the Changes screen the timeline is the file's
changes within the selected timespan; on the Files screen there is no timespan,
so it unfolds every version. The Reader remains the place for the unfiltered
full history. *Alternative:* always unfold the full timeline on both screens —
rejected as surprising when a 24-hour filter is active and a file's older
history appears in a view narrowed to the last day.

**D6 — The disclosure becomes a real button; the row becomes a wrapper.** The
Changes row is today a single `<a>` whose triangle is a CSS `::before`; it
becomes the Files screen's shape — a wrapper holding a `<button class="twisty">`
sibling to the row link — so the triangle is focusable and the path still opens
the Reader.

**D7 — The keyboard cursor and the new-changes affordance count group rows.**
`moveRowCursor` and `feedKey`/`newChangesSince` operate on the top-level rows
(groups on Changes, files on Files), matching the Files screen today; unfolded
timeline rows are reached by unfolding, not by the row cursor.

**D8 — A push re-derives unfolded timelines.** Because the timeline is derived
from `state.changes`, `applyPush` re-renders unfolded timelines from the fresh
feed instead of invalidating a cached fetch; an unfolded timeline therefore
stays current for free.

**D9 — The collapsed row shows no change count.** The row shows the file's
latest version; when a file's changes all fall in the timespan that number
equals its count, so a separate "N changes" readout mostly repeated the version
(chosen in review). *Trade-off:* with a timespan filter active, the count of the
file's changes within the window is no longer shown — the version is the newest
change in the window, and unfolding lists them.

**D10 — Space toggles the selected row's timeline.** The row cursor already
focuses row links, where Enter opens the Reader; Space is the natural complement
for the disclosure and matches the ARIA convention (Enter/Space toggle). The
keydown handler intercepts Space only when a row link is focused and the row has
an active disclosure, so Space keeps its page-scroll default everywhere else and
typing in the path filter is untouched.

## Risks / Trade-offs

- [Changes and Files converge: both are one row per file unfolding the same
  timeline] → Accepted; they differ in sort (recency vs path) and metadata
  (Files adds line counts), and the proposal's motivation is exactly that
  convergence of the disclosure's meaning.
- [The Files screen needs the feed loaded to unfold a timeline] → The SSE
  connection delivers `{changes, files}` on connect to every screen, so the feed
  is present within a second of load; a disclosure clicked before then simply
  shows the timeline once the feed arrives.
- [A heavily edited file unfolds a long timeline] → The unfold is explicit and
  newest first, so the recent work is visible first.
- [Removing `GET /api/descriptions`] → It is internal to the viewer; no external
  consumer or bookmark depends on it.

## Migration Plan

None. The change is read-only and additive on disk: no store or memory-file
migration, and rollback is reverting the commit. On archive, update the
`README.md` web-viewer section and bump the crate version (per `AGENTS.md`).

## Open Questions

None.
