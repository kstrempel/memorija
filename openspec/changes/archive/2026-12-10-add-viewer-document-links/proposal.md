# Proposal

## Why

Memory documents link to each other with ordinary markdown links (`[notes](../projects/alpha.md)`), but the web viewer renders those links verbatim. A relative link resolves against the viewer's own address (`/file`), so following it leaves the Reader and hits the wrong address instead of opening the linked memory file. The links an author writes between memories are therefore unusable in the viewer, even though the Reader can already show any memory file.

## What Changes

- When the Reader renders a memory file's markdown, a link whose target resolves to an existing file under the memory root becomes a real in-app Reader link, so it opens that file in the viewer like any other file entry — in the current content and in every recorded version.
- Relative links resolve against the containing file's directory (standard markdown), and root-relative links (`/notes/alpha.md`) resolve against the memory root. The `/memories` prefix is accepted as the rest of the tool accepts it.
- A link that escapes the memory root by `..` traversal or a symlink pointing outside is refused: it is rendered as plain, non-clickable text so it cannot be followed.
- Links the viewer should not touch keep working exactly as before: external links (`https:`, `mailto:`, …), in-page fragments (`#section`), and relative paths whose target is not an existing memory file.
- The rewrite is presentational only: the raw markdown the Reader copies is unchanged, and no memory file or version record is created, changed, or deleted.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `web-ui`: the Reader turns markdown links that point to an existing memory file into in-app links that open that file; links that escape the memory root are rendered as non-clickable text.

## Impact

- Viewer back end: `src/web/markdown.rs` (link rewriting while rendering) and `src/web/mod.rs` (`api_file` passes the shown file's relative path to the renderer).
- Viewer front end: `src/web/app.js` — the router already intercepts same-origin `/file?...` links, so rewritten links navigate in-page with no client change; no new address shape.
- Paths: `src/paths.rs` (reuse of the memory-root resolution rules for link targets).
- Specs: `openspec/specs/web-ui/spec.md`.
- No change to memory files, version records, or the search index; the viewer stays read-only, same-origin, and script-strict.
