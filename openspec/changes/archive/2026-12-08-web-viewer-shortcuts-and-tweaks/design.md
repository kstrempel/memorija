# Design

## Context

See `proposal.md` — Why. The viewer is one embedded document
(`src/web/index.html`), one stylesheet (`app.css`), a preference bootstrap
(`prefs.js`), and one client script (`app.js`) that holds the router, the screen
renderers, and today's only global key handling — a single `keydown` listener
that implements `/` (focus the list filter) and Escape (release it). The header
is a `<nav class="screens">` of three links plus a settings gear; the settings
dialog is a native `<dialog>` opened with `showModal()`, which is where
modality, the focus trap, Escape, and the backdrop already come from.

Constraints that shape the approach:

- The viewer is read-only and offline-capable; the Content-Security-Policy
  forbids inline script and third-party origins (spec: `web-ui`, "Diagram
  content cannot run code or reach the network"). Shortcuts may not widen it.
- There is no front-end build step, so every shortcut and the overlay are plain
  code in the embedded assets.
- The Reader is a detail view, not a peer of Changes and Files: it is always
  opened from a row or a legacy `/?path=` address, and it carries its own back
  link to its origin.

## Goals / Non-Goals

**Goals:**

- One navigation model: Changes and Files are the only navigable screens; the
  Reader keeps its address and its back link, with no nav entry.
- A small, predictable shortcut set with one guard rule (editable focus and
  Control/Alt/Meta suppress every shortcut) and one discoverable help overlay.
- Reuse the existing copy control and the native dialog rather than new
  machinery.
- No server, store, or CSP change; the viewer stays read-only.

**Non-Goals:**

- Removing the Reader screen or changing its address, version strip, or copy
  control.
- A command palette, configurable keybindings, or shortcuts on the Reader for
  anything other than `c` (copy).
- Mouse or touch affordances beyond the one header control that opens the help.

## Decisions

**D1 — Drop the Reader link, keep the Reader screen.** Remove the
`data-screen="file"` anchor from the header; `markNav("file")` then simply
clears both remaining entries, which is exactly the intended "no nav entry is
current on the Reader" behavior, so no router change is needed.
*Alternative:* keep a disabled Reader entry — rejected, it still reads as a
destination. *Alternative:* delete the Reader screen and render files inline —
rejected, far larger and not what was asked.

**D2 — One keydown dispatcher, extending the existing listener.** The current
`/`/Escape handler grows into a single dispatcher: Escape first (release filter
/ let a dialog's native Escape close it), then the shortcut keys. The guard is
shared with `/`: if the event target is inside `input, textarea, select,
[contenteditable]`, or Control/Alt/Meta is held, nothing fires. The one
exception is the path filter's Arrow Down/Arrow Up, which leave the field and
move the row cursor — a single-line search box has no vertical cursor movement
to lose. Shift is deliberately *not* a blocker, because `?` is Shift+/ on most
layouts; keys are matched on `event.key`, so `?` and `/` are distinct values
and the existing `/` handler is unaffected.

**D3 — Screen navigation is `1`/`2` only.** `1` → `/changes`, `2` → `/files`,
via the existing `navigate()`. A two-key `g` prefix (`g c`/`g f`) was considered
and dropped: it added a hidden mode and a second keystroke for a screen the
number keys already reach directly. *Alternative:* keep the `g` prefix for vim
users — rejected, the ambiguity and the swallowed keystroke are not worth a
duplicate binding.

**D4 — Row cursor on the arrow keys reuses focus, not a custom selection.** On
Changes and Files the rows are real `<a class="row">` links, so the "cursor" is
just DOM focus: Arrow Down / Arrow Up collect the current screen's
`.rows a.row`, move to the next/previous index (first/last when nothing is
focused), call `focus()` and `scrollIntoView({ block: "nearest" })`. Enter
follows the link natively; no new selection state, ARIA, or tabindex is
introduced. The handler swallows the arrow only when focus actually moves — at
either end of the list, and on the Reader (which has no rows), the arrow keeps
its normal page scroll. With the path filter focused, the input is not a row, so
the same call drops to the first or last row and focus leaves the field. Arrow
Right opens the focused row through the same path a click takes (recording the
origin first), so the Reader can return to it. *Alternative:* `j`/`k` — dropped
at the user's request
as unintuitive. *Alternative:* a roving `aria-activedescendant` listbox —
rejected, it re-implements what focus already gives.

**D5 — `c` reuses `copyShownMarkdown`.** The shortcut calls the existing copy
path with the Reader's `.copy-markdown` button when present (so the label still
flips to "Copied") and a null-safe button otherwise; the guard on
`state.reader.data.markdown` already covers "no content". Only the copy
function's button handling is made null-tolerant — the clipboard logic and the
failure notice are unchanged. *Alternative:* a second copy routine — rejected,
it would drift from the button's behavior.

**D6 — Help overlay is a second native `<dialog>`.** `index.html` gains a
`#shortcuts` dialog mirroring the settings dialog (a `<dl>` of key → action),
opened with `showModal()` from `?` or from a header control, and closed by its
close control, Escape, or a backdrop click, returning focus to the opener. The
overlay's contents are static markup, so no script builds them. *Alternative:*
a custom panel with manual focus trapping — rejected, the platform already does
it for `<dialog>`.

**D7 — One header control opens the help.** A `?` button sits beside the
settings gear (`aria-label="Keyboard shortcuts"`), so the overlay is
discoverable without knowing the key; the existing `[press / to filter]` hint
stays as is. *Alternative:* rely on the `?` key alone — rejected, undiscoverable.

**D8 — Files intro and empty state are literal copy.** Change the string in
`renderFiles` to "Every file in your memory." and the empty-state sentence in
`renderFilesList` to plain wording; nothing else in the payload or the DOM
changes.

**D9 — Everything stays inside the CSP.** The overlay and shortcuts add no
inline script, no new asset, and no third-party origin; `script-src` stays
`'self'` and `style-src` keeps its single Mermaid-only `'unsafe-inline'`.

**D10 — The Reader remembers its origin, and Arrow Left returns there.** Opening
a row records the list address (`pathname + search`, so the filter survives) and
the row's own `href` on the reader state; leaving the Reader drops them. Arrow
Left and the back link navigate to that address and set a one-shot
`pendingRowFocus`, which the list renderer consumes once its rows exist by
matching the stored `href` — so the cursor lands back on the same row, and a
live push that renders an empty list first cannot steal or drop it. Opened
directly (no row), the back link falls back to the origin named by `from`.
*Alternative:* `history.back()` — rejected, it leaves the app when the Reader was
reached by a direct address, and it cannot set the row focus. *Alternative:* a
custom scroll/selection model — rejected, DOM focus already gives it.

## Risks / Trade-offs

- **`?` needs Shift, which the guard ignores** — a layout that produces `?`
  differently could differ. → Mitigation: match on `event.key === "?"`, which is
  layout-resolved; the `/` filter keeps matching only `"/"`.
- **Single-letter shortcuts can clash with browser or extension keys** — `c`,
  `s`, `1`, `2`. → Mitigation: they only fire outside editable fields and
  without Control/Alt/Meta, and each maps to a low-risk viewer action.
- **Programmatic row focus may not show the focus ring** after a mouse
  interaction, since the stylesheet styles `:focus-visible`. → Mitigation:
  accepted for now; if it reads poorly, add a `.row:focus` rule in the same
  change.
- **Arrow-key scope** — only the two list screens. → Mitigation: documented in
  the overlay; the Reader keeps `c` and its version strip, and its arrows scroll
  as usual.
- **The returned-to row can be gone** — a live change can push the row out of
  the feed's timespan, or the file can be deleted, between opening it and coming
  back. → Mitigation: the pending focus finds no matching row and the list is
  shown without a cursor; no error.

## Migration Plan

None. The change is read-only and client-side: no store or memory-file
migration, and rollback is reverting the commit. On archive, update the
`README.md` web-viewer section (navigation, shortcuts) and bump the crate
version — minor, since this adds features.
