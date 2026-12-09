# Tasks

## 1. Relative-time helper

- [x] 1.1 Add `relativeTime(iso, now)` to `src/web/app.js` with the ladder from design D1 (`just now`, `m`, `h`, `d`, `w`, `mo`, `y`, floored) and the D6 clamp of a future or unparsable value to `just now`. Verify by evaluating the pure helper in `node` with pinned timestamps: 12 s -> `just now`, 8 min -> `8m ago`, 59 min -> `59m ago`, 60 min -> `1h ago`, 25 h -> `1d ago`, 8 d -> `1w ago`, 40 d -> `1mo ago`, 14 mo -> `1y ago`, and a timestamp ahead of `now` -> `just now`.
- [x] 1.2 Add the label's tooltip formatter from design D4: the exact time in the reader's local zone, falling back to the raw string when the value does not parse. Verify in `node` that a valid ISO string renders a local time and that a malformed value returns the raw input unchanged.

## 2. Show the label on the three screens

- [x] 2.1 Change the Changes row's `.when` cell (`changeGroup`, `app.js:1277`) to render `relativeTime(latest.recorded_at)`, carry the exact time on the node for the ticker, and set the tooltip. Verify in the browser that a change from minutes ago reads `8m ago` and one from seconds ago reads `just now`.
- [x] 2.2 Change the Files stamp (`fileEntry`, `app.js:1604`) the same way, including a file with no record whose stamp comes from the filesystem. Verify in the browser that a recorded file shows its last-change label and a never-recorded file shows its created-time label.
- [x] 2.3 Change each timeline row's `.t` cell (`renderTimeline`, `app.js:1329`) the same way, covering both the Changes and Files disclosures. Verify in the browser that unfolding a file shows one relative label per version, newest first.

## 3. Refresh the labels with the clock

- [x] 3.1 Add one shared updater that walks the three time nodes and rewrites only their text from the stored exact time, plus the timer from design D5 started once for the page's lifetime. Verify in the browser that a label advances (for example `4m ago` to `5m ago`) with no new change and no reload.
- [x] 3.2 Confirm the nodes rebuilt by an SSE push re-carry the exact time, so an updated row keeps refreshing. Verify by recording a change to an open file and watching the rebuilt row's label stay live.
- [x] 3.3 Confirm a refresh does not disturb the reader: scroll position, the focused row, and an unfolded timeline stay put. Verify in the browser by focusing a row and unfolding its timeline, then waiting through a tick.

## 4. Integration verification

- [x] 4.1 Serve the viewer (`memorija web`) and check all three screens together: the ladder, the tooltip's exact time, the tick, and that the longest label (`11mo ago`) fits the Changes and Files columns without overlapping. Verify by eye against the scenarios in the delta spec.
- [x] 4.2 Run `cargo build` and `cargo test` and confirm both pass, so the embedded asset still compiles and no existing web test regresses.

## Workflow follow-up

- Archive the change once review is satisfied; per `AGENTS.md`, update `README.md` and bump the crate version in `Cargo.toml` in the same step.
