# Tasks

## 1. Feed payload carries the per-version description

- [x] 1.1 Add `version_description: Option<String>` and `description_changed: bool` to `FeedEntry` in `src/web/mod.rs`, populated in `snapshot` from each `ChangeRecord`; verify with a test that a seeded store's `GET /api/changes` carries each version's own description and the changed flag
- [x] 1.2 Keep `FeedEntry.description` as the file's current description for the collapsed row; verify the existing described-file feed test still passes with the current value
- [x] 1.3 Drop `description_changes` from `FileEntry`; verify the `GET /api/files` payload no longer carries it
- [x] 1.4 Remove the `GET /api/descriptions` route, its handler, `DescriptionsResponse`, and `description_history`; verify a request to `/api/descriptions` now returns the JSON 404 from the fallback

## 2. Changes screen groups by file

- [x] 2.1 Make the Changes row a wrapper holding a keyboard-operable `.twisty` button beside the link, and render one row per file grouped by path, newest change first, with path, current description, change count, latest version, and last-change time; verify with a served-asset test that `app.js` carries the grouping, and in the browser that three edits to one file show one row
- [x] 2.2 Implement one timeline renderer used by both screens — version, time, cause, `+N -M`, and the description when that version changed it, newest first with the latest marked current — driven by `state.changes` filtered by path; verify in the browser that unfolding shows the versions and their description changes
- [x] 2.3 Point the keyboard row cursor and the "N new changes" affordance at the top-level group rows; verify with the keyboard that arrows move over groups and the new-changes count reflects groups, and that the existing shortcut tests still pass

## 3. Files screen unfolds the same timeline

- [x] 3.1 Change the Files disclosure condition to `latest_version >= 2` and unfold the shared timeline, removing the lazy `loadHistory` / `state.historyData` path and the `/api/descriptions` fetch; verify in the browser that a file's description changes appear as timeline rows and no per-file request is made

## 4. Styles

- [x] 4.1 Add group-row and timeline styles to `src/web/app.css` and remove the change-row and description-history styles; verify with a served-asset test that the new classes are present and the removed ones are gone, and in the browser that both screens render without layout breakage

## 5. Integration and documentation

- [x] 5.1 Update the `README.md` web-viewer section for the grouped Changes feed and the unified disclosure, and verify the documented behavior matches the running viewer
- [x] 5.2 Run `cargo test` and `cargo build`, and verify end to end in the browser: grouping by file, unfolding on both screens, a live update while unfolded, and the empty state

## 6. Single-version files unfold too

- [x] 6.1 Lower the disclosure threshold so any file with a recorded version unfolds its timeline while a `new` entry stays static; update the `web-ui` delta and design D4; verify in the browser that a v1 file unfolds one row

## 7. Drop the change count from the row

- [x] 7.1 Remove the "N changes" readout from the collapsed Changes row (the version already carries it); update the `web-ui` delta, design D5/D9, and the README; verify in the browser that the row shows only the version

## 8. Space toggles the selected row's timeline

- [x] 8.1 Add the Space shortcut (and its help entry) to unfold or fold the selected row's timeline on both list screens; update the `web-ui` delta and design D10; verify with the keyboard in the browser

## Workflow follow-up

- Archive the change once review is satisfied; per `AGENTS.md`, update `README.md` in the same step and bump the crate version.
