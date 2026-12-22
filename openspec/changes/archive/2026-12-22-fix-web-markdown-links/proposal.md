# Proposal

## Why

Clicking a link in a generated markdown document in the web viewer (such as `dreaming/last-run.md` linking to `dreaming/findings/<date>-<slug>.md`) can navigate to a bare path like `http://127.0.0.1:8081/dreaming/findings/...` and land on the viewer's "Not found" screen, even when the target file exists in the store. Agents and users routinely write store-relative paths without a leading `/` (matching `memorija` tool output and `dream.md`), which `link_target` currently resolves only against the current file's directory and otherwise leaves unrewritten.

## What Changes

- **Fallback to memory root for relative markdown links**: When a relative link (no leading `/`) in a rendered markdown file does not resolve to an existing file under the shown file's directory, fall back to resolving it against the memory root (with the same `paths::resolve` safety checks) before leaving the link untouched.
- **Direct memory-path fallback redirect in the web server**: In `fallback`, if a non-API GET path resolves safely to an existing file under the memory root, redirect to `/file?path=<encoded-key>` so direct or unrewritten memory-file URLs open in the Reader instead of showing "Not found".
- **Clarify link format in the dream prompt**: Update `src/dream.md` to instruct the dreaming process to write links to proposed findings and memory notes using root-relative paths (e.g. `/dreaming/findings/<date>-<slug>.md`).

## Capabilities

### New Capabilities

### Modified Capabilities
- `web-ui`: Relative markdown links that do not match a file in the shown file's directory fall back to resolving against the memory root; direct requests to a path matching an existing memory file under the root redirect to the Reader (`/file?path=...`).

## Impact

- `src/web/markdown.rs`: Update `link_target` resolution logic and add unit tests for root-relative fallback from nested directories.
- `src/web/mod.rs`: Update `fallback` to take `WebState` and redirect existing memory-file paths to `/file?path=...`, plus integration tests.
- `src/dream.md`: Clarify link formatting guidance for `dreaming/last-run.md`.
- `openspec/specs/web-ui/spec.md`: Updated via delta spec on archive.
