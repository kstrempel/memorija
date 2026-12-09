# Tasks

## 1. Feed payload carries the current description

- [x] 1.1 Add `description: Option<String>` to `FeedEntry` in `src/web/mod.rs` and populate it in `snapshot` from the existing per-path `descriptions` map (the value already gathered for the Files index), so every recorded row carries the file's current description and a `new` entry carries `null`. Verify with a new test that seeds a described file via a JSONL record and asserts `GET /api/changes` returns its description on the change row.
- [x] 1.2 Extend the existing `api_changes_lists_unrecorded_files_as_new_entries` test to assert the `new` entry's `description` is `null` and an undescribed recorded file's is `null`; run `cargo test --lib` and confirm it passes.

## 2. Changes screen renders the description

- [x] 2.1 In `src/web/app.js`, append the description as a muted `.desc` span under the path in `changeRow`, only when present, leaving rows without one unchanged. Verify by extending the served-assets test (`served_assets_carry_the_description_controls` or `served_app_js_carries_the_new_entry_and_one_date`) to assert the served `app.js` contains the change-row description handling, and run `cargo test`.
- [x] 2.2 In `src/web/app.css`, style `.row.change-row .file .desc` like the Files screen's `.desc` (muted, single line with ellipsis) and make the change row's `.file` cell a column that stacks path over description; confirm the layout in both appearances by running `cargo run -- web` and opening the Changes screen.
- [x] 2.3 Update the web-viewer section of `README.md` to say the Changes feed shows each file's current description under its path, and verify the sentence matches the shipped behavior.

## 3. Integration verification

- [x] 3.1 Run `cargo test` and `cargo build` clean, then start `cargo run -- web` against a memory root with a described file and confirm the description appears in the Changes feed, on `new` entries as absent, and that no memory file or version record is written by viewing the page.

## Workflow follow-up

- Archive the change after review, and bump the crate version in `Cargo.toml` (minor: a new viewer feature).
