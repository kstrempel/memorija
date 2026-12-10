# Tasks

## 1. Renderer rewrites memory-document links

- [x] 1.1 Change `markdown::render` in `src/web/markdown.rs` to take the memory root, the shown file's relative key, and the Reader origin, and rewrite a `Tag::Link` target that resolves to an existing regular file under the root into `/file?path=<rel>&from=<from>`. Verify with unit tests covering: a sibling relative link, a `../` link that stays inside the root, a root-relative link, a `/memories`-prefixed link, and a link whose target is a directory, the memory root, or a missing file (all left unchanged).
- [x] 1.2 Leave links the viewer does not own untouched and verify by unit test: `https:`, `mailto:`, other `scheme:` targets, and pure `#fragment` links keep their written target; a `beta.md#notes` link to an existing file opens `beta.md` with the fragment dropped; the link's text is preserved when its target is rewritten.
- [x] 1.3 Refuse a link that escapes the memory root: suppress the anchor's `Start`/`End` events so only its text remains. Verify by unit test that `../../secrets.txt` and a path whose symlink resolves outside the root render with no `<a` for that link and with the link text still present, while other links in the same file still render.
- [x] 1.4 Percent-encode the `path` value for the query string (add `percent-encoding` as a direct dependency) and verify by unit test that a filename containing a space, `&`, `#`, and a non-ASCII character yields a single, well-formed `/file?path=…&from=…` href.

## 2. Carry the shown file and the Reader origin through the API and client

- [x] 2.1 Add an optional `from` field to `FileQuery` in `src/web/mod.rs`, validate it (`files`/`changes`, otherwise `changes`), and pass `&state.root`, `&rel`, and `&from` into `render` in both the current-content and recorded-version branches. Verify with a `src/web/mod.rs` HTTP test that `/api/file` returns the rewritten in-app href, and that a past version's links are rewritten too.
- [x] 2.2 Send the Reader's origin from the client: `loadFile` in `src/web/app.js` appends `from` from the Reader state, and `renderReader` passes it. Verify in the browser (`cargo run -- web`) that a document link opens the linked file, that following it from a Files-opened Reader keeps the “← All files” back link and returns to Files, and that middle-click/open-in-new-tab reach the same file.
- [x] 2.3 Add an integration test in `tests/` that builds a temp memory root with two linked files (one nested, one linked by `../`), requests `/api/file` over HTTP, and asserts the first file's HTML contains the in-app address of the second and that a traversal link is not an anchor. Run `cargo test` and verify the whole suite passes.
- [x] 2.4 Update `README.md` (Usage/Features) to state that links between memory files open in the Reader and that links escaping the memory root are shown as plain text; verify the wording matches the behavior just tested.

## Workflow follow-up

- Archive the change with the project's archive workflow after review; on archive, update `README.md` for any remaining user-facing detail and bump the crate version in `Cargo.toml` (minor: new feature).
