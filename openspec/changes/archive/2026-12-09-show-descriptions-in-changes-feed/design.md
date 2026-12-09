# Design

## Context

See `proposal.md` — Why. The viewer's Changes feed is built in
`src/web/mod.rs::snapshot`, which already walks the version store once and, from
that same scan, gathers per-path `description` and `description_changes` for the
Files index (`add-memory-descriptions`). `inspect::ChangeRecord` also carries
each version's own `description` (the value in effect at that version), but
`snapshot` drops it when mapping records into `FeedEntry`; only the Files index
keeps a description.

Constraints that shape the approach:

- The viewer is read-only (spec: `web-ui`, "Web subcommand starts a read-only
  viewer"); showing a description may not write the store.
- The Files screen's muted `.desc` line is the established treatment for a
  description under a path (spec: `web-ui`, "Files screen shows per-file
  metadata"); the feed should read the same.
- One payload shape serves the initial `GET /api/changes` fetch and every SSE
  push, so the feed and the Files index cannot drift.

## Goals / Non-Goals

**Goals:**

- Each change row shows the file's description under its path, muted, when the
  file has one.
- The description is the file's **current** one — the same value the Files
  screen shows — so the two surfaces agree (chosen in review).
- No store write, no CSP change, no new dependency, no change to the memory
  tool, the version store, or the CLI.

**Non-Goals:**

- The description in effect at the change's own version. The feed row links to a
  specific version and the record carries that version's description, but the
  row shows the file's current description instead (see D1).
- Filtering the feed by description; the Changes filter stays path-only.
- Any description control (history disclosure, copy) on the feed — those stay on
  the Files screen and the Reader.

## Decisions

**D1 — Show the file's current description, from the value already gathered for
the Files index.** `snapshot` already computes, per path, the description in
effect at the latest version (`descriptions` map). `FeedEntry` gains
`description: Option<String>`, populated from that map for recorded rows. Every
row for a file therefore shows the same, current description — matching the
Files screen. *Alternative (rejected in review):* use each record's own
`description`, so a row for an older version shows the older description.
Rejected for consistency with the Files screen, which is what the request asked
for; the per-version value remains available if a later change wants it.

**D2 — A `new` entry shows no description.** A `new` entry is a memory file the
store has no record of; descriptions are carried only by version records, so
such a file cannot have one. `snapshot` already emits `description: null` for
paths with no records, so the `new` branch needs no special case.

**D3 — Render as a muted second line under the path, reusing the Files
treatment.** `changeRow` in `src/web/app.js` appends the description only when
present, and `app.css` gives `.row.change-row .file .desc` the same muted,
ellipsised styling as `.row.file-row .file .desc`. The row's existing grid
(`time | path | meta`) is unchanged; the description sits inside the path cell.
A row with no description renders exactly as today, with no empty line.

## Risks / Trade-offs

- [A change row can show a description newer than the version it opens] →
  Accepted: the description labels the *file*, not the edit, matching the Files
  screen; the version is still shown explicitly in the row's meta.
- [Long descriptions crowd the path column on narrow screens] → Mitigation:
  single line with ellipsis, the same treatment as the Files screen.
- [The feed payload grows by one string per row] → Negligible; the description
  is already read for the Files index in the same scan.

## Migration Plan

None. The change is read-only and additive: no store or memory-file migration,
and rollback is reverting the commit. On archive, update the `README.md`
web-viewer section and bump the crate version.

## Open Questions

None.
