# Tasks

## 1. Elide the Reader's version strip

- [x] 1.1 In `renderFileBar` (`src/web/app.js`), compute the visible chips from `data.history` — the first two versions, the last three, the shown version when it is not already among them, and HEAD — and render the remaining versions through a `<details>` control placed at the gap, whose `<summary>` reads the file's total version count with a disclosure marker and whose panel lists every recorded version plus HEAD as the same `readerAddress` links. Show every chip and no control when fewer than two versions would be hidden. Verify with a test in `src/web/mod.rs` asserting the served `app.js` carries the elision and the control, and by opening a fixture with 87 versions in the browser and checking `v1`, `v2`, `v85`–`v87` and `HEAD` are visible and the control lists all 87.
- [x] 1.2 Remove the strip's auto-scroll from `renderFileBar` (`versions.scrollLeft = …`) now that the strip no longer scrolls, and verify `src/web/app.js` no longer sets `scrollLeft` on the version strip and that `cargo test` passes.

## 2. Stack the bar, wrap the description, and stop the sideways scroll

- [x] 2.1 In `src/web/app.css`, make `.file-bar` a two-row column — the identity block (the `:: path` line and the description) above the version row — and drop the now-redundant `.file-bar` and `.versions` overrides from the 40rem media query. Verify in the browser at desktop and phone widths that the description and the version row each use the bar's full width.
- [x] 2.2 Give `.file-bar .name .desc` its full width by removing `overflow: hidden`, `text-overflow: ellipsis` and `white-space: nowrap`, keeping the path's single-line ellipsis, and verify a long description is readable in full at both widths while a long path still ellipsises.
- [x] 2.3 Remove `max-width: 65%` and `overflow-x: auto` from `.versions`, add `flex-wrap: wrap`, and make the open control panel a bounded, scrollable block under the chip row (`top: 100%`, full bar width, `max-height` with its own scroll). Verify with 87 versions and with a three-version file that nothing scrolls sideways and the open panel does not move the file content; assert the served `app.css` carries the wrapping and the panel rules.
- [x] 2.4 Update the `README.md` web-viewer section so the Reader description says a long history shows its first and latest versions with the rest behind a version control, and that the description is shown in full; verify the sentences match the shipped behavior.

## 3. Integration verification

- [x] 3.1 Run `cargo test`, `cargo build`, `cargo fmt --all -- --check` and `cargo clippy --all-targets --locked -- -D warnings` clean, then open the viewer against a fixture with 87 versions and a long description and against a three-version file, in both appearances and at desktop and phone widths, confirming the ends and the shown version are visible, every version is reachable from the control, a past version pulled from the collapsed range is marked, and the description is readable in full.

## Workflow follow-up

- Archive the change after review, and bump the crate version in `Cargo.toml` (minor: a viewer behaviour change).
