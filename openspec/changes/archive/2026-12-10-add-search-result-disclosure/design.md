# Design

## Context

See proposal.md — Why. The Search screen (`renderSearch` / `searchEntry` in `src/web/app.js`) renders one row per hit with a *static* twisty marker, so it is the only list whose rows cannot unfold. The Changes and Files screens already share a disclosure pattern: a `button.twisty` sibling of the row inside `.row-wrap`, a hidden `.timeline` panel, open state in `state.openTimeline[path]`, and `toggleFocusedRow()` clicking the focused row's twisty on Space.

`/api/search` (`api_search` in `src/web/mod.rs`) returns each hit's `path`, `score`, `start_line`, `end_line`, and a 320-character `excerpt`. The excerpt comes from `search::excerpt_of`, which reads the file and calls `truncate_chars(text, EXCERPT_CHARS)`. The full matching chunk is therefore already read but discarded. `search::Hit` is shared by the CLI (`ops.rs`, `inspect.rs`), which prints the excerpt.

The viewer is read-only and same-origin, with a strict CSP; markdown rendering is deliberately confined to the Reader.

## Goals / Non-Goals

**Goals:**

- Give Search results the same in-place disclosure the other lists have: triangle click or Space unfolds the full matching chunk; the collapsed row keeps its excerpt.
- Make the row cursor (Arrow Up / Arrow Down) and Space work on the Search screen exactly as on Changes and Files.
- Carry the chunk text from the search engine to the viewer without a second file read.

**Non-Goals:**

- No change to the memory files, version records, or the derived index format.
- No change to the CLI search output (still the excerpt) or to the search ranking/threshold behavior.
- The unfolded chunk is shown as plain text, not rendered markdown — rendering stays a Reader-only concern.

## Decisions

### D1 — `search::Hit` carries the full chunk; the excerpt becomes its short form

Add `chunk: String` to `search::Hit` and populate it in `rank()` from the same file read that produced the excerpt; set `excerpt = truncate_chars(&chunk, EXCERPT_CHARS)`. `excerpt_of` becomes `chunk_of` (the untruncated text).

- *Why:* the file is already read once per hit; deriving the excerpt from the chunk keeps a single source of truth and avoids a second read in the web layer. The CLI still reads `hit.excerpt`, so its behavior is unchanged.
- *Alternative:* extract the chunk in `api_search` by re-reading each file — duplicates IO and the line-slicing logic.
- *Alternative:* replace `excerpt` with `chunk` and truncate client-side — changes the CLI contract and the `memory-search` spec's "each result carries an excerpt".

### D2 — `/api/search` exposes `chunk` on each result

Add `chunk: String` to the `SearchHit` response struct and map `hit.chunk` through. Payload grows by at most `limit × CHUNK_CHARS` (8 × 1600 ≈ 13 KB).

- *Why:* the viewer can unfold without a fetch, matching the "timeline needs no per-file fetch" spirit.

### D3 — Reuse the disclosure pattern with a distinct panel class

Give each search entry a `button.twisty` (replacing the static spacer) with `aria-expanded`, an `aria-label` naming the file, and a click handler calling a new `toggleChunk`. The unfolded content lives in a `.chunk` panel inside `.entry` (sibling of `.row-wrap`), hidden unless open. The chunk text is rendered into the panel on open, mirroring `toggleTimeline`.

- *Why:* keeps the keyboard, focus and CSS conventions the other lists already use. A distinct `.chunk` class avoids the `.timeline` grid rules.
- *Alternative:* reuse `.timeline` — its grid/column rules do not fit free text.
- *Open state:* `state.openChunk[path]`, so a chunk reopens after a new search renders the same path. The collapsed row keeps showing `hit.excerpt` as its preview.
- *No chunk:* a result always offers its disclosure; when `hit.chunk` is empty the unfolded panel shows a clear empty state (spec: a result with no chunk text), rather than a static marker.

### D4 — Extend the row cursor to the Search screen

`focusedRow()` and `moveRowCursor()` currently return early unless the route is `changes` or `files`. Add `search` to both guards. `toggleFocusedRow()` needs no change: it already finds the focused row's `.twisty` button and clicks it, which now exists on search entries. `restoreRowFocus()` is already generic.

- *Why:* minimal, and it makes Space work on search without a second code path.

### D5 — Generalize the Space hint in the help overlay

Change the Space entry in `index.html` from "Unfold or fold the selected file's timeline" to "Unfold or fold the selected row" so it covers both a file's timeline and a search result's chunk. No spec delta — the overlay's requirement is that it lists the shortcuts, not their exact wording.

## Risks / Trade-offs

- **Larger search payload** → bounded by the result limit and chunk size (≈13 KB worst case); acceptable for a local viewer.
- **`.chunk` styling colliding with `.timeline`** → use a distinct class and only the shared `.entry`/`.row-wrap` layout.
- **Asset-marker tests drift** → `served_assets_carry_the_unified_timeline_controls` asserts `app.js`/`app.css` contents; update it to cover the new search disclosure markers. `api_search_returns_ranked_results_with_excerpts` gains a `chunk` assertion.
- **Chunk text injected into the DOM** → insert via `textContent` only, preserving the strict CSP and read-only posture.

## Migration Plan

None: additive viewer/API change with no persisted state or schema. Revert is a code rollback; the index and memory files are untouched.

## Open Questions

None.
