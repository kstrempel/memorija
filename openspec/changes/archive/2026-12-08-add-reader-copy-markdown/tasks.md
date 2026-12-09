# Tasks

## 1. Server exposes the shown content's raw markdown

- [x] 1.1 Add a `markdown` field to `FileResponse` in `src/web/mod.rs`, populated with the same content the handler already reads for the rendered HTML — the live file for HEAD and `record.content` for a past version — and verify with `cargo test` that `api_file_renders_markdown_with_version_metadata` and `api_file_renders_a_past_version_with_its_history` see the field equal to the exact source for HEAD and for a recorded version.
- [x] 1.2 Extend `api_file_refuses_paths_that_escape_the_root` to assert a refused request exposes no `markdown`, and verify with `cargo test` that traversal and symlink paths are still refused with no content outside the root.

## 2. Reader copy control

- [x] 2.1 Render a `Copy markdown` button in the Reader head row (`renderReader`/`renderReaderData` in `src/web/app.js`) with an accessible name, shown for HEAD and every recorded version and omitted when the Reader shows no content; verify by running `cargo run -- web`, opening a file with recorded versions, and confirming the control is present for HEAD and a past version and absent for a missing file.
- [x] 2.2 Copy `state.reader.data.markdown` on activation, using `navigator.clipboard.writeText` when available and a hidden-textarea `document.execCommand("copy")` fallback otherwise; verify on a loopback bind that a copy matches `memorija show <file> --raw` byte for byte, and on a `--host 0.0.0.0` LAN address that the fallback still copies the same bytes.
- [x] 2.3 Show a brief `Copied` confirmation on success and a clear inline notice (`showNotice`) on failure, leaving the shown file, version, and scroll position unchanged; verify that a refused clipboard write (denied permission or an unsupported browser) shows the message with the content still readable and the page otherwise working.
- [x] 2.4 Note the Reader's copy control in the Web viewer bullet of `README.md` under Features, and verify the note names the raw-markdown copy.

## 3. Control appearance

- [x] 3.1 Style the control and its `Copied` state in `src/web/app.css` for both appearances, including a visible focus state, and verify by toggling Light and Dark in the settings dialog that the control and its confirmation stay legible in both.

## Workflow follow-up

- Update `README.md` further if archive-time conventions require it, bump the crate version in `Cargo.toml`, and archive the change per the project's OpenSpec flow.
