# Tasks

## 1. Search engine carries the full chunk

- [x] 1.1 Add `chunk: String` to `search::Hit`, populate it in `rank()` with the untruncated matching chunk text (rename `excerpt_of` to `chunk_of`), and set `excerpt = truncate_chars(&chunk, EXCERPT_CHARS)`; verify with a unit test in `src/search.rs` asserting the excerpt is the truncated chunk and `chunk` is the full text.
- [x] 1.2 Update every `search::Hit` construction in tests (e.g. the fake searchers) to set `chunk`; verify `cargo test` builds and the search tests pass.

## 2. Viewer API exposes the chunk

- [x] 2.1 Add `chunk: String` to the `SearchHit` response struct in `src/web/mod.rs` and map `hit.chunk` through in `api_search`; verify `api_search_returns_ranked_results_with_excerpts` asserts `results[0].chunk` contains the query text.
- [x] 2.2 Update `one_hit_searcher` (and any other test searcher) to build hits with a `chunk`; verify `cargo test web::` passes.

## 3. Search result disclosure in the viewer

- [x] 3.1 In `src/web/app.js`, replace `searchEntry`'s static marker with a `button.twisty` disclosure (static marker when `hit.chunk` is empty), add an `.chunk` panel under the entry, track open state in `state.openChunk[path]`, and add `toggleChunk`; verify the served-assets test asserts `app.js` carries the search-disclosure markers.
- [x] 3.2 Extend the `focusedRow()` and `moveRowCursor()` route guards to include the `search` route so the row cursor and Space drive search results; verify the served-assets test asserts the markers and a manual Arrow Up / Arrow Down / Space check on the Search screen toggles the selected result.
- [x] 3.3 Add `.chunk` panel styling to `src/web/app.css` (aligned under the row, preserving line breaks, using only `textContent` content); verify the served-assets test asserts `app.css` carries `.chunk`.
- [x] 3.4 Change the Space hint in `src/web/index.html` to "Unfold or fold the selected row"; verify the shortcuts-dialog test still passes and lists `Space`.

## 4. Integration verification

- [x] 4.1 Run `cargo test` and confirm the whole suite passes.
- [x] 4.2 With `cargo run -- web`, search, and confirm a result unfolds its full chunk by triangle click and by Space, the collapsed row keeps its excerpt, and Arrow Left / Arrow Right / Enter still open the Reader from a result.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
- On archive, update `README.md` (Usage/Features and Development) and bump the crate version in `Cargo.toml` (new feature: minor bump).
