# Proposal

## Why

The Search screen shows each matching file's path and a short excerpt, but that excerpt is only the first 320 characters of the matching chunk. A user who wants to judge a result must open the Reader and hunt for the passage. The Changes and Files screens already let a row be unfolded in place with a disclosure triangle or Space, and the Search screen's rows are the only ones that cannot be. Making search results unfoldable the same way closes that gap and keeps the passage in context.

## What Changes

- Give each Search result a real disclosure control (the same triangle used on Changes and Files) that unfolds the full text of the matching chunk beneath the row, in place.
- Keep the short excerpt on the collapsed row as the preview; the unfolded panel shows the whole matching chunk with its line range.
- Extend the row cursor and the Space shortcut to the Search screen, so Arrow Up / Arrow Down move through results and Space (or clicking the triangle) unfolds and folds the selected result, exactly as on Changes and Files.
- Carry the full matching chunk text in the `/api/search` response so the viewer can unfold it without a second request.
- Generalize the Space entry in the shortcuts help so it names the selected row rather than only a file's timeline.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `web-ui`: the Search screen's results gain an in-place disclosure that unfolds the full matching chunk; the row cursor and Space shortcut apply to the Search screen as they do to Changes and Files; `/api/search` results carry the full matching chunk text.

## Impact

- Viewer front end: `src/web/app.js` (search result rendering, row cursor, Space handling, open state) and `src/web/app.css` (unfolded chunk panel styling).
- Viewer back end: `src/web/mod.rs` (`SearchHit` response field and `api_search` mapping).
- Search engine: `src/search.rs` (`Hit` carries the full matching chunk; the excerpt becomes its short form) and `src/ops.rs` / `src/inspect.rs` (CLI output unchanged, still the excerpt).
- Viewer markup: `src/web/index.html` (shortcuts help wording).
- Specs: `openspec/specs/web-ui/spec.md`.
- No change to memory files, version records, or the search index format; the viewer stays read-only and same-origin.
