# Tasks

## 1. Markdown Link Resolution Fallback

- [x] 1.1 Update `link_target` in `src/web/markdown.rs` so relative links (no leading `/`) that do not resolve to an existing file under the shown file's directory fall back to resolving against the memory root (without falling back when the directory-relative `paths::resolve` returns an error), and verify with `cargo test web::markdown::tests`
- [x] 1.2 Add unit tests in `src/web/markdown.rs` covering unprefixed store-relative links from nested files (e.g. `dreaming/last-run.md` linking to `dreaming/findings/...`), directory-relative precedence when both exist, and traversal refusal without fallback; verify all pass with `cargo test web::markdown::tests`

## 2. Direct Memory-Path Fallback Redirect

- [x] 2.1 Update `fallback` in `src/web/mod.rs` to extract `WebState`, percent-decode `uri.path()`, resolve against `state.root` via `paths::resolve`, and redirect (`Redirect::to`) to `/file?path=<encoded-key>` when it matches an existing non-root file (keeping `/api/*` 404s and falling back to `shell().await` otherwise)
- [x] 2.2 Add integration tests in `src/web/mod.rs` verifying `GET /dreaming/findings/<file>.md` redirects to `/file?path=...`, `GET /dreaming/findings/missing.md` serves the shell, and traversal paths serve the shell without exposing external files; verify with `cargo test web::tests`

## 3. Dream Prompt Link Guidance

- [x] 3.1 Update `src/dream.md` to instruct the dreaming process to write links to proposed findings and memory notes using root-relative paths (e.g. `/dreaming/findings/<date>-<slug>.md`), and verify the full test suite passes with `cargo test`
