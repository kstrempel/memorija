# Tasks

## 1. Order the feed newest-first inside a second

- [x] 1.1 In `src/web/mod.rs`, change `sort_feed`'s final key from `a.seq.cmp(&b.seq)` to `b.seq.cmp(&a.seq)` and update its doc comment to say a shared timestamp breaks newest-version-first, so the feed's newest-first contract holds at one-second resolution (design D1). Verify with a test that seeds a store whose newest second holds several versions and asserts `GET /api/changes` returns that second in descending `seq`.

## 2. Derive the latest version explicitly

- [x] 2.1 In `src/web/mod.rs`, reduce `snapshot`'s `latest` map to each path's **highest** `seq` instead of keeping the first record it meets (mirroring the `earliest` map's lowest-`seq` reduction), so `FileEntry.latest_version` is the file's highest recorded version (design D2). Verify by extending the same-second test to assert `GET /api/files` reports the highest version for the file.
- [x] 2.2 In `src/web/app.js`, make the Changes row take the highest `seq` of its group for the version badge, the row's link and the row's time, and make `renderTimeline` mark the group's highest `seq` as current, rather than reading `group[0]` / `changes[0]` (design D2, D3). Verify with a test in `src/web/mod.rs` asserting the served `app.js` carries the explicit reduction, and in the browser against a fixture whose newest second holds several versions: the row shows the highest version, its link opens that version, and the timeline's first row is that version, marked current.
- [x] 2.3 Update the `README.md` Development section with the invariant — a file's latest version is its highest recorded version number, never a feed position — and verify the sentence matches the shipped behavior.

## 3. Integration verification

- [x] 3.1 Run `cargo test`, `cargo build`, `cargo fmt --all -- --check` and `cargo clippy --all-targets --locked -- -D warnings` clean, then open the viewer against a fixture whose newest second holds several versions and against one with evenly spaced timestamps, in both appearances, confirming the Changes row badge and link, the Files entry, the timeline's first row and current marker, and the Reader all report the same highest version.

## Workflow follow-up

- Archive the change after review, and bump the crate version in `Cargo.toml` (patch: a bug fix).
