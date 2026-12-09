# Proposal

## Why

A memory file with a long history and a long description makes the Reader's file
bar unreadable. On an 87-version file the bar shows only the last handful of
chips — `v77 … v87 HEAD` — with the earlier versions off-screen behind a
sideways scroll that gives no hint they exist, and the description is cut off
mid-sentence with an ellipsis. The two share one cause: the bar is a single fixed
row, so the identity (path and description) and the version strip compete for the
same horizontal space, and both lose.

## What Changes

- Stack the file bar into two rows: the identity line (`:: path`) with the
  description wrapping in full beneath it, and the version navigation on a row of
  its own with the bar's whole width.
- Show a file's first versions, its latest versions, and the version on screen as
  chips; collapse the rest into a single control that offers every recorded
  version. A long history never needs sideways scrolling, and nothing is
  unreachable.
- Show the shown file's description in full, wrapping rather than ending in an
  ellipsis.
- Keep every version addressable: the control's entries are real links to the
  same Reader addresses, so a version stays linkable, bookmarkable and
  middle-clickable.
- No change to the version store, the API payloads, or the memory tool; the
  elision is computed from the history the Reader already holds.

## Capabilities

### New Capabilities

None. The change refines the existing viewer's Reader.

### Modified Capabilities

- `web-ui`: the Reader's version navigation gains a requirement that a long
  history stays reachable without horizontal scrolling (the ends and the shown
  version visible, every version offered by a control), and the description
  requirement changes from "shown under its path" to "shown in full".

## Impact

- `src/web/app.js` — `renderFileBar` computes the elision from `data.history`,
  renders the visible chips and the collapse control, and drops the strip's
  auto-scroll.
- `src/web/app.css` — `.file-bar` becomes a two-row column; the description wraps
  instead of ellipsising; `.versions` wraps instead of scrolling sideways.
- `src/web/mod.rs` tests — assertions on the served `app.js` and `app.css` for the
  elision and the wrapping, and that no strip auto-scroll remains.
- `README.md` — the web-viewer section's Reader description mentions the version
  navigation for long histories.
