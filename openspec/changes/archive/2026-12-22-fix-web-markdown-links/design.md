# Design

## Context

See `proposal.md` for motivation. Currently:
1. `src/web/markdown.rs` (`link_target`) resolves links without a leading `/` solely against `rel`'s parent directory, returning `LinkAction::Keep` when that path is not an existing file.
2. `src/web/mod.rs` (`fallback`) serves `shell().await` for all non-`/api` paths, which `app.js` `parseRoute()` maps to `notfound`.
3. `src/dream.md` names finding paths as `dreaming/findings/<date>-<slug>.md` without specifying a leading `/` when writing links in `dreaming/last-run.md`.

## Goals / Non-Goals

**Goals:**
- Ensure relative markdown links in nested memory files (such as `dreaming/last-run.md` linking to `dreaming/findings/<file>.md`) rewrite to `/file?path=...` when the target exists at the memory root.
- Ensure direct `GET /<memory-path>` requests to existing memory files redirect cleanly to `/file?path=...`.
- Guide future dream runs in `src/dream.md` to emit unambiguous root-relative links.

**Non-Goals:**
- Changing `paths::resolve` semantics or relaxing traversal/symlink restrictions.
- Serving raw markdown or directory listings at `/<memory-path>` directly (the Reader at `/file?path=...` remains the single file-viewing screen).

## Decisions

### 1. Directory-relative first, memory-root fallback in `link_target`
In `src/web/markdown.rs`, when `path` does not start with `/` and `rel` has a parent directory (`dir`):
- First resolve `format!("{dir}/{path}")` via `crate::paths::resolve(root, ...)`.
- If `paths::resolve` returns `Err(_)` (e.g., `..` traversal escaping the root or symlink outside root), immediately return `LinkAction::Refuse` — do **not** fall back to the memory root.
- If `paths::resolve` succeeds and `resolved.path.is_file() && !resolved.is_root`, rewrite to `/file?path=...`.
- Otherwise (file not found under `dir`), attempt `crate::paths::resolve(root, path)`. If `Err(_)` return `LinkAction::Refuse`; if it resolves to an existing non-root file, rewrite to `/file?path=...`; otherwise `LinkAction::Keep`.

*Alternative considered*: Resolving against memory root first. Rejected because standard Markdown relative-link semantics require sibling/local links (`beta.md` in `projects/alpha.md`) to take precedence when both `projects/beta.md` and `beta.md` exist.

### 2. Redirect existing memory-file paths in `fallback`
In `src/web/mod.rs`, `fallback` will extract `State(state): State<WebState>` and `uri: axum::http::Uri`.
- Keep the `/api` 404 check first.
- Percent-decode `uri.path()` (falling back to `shell().await` on invalid UTF-8).
- Pass the decoded path to `crate::paths::resolve(&state.root, decoded)`. If it resolves to a non-root existing file (`!resolved.is_root && resolved.path.is_file()`) and `crate::ops::rel_key(&state.root, &resolved)` succeeds, return `Redirect::to(&format!("/file?path={}", ...))` (percent-encoded with the same encoding as `markdown.rs`).
- Otherwise serve `shell().await` so `app.js` renders the in-app "Not found" screen.

*Alternative considered*: Adding a catch-all route in `app.js` `parseRoute()` to render the Reader at `/<path>`. Rejected because redirecting to `/file?path=...` keeps one canonical URL for the Reader, preserves `from` / version query parameters, and avoids ambiguity between viewer routes (`/changes`, `/files`, `/search`, `/dream`, `/file`) and arbitrary file paths.

### 3. Prompt guidance in `src/dream.md`
Update `src/dream.md` section 7 ("Proposed documents") to specify linking with a leading `/` (e.g. `/dreaming/findings/<date>-<slug>.md`) so generated reports are unambiguous even outside the web viewer.

## Risks / Trade-offs

- **Risk**: A `..` traversal link from a nested directory might bypass refusal if fallback ran after `Err(_)`. → **Mitigation**: `Err(_)` from the directory-relative `paths::resolve` returns `LinkAction::Refuse` immediately without attempting the root fallback.
- **Risk**: Redirecting `/<path>` in `fallback` could shadow a future built-in route if a memory file has the same name. → **Mitigation**: Built-in routes (`/`, `/dream`, `/changes`, `/files`, `/search`, `/file`, assets, `/api/*`) are matched by Axum before `.fallback(fallback)` runs.
