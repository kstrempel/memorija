# Tasks

## 1. Header navigation and Files copy

- [x] 1.1 Remove the Reader anchor from the header nav in `src/web/index.html`; verify the served shell's nav contains Changes and Files and no `data-screen="file"` link, by extending the existing shell test in `src/web/mod.rs`
- [x] 1.2 Confirm the Reader still renders with no nav entry: `markNav("file")` leaves neither nav link marked; verify a browser check that opening a change and a file shows the Reader with no `aria-current` on Changes or Files, and the back link returns to the origin screen
- [x] 1.3 Change the Files intro string in `renderFiles` to "Every file in your memory." and reword the empty state in `renderFilesList` to plain language; verify the served `app.js` carries the new strings and a browser check shows the plain intro and empty state
- [x] 1.4 Update the `README.md` web-viewer section to describe the two-item navigation and the plain Files intro; verify the described behavior matches the running viewer

## 2. Keyboard shortcuts

- [x] 2.1 Refactor the global `keydown` handler in `src/web/app.js` into one dispatcher with a shared guard (editable element focused, or Control/Alt/Meta held) that keeps `/` and Escape working; verify the filter shortcut still focuses the field, Escape still releases it, and typing in a field is never intercepted
- [x] 2.2 Add `1`/`2` navigation through the existing `navigate()`; verify in a browser that each switches to the Changes or Files screen
- [x] 2.3 Add `s` to open the settings dialog; verify in a browser that `s` opens it and that Escape, Close, or a backdrop click dismisses it with focus back on the gear
- [x] 2.4 Add the Arrow Down / Arrow Up row cursor on the Changes and Files screens (focus the next/previous `.rows a.row`, first/last when none is focused, and scroll it into view); verify in a browser that the arrows move focus through rows and keep their normal page scroll on the Reader
- [x] 2.5 Add the `c` copy shortcut that reuses `copyShownMarkdown`, made null-safe for its button argument; verify in a browser that `c` on the Reader copies the shown version's markdown and does nothing when no content is shown
- [x] 2.6 Let Arrow Down / Arrow Up leave the path filter and move the row cursor, leaving every other key and every other editable element untouched; verify in a browser that, with the filter focused, Arrow Down focuses the first row and the filter's text is unchanged
- [x] 2.7 Add Arrow Left on the Reader to return to the origin list with its filter, and restore the row cursor to the row that was opened (also via the back link); verify in a browser that opening a filtered file, pressing Arrow Left, lands on the same list with that row focused, and that a direct Reader address falls back to the origin screen
- [x] 2.8 Add Arrow Right to open the focused row (through the same path a click takes, so Arrow Left can still return); verify in a browser that, with a row focused, Arrow Right opens that file and Arrow Left returns to the same row

## 3. Shortcuts help overlay

- [x] 3.1 Add the `#shortcuts` dialog (a key-to-action list) and a header `?` control to `src/web/index.html`, served closed; verify the shell test finds the dialog without an `open` attribute and the control carries an accessible name
- [x] 3.2 Wire the overlay in `src/web/app.js`: open from `?` and the header control with `showModal()`, close on the close control, Escape, or a backdrop click, and return focus to the opener; verify in a browser that both openers work, the list names every shortcut, and dismissal returns focus
- [x] 3.3 Style the overlay in `src/web/app.css` to match the settings dialog; verify it is legible in both the light and the dark appearance

## 4. Integration

- [x] 4.1 Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo test`; verify all pass
- [x] 4.2 Confirm the viewer stays read-only and the Content-Security-Policy is unchanged after the shortcuts and overlay; verify `tests/web_posture.rs` and the web module's CSP and read-only tests still pass

## Workflow follow-up

- Archive the change once review is satisfied.
- On archive: bump the crate version (minor, since this adds features) and confirm the `web-ui` spec reflects the modified navigation requirement and the added copy, shortcut, and overlay requirements.
