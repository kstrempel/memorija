# Proposal

## Why

Three small frictions in the web viewer: the header carries a **Reader** tab
that only ever shows an empty "pick a file" screen, because the Reader is a
detail view reached from a change or a file — a top-level link to it promises
something it cannot deliver. The Files screen opens with an implementation-flavoured
line ("Every memory file in your memory directory, whether or not it has recorded
changes.") that talks about the store rather than about the reader's files. And
the viewer has only two keyboard shortcuts (`/` to filter, `Escape` to release),
so moving between screens or acting on the shown content means reaching for the
mouse.

## What Changes

- **The header drops the Reader tab.** Changes and Files stay as the two
  navigable screens; the Reader keeps its own address and is opened from a change
  or file entry as before. No Reader entry is marked current — the Reader shows
  its own back link instead.
- **The Files screen introduces the index in plain language.** The intro line
  becomes "Every file in your memory." and the empty state stops repeating the
  "memory directory / recorded changes" phrasing.
- **The viewer gains keyboard shortcuts**, ignored while an editable element has
  focus or a modifier is held:
  - `1` / `2` — switch to Changes / Files
  - `s` — open the settings dialog
  - `?` — open a keyboard-shortcuts help overlay
  - Arrow Down / Arrow Up — move through the rows of the current list screen, and out of the path filter
  - Arrow Right — open the focused row
  - Arrow Left — return from the Reader to the list it was opened from
  - `c` — on the Reader, copy the shown version's markdown
- **The Reader returns with the cursor kept.** Arrow Left, or the Reader's back
  link, returns to the list the file was opened from — with its filter — and
  puts the row cursor back on the same file.
- **A help overlay lists every shortcut**, opened with `?` or a visible control
  in the header, and dismissed like the settings dialog.
- **The viewer stays read-only.** Shortcuts and the overlay only move focus,
  navigate, or reuse the existing copy control; no memory file or version record
  is touched and the Content-Security-Policy is unchanged.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `web-ui`: the shared navigation offers Changes and Files only (no Reader
  entry); the Files screen introduces the index in plain language; and the viewer
  provides a documented set of keyboard shortcuts with a help overlay and a
  Reader copy shortcut, all while staying read-only.

## Impact

- `src/web/index.html` — remove the Reader nav link; add the shortcuts help
  overlay dialog and its header control.
- `src/web/app.js` — extend the global key handler with the new shortcuts, the
  `g`-prefix sequence, the row cursor, and the help-overlay open/close.
- `src/web/app.css` — styles for the help overlay and any shortcut hint.
- `README.md` — web-viewer section: drop the Reader tab from the described
  navigation, note the new shortcuts, updated on archive.
- No server, store, or CSP change.
