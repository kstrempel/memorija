# Design

## Context

See proposal.md — Why. The Reader's client (`src/web/app.js`) fetches `GET /api/file?path=…[&version=…]` and renders the returned `html` into `.file-body`; the raw source text is read on the server (`src/web/mod.rs`, `api_file`) to produce that HTML and is then discarded. The viewer's feedback idiom for a failed fetch or stream is the shared inline notice (`showNotice`, design D10), and its CSP allows script from this origin only with no inline script or event handlers.

## Goals / Non-Goals

**Goals:**

- One action copies the exact raw markdown of the version on screen.
- Work for HEAD and any recorded version, over loopback and non-loopback binds.
- No new network dependency, no widened CSP, no change to the viewer's read-only posture.

**Non-Goals:**

- Copying rendered text, or any transform of the markdown (no HTML-to-text, no reformatting).
- Copying from the Changes or Files screens; the control lives in the Reader only.
- A server-side or native clipboard integration; the copy happens in the browser.

## Decisions

### D1 — `/api/file` returns the raw markdown beside the rendered HTML

Add a `markdown` field to the existing `FileResponse`, holding the same content the server just rendered. The Reader already makes this one request, so the raw source arrives with the HTML and cannot diverge from it; no second round trip and no race with a live update between the two reads.

Alternatives considered:

- A separate `GET /api/file/raw` returning `text/markdown`: a second request per copy, and the control would need its own fetch and error handling. Rejected.
- Reconstructing markdown from the rendered HTML: lossy (escaped HTML, diagram substitution, table normalisation). Rejected — the spec requires the exact source.
- Reading the file from the client via a blob/`fetch` of the same URL with an `Accept` header: more machinery for the same payload. Rejected.

The payload duplicates the content (`html` + `markdown`). Memory files are small text files; the duplication is accepted. `lines` and the sandbox checks already happen once for both fields.

### D2 — Clipboard write with a legacy fallback

Use `navigator.clipboard.writeText` when present, and fall back to a hidden textarea plus `document.execCommand("copy")` when the API is absent or its write is refused. `navigator.clipboard` requires a secure context: the default loopback bind (`127.0.0.1`/`localhost`) is a potentially trustworthy origin and qualifies, but `memorija web --host 0.0.0.0` opened over a LAN address does not, and older browsers lack the API. The fallback keeps the feature usable there; if both paths fail, the Reader reports it and leaves the page working. The write runs inside the click handler, so it keeps the user-gesture context both paths need, and neither path adds inline script.

Alternatives considered:

- `navigator.clipboard` only: silently broken on a non-loopback bind. Rejected.
- A copy button that selects the rendered text for the user to copy manually: more steps, and it copies rendered text rather than source. Rejected.

### D3 — The control sits in the Reader head row

Render a button, `Copy markdown`, in the Reader's top row (`.reader-head`) beside the line count, so it is present for HEAD and every recorded version and is not part of the horizontally scrolling version strip. It carries an accessible name and is a real `<button>` reachable by keyboard. When the Reader shows no content (no file selected, missing or unreadable file), no control is rendered.

### D4 — Feedback uses the viewer's existing idioms

A successful copy swaps the button's label to `Copied` for a short moment and restores it; a failed copy goes through the shared inline notice (`showNotice`) with a clear message. This adds no new UI surface and matches how the viewer already reports a failed fetch or a paused stream.

### D5 — The shown version's markdown is held on the reader state

`state.reader.data.markdown` holds the fetched source; the control copies that value, so the copy always matches the version on screen, including after the Reader offers a newer version without replacing the shown content.

## Risks / Trade-offs

- **Non-secure context or a refusing browser** → the fallback path, then a clear inline message; the content stays readable and the rest of the page keeps working.
- **Doubled response payload** → accepted for small text files; revisit only if memory files grow large.
- **A live update arrives between the fetch and the click** → the copy still holds the version on screen, which is what the spec requires; the newer version is offered, not swapped in.

## Migration Plan

Additive: a new response field and a new control. No stored data changes, no version bump beyond the project's normal release step at archive time. Rollback is removing the control and the field.
