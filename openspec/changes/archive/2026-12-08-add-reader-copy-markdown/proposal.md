# Proposal

## Why

The Reader shows a memory file as rendered HTML, but the raw markdown — the form an agent or a person actually edits — can only be obtained outside the viewer (the `show --raw` CLI command, or reading the file from disk). When the viewer is the only surface open, copying the markdown of the file (or of a past version) into another tool means retyping or leaving the viewer. A copy control in the Reader closes that gap.

## What Changes

- Add a copy control to the Reader that copies the shown file's raw markdown to the system clipboard in one action.
- Copy exactly the content the Reader is showing: the file's current content for HEAD, or the selected recorded version's recorded content for a past version.
- Give visible feedback that the copy succeeded, and a clear message when the browser refuses or does not support clipboard access, without breaking the screen.
- Serve the raw markdown to the page so the copy is byte-for-byte the source, not text reconstructed from the rendered HTML.
- Keep the viewer read-only and its Content-Security-Policy unchanged: a clipboard write touches no memory file or version record and adds no script source.

## Capabilities

### New Capabilities

None. The copy control is a new behavior of the existing viewer.

### Modified Capabilities

- `web-ui`: the Reader gains a requirement to offer copying the shown content's raw markdown, including the success and failure behavior and the guarantee that the copy is the exact source and that the viewer stays read-only.

## Impact

- `src/web/app.js` — the Reader renderer gains the copy control and its feedback; it keeps the raw markdown of the shown content alongside the rendered HTML.
- `src/web/mod.rs` — `GET /api/file` exposes the raw markdown of the shown content (or a sibling endpoint serves it), reusing the same read that already produces the rendered HTML.
- `src/web/index.html` / `src/web/app.css` — the control's markup hook and styling in both appearances.
- `src/web/mod.rs` tests — coverage for the exposed markdown matching the source and for the past-version case.
- `README.md` — the Web viewer feature note mentions the Reader's copy control.
