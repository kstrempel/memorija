# Design

## Context

See proposal.md — Why. The Reader renders markdown server-side: `markdown::render(source)` in `src/web/markdown.rs` walks `pulldown_cmark` events, rewrites every `Event::Html`/`Event::InlineHtml` to `Event::Text` so source markup can never become live markup, and hands the result to `html::push_html`. `api_file` in `src/web/mod.rs` calls it for both the current content and a recorded version, and already computes the shown file's relative key (`rel`).

The client (`src/web/app.js`) owns every viewer address: `readerAddress(path, version, from)` builds `/file?path=…&version=…&from=…`, and a document-level click handler intercepts same-origin links whose href starts with `/` and routes them in-page. Nothing else builds a `/file` address. `from` (`files` or `changes`) drives the Reader's back link and its label.

Path resolution and the root-safety rules (lexical `..` normalization, symlink targets that leave the root) live in `src/paths.rs::resolve`, shared by the CLI, MCP, and the web layer. `ops::rel_key` turns a resolved `Target` back into the `/`-separated key the viewer and the version store use.

`pulldown-cmark 0.13` exposes a link's target as `Tag::Link { dest_url, … }`, so the target can be rewritten while the events are transformed. A `Tag::Link` cannot carry custom attributes, so annotating rather than rewriting would mean emitting raw HTML for the anchor — which the renderer's escaping stance avoids.

## Goals / Non-Goals

**Goals:**

- Make a markdown link that points at an existing memory file open that file in the Reader, in the current content and in every recorded version.
- Reuse the existing memory-root resolution and safety rules for link targets rather than inventing a second resolver.
- Keep the rewrite inside the server-side renderer, where existence checks and symlink safety are available and the result is testable end to end.
- Leave every link the viewer does not own — external URLs, in-page fragments, missing targets — exactly as written.

**Non-Goals:**

- No change to `src/paths.rs` rules, the version store, the memory files, or the search index.
- No rewriting of image sources (`![alt](img.png)`); the viewer does not serve arbitrary images, and images are not links.
- No in-document anchor scrolling: a fragment on a memory-file link opens the file at the top, as the viewer has no heading anchors.
- No client-side address construction for document links; the server emits the finished address.

## Decisions

### D1 — Rewrite link targets inside `markdown::render`

`markdown::render` gains the shown file's root, relative key, and the Reader origin, and transforms `Tag::Link` targets as it walks the events:

```rust
pub fn render(source: &str, root: &Path, rel: &str, from: &str) -> String
```

- *Why:* existence checks and root safety already live in Rust; the renderer is the only place the shown file's location is known; and the rewrite is then covered by a `/api/file` HTTP test rather than only by untested browser code.
- *Alternative:* rewrite the anchors in the client after inserting `body.innerHTML` — would duplicate path normalization and symlink safety in JavaScript, and the client cannot tell an escaping symlink from a normal file.
- *Alternative:* post-process the rendered HTML string — brittle against attribute quoting and source text that looks like markup.

### D2 — Classify each target: memory file, leave alone, or refuse

For each `Tag::Link` target, in order:

1. A target with a URL scheme (`http:`, `https:`, `mailto:`, `data:`, `tel:`, any `scheme:` before a `/`) or a pure fragment (`#…`) is left unchanged.
2. Otherwise the target is a path. Any fragment is split off first (`beta.md#notes` resolves as `beta.md`; the fragment is dropped, since the viewer has no anchors). The path is resolved against the shown file's directory for a relative target, or against the memory root for a target starting with `/`, accepting the `/memories` prefix as the rest of the tool does.
3. Resolution success with an existing regular file → the target is rewritten to the in-app address (D4).
4. Resolution success with a missing path, a directory, or the memory root itself → the target is left unchanged.
5. Resolution failure (`..` traversal out of the root, or a symlink that leaves it) → the link is refused and rendered as its text (D3).

- *Why:* the decisions the user made — existing files only, escaping links refused — map directly onto these branches, and the failure case is exactly the error `paths::resolve` already returns.
- *Alternative:* rewrite anything that resolves, including missing files — rejected; a link to a not-yet-written document would then open a not-found Reader instead of behaving as the author's plain link.
- *Alternative:* refuse by blanking the href and marking the anchor — rejected; the spec asks for plain text, and an empty anchor is still clickable.

### D3 — A refused link becomes its text

When resolution fails, the renderer suppresses the anchor: it drops the `Event::Start(Tag::Link)` and its matching `Event::End(TagEnd::Link)` while the inner events (the link's text, emphasis, code) pass through unchanged. Markdown links cannot nest, so a single boolean tracks the suppression.

- *Why:* the text stays readable and inline, and no clickable element is left for the refused target.
- *Alternative:* leave the anchor but point it at a viewer error — rejected; the spec says plain, non-clickable text.

### D4 — A rewritten link is the Reader's own address

A rewritten target becomes

```
/file?path=<percent-encoded rel>&from=<from>
```

the same address `readerAddress(path, null, from)` builds in the client.

- *Why:* it is the address the client router already intercepts and the one the Reader already understands, so middle-click, copy-link, and open-in-new-tab all work and no client router change is needed.
- *Risk accepted:* the server now knows the client's Reader route. Mitigated by pinning the exact href in a Rust test and noting the coupling here.

### D5 — Rewritten links carry the Reader's origin, threaded through `/api/file`

`/api/file` gains an optional `from` query field (accepted values `files` and `changes`; anything else defaults to `changes`), the client's `loadFile` sends the Reader's current `from`, and `api_file` passes it into `render`.

- *Why:* the Reader's back link and its label both read `from`. A rewritten link that omitted it would render the back link as “← Recent changes” while it still returns to the Files list — a visible mismatch. Threading the origin keeps a followed document link identical to a version link.
- *Alternative:* omit `from` and let the client patch it in — leaves the server's HTML incomplete and needs a client pass over the body anyway.
- *Alternative:* append `from` at click time in the client — breaks middle-click and copy-link.

### D6 — Percent-encode the path value

The `path` value is encoded with `percent_encoding::utf8_percent_encode` and an `AsciiSet` that leaves alphanumerics and `-._~/` intact; `percent-encoding` 2.3 is already in the tree via axum and is added as a direct dependency.

- *Why:* a filename containing `&`, `#`, `?`, a space, or non-ASCII would otherwise break the query string or the fragment. `html::push_html` then HTML-escapes the finished href (`&` → `&amp;`), which the browser decodes back, so the query survives intact.
- *Alternative:* hand-roll an encoder — avoidable bespoke code for a solved problem.

## Risks / Trade-offs

- **Server emits a client address** → pin the exact href in a test; keep the address format documented in one place (the header of `src/web/app.js`).
- **A link through a symlink inside the root opens the canonical path**, not the alias path, because `paths::resolve` canonicalizes → acceptable; the version history of the canonical file is shown.
- **A link to a missing file still 404s in the browser** (it is left as written) → intended per D2; the author's link is not silently reinterpreted.
- **One `resolve` (a few `stat` calls) per link per render** → negligible for memory-sized files.
- **Windows separators** → `paths::resolve` works on `Path` components, so a `\`-separated target resolves like a `/`-separated one, matching the tool's existing behavior.
- **The refused-link text loses its link semantics** (it is no longer a link) → intended; the text and the rest of the file are unaffected.

## Migration Plan

No data or address migration. Deploy is a normal binary release: the renderer, the `/api/file` query, and the client's `loadFile` ship together in the same binary, since the viewer's HTML, JS, and API are served from it. Rollback is reverting the release; no persisted state is touched.
