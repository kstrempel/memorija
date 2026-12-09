# Tasks

## 1. Server: merged feed with `new` entries

- [x] 1.1 Add a web-local feed entry type in `src/web/mod.rs` whose `seq` is nullable, and map `inspect::scan_changes` results into it for `/api/changes` and the SSE payload; verify the existing `api_changes_returns_newest_first_json_for_a_seeded_store` test still passes with `seq` present on recorded rows
- [x] 1.2 Synthesize a `new` entry (`cause: "new"`, `seq: null`, `added` = the file's line count, `removed: 0`, `recorded_at` from the filesystem) for every walked file that has no version record, and merge it into the feed ordered newest-first by `recorded_at` then path; verify a new test where a root holds one recorded and one unrecorded file and `/api/changes` returns both, the unrecorded one as a `new` entry with `seq: null`
- [x] 1.3 Add `created: Option<String>` to `FileEntry`, computed through a small pure helper that takes the filesystem creation and modification times and returns the creation time with a modification-time fallback; verify a unit test of the helper (`Some`/`None` combinations, including creation missing) and extend the `/api/files` metadata test so a recorded file's `created` equals its first record's time and an unrecorded file's `created` equals its filesystem time
- [x] 1.4 Carry the merged feed and the `created` field through `updates_json` so every SSE push matches `/api/changes` and `/api/files`; verify a test that creates an unrecorded file while the events stream is open and sees it arrive as a `new` entry

## 2. Client: render `new` rows and the created stamp

- [x] 2.1 Handle `seq === null` in `changeRow` — the version cell shows `—`, the Reader link omits `version`, and the cause renders as `new`; verify a browser check on a root with an unrecorded file shows the `new` row and opens the file's current content, and that the served `app.js` carries the null-seq branch
- [x] 2.2 Render one timestamp in `fileRow` — the last change when recorded, the created time otherwise, with no label; verify the served `/api/files` payload carries `created` for unrecorded files and a browser check shows one timestamp on each row
- [x] 2.3 Key a `new` entry without a sequence in `newChangesSince` (for example `path + ":new"`) so the "N new changes" indicator counts it; verify in a browser that creating an unrecorded file while scrolled away from the top shows the indicator
- [x] 2.4 Update the `README.md` web-viewer section: the Changes feed lists unrecorded files as `new` entries and the Files screen shows a created date; verify the described behaviour matches the running viewer

## 3. Integration

- [x] 3.1 Run `cargo fmt --check`, `cargo clippy`, and `cargo test`; verify all pass
- [x] 3.2 Confirm the viewer stays read-only and its CSP is unchanged: verify `tests/web_posture.rs` and the `web` module's CSP and read-only tests still pass after the new filesystem reads

## Workflow follow-up

- Archive the change once review is satisfied; on archive, bump the crate version (patch) and confirm the `web-ui` spec reflects the two modified requirements.
