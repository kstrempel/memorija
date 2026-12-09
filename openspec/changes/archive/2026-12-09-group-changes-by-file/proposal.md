# Proposal

## Why

The Changes feed shows one row per change, so a file edited a few times in a
session fills the screen and hides every other file's activity. At the same
time, the little disclosure triangle left of each row means two different
things: on Changes it is decorative, on Files it unfolds a file's
description-history panel. Grouping the feed by file — and giving the triangle
one meaning on both screens: the file's version timeline — declutters the feed
and unifies the detail view behind a single control.

## What Changes

- **Changes screen groups by file.** One row per memory file, ordered by its
  most recent change, newest first, instead of one row per change grouped by
  day. Each row shows the file's current description, its change count, its
  latest version, and its last-change time. Day headings are removed; each row
  already carries its own time.
- **The disclosure triangle unfolds the file's version timeline on both
  screens.** Version, time, cause, `+N -M`, and the description when that
  version changed it; the latest version is marked current. The control is a
  real keyboard-operable button, and it never prevents the path from opening
  the Reader. A file with a single version keeps a static marker.
- **The Files screen's triangle now unfolds that same timeline**, replacing the
  description-history-only panel; a file's description changes appear as rows
  within the timeline.
- **The per-file timeline is derived client-side** from the changes feed the
  viewer already pushes to every screen; the feed entry gains the per-version
  description and a description-changed flag (both already computed by the
  scan).
- **Removed:** the `GET /api/descriptions` endpoint, the lazy
  description-history fetch, and the `description_changes` file-index field.
- No change to the memory tool, the version store, the CLI, or the viewer's
  read-only and sandbox guarantees.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `web-ui`: the Changes screen groups changes by file instead of by day; the
  disclosure triangle unfolds a file's version timeline on both the Changes and
  Files screens; the description-history endpoint and its lazy fetch are
  removed.

## Impact

- `src/web/mod.rs`: `FeedEntry` gains the per-version description and the
  description-changed flag, populated from the scan; `FileEntry` drops
  `description_changes`; `DescriptionsResponse`, `description_history`, and the
  `api_descriptions` handler are removed.
- `src/web/app.js`: the Changes feed groups by file; one timeline renderer
  serves both screens; the disclosure condition and the keyboard row cursor
  move to group rows.
- `src/web/app.css`: group-row and timeline styles replace the change-row and
  description-history styles.
- `openspec/specs/web-ui/spec.md`: the changes-feed, description-history, and
  related requirements are updated on archive.
- No API is added; one endpoint is removed. Existing web-viewer tests that
  assert the feed or description-history shape are updated.
