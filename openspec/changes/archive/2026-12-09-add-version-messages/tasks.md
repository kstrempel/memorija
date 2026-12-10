# Tasks

## 1. Version record carries a message

- [x] 1.1 Add `message: Option<String>` to `Record` in `src/versions.rs` with `#[serde(default, skip_serializing_if = "Option::is_none")]`, and extend `append` to take `message: Option<&str>`. Verify with `cargo test versions`: a message round-trips, an omitted one reads as `None`, and a legacy JSON line with no `message` field reads as `None` with its other fields unchanged.
- [x] 1.2 Pass the message through from every `versions::append` caller in `src/ops.rs` (an `Option` so `describe` can pass `None`). Verify `cargo build` succeeds.

## 2. Tool schema and per-command validation

- [x] 2.1 Add `message: Option<String>` to `MemoryArgs` in `src/args.rs`, add `"message": { "type": "string" }` to the generated schema, and update the `reference()` fixture, the property-set assertion, and the "nine optional per-command fields" doc comment. Verify `cargo test args` asserts `required` is still exactly `["command", "path"]` and that `message` is an optional property.
- [x] 2.2 Require a non-empty, single-line `message` on `create`, `str_replace`, `insert`, and `restore` in `src/ops.rs`, using the existing `require(...)` helper plus a single-line/non-empty check, and pass it into the appended record. Verify new `ops` tests: each of the four commands without a `message` is rejected with an error naming `message`, and an empty or multi-line `message` is rejected.
- [x] 2.3 Verify a message is per-change: an edit carrying its own message records that message and does not inherit the previous version's, while `describe` records a version carrying the description and no message. Add these as `ops` tests.
- [x] 2.4 Update the existing `ops` and `tests/e2e.rs` tests and fixtures that call mutations without a `message` (including the `create → view → str_replace → insert → rename → delete` sequence) so the whole suite passes; verify with `cargo test`.

## 3. Tool description

- [x] 3.1 Add a MESSAGES paragraph to the `memory` tool description in `src/main.rs` explaining that a change carries a short `message` of what it did, that `create`, `str_replace`, `insert`, and `restore` require one, and that `describe` uses its `description` instead. Verify with a test or inspection that the served description mentions `message` and names the four commands that require it (the `tests/e2e.rs` description check is the natural place).

## 4. CLI surfacing

- [x] 4.1 Add `message` to `ChangeRecord` in `src/inspect.rs` and include it in the `versions` table and in the `changes` log line (appended last, after the change summary, so existing columns keep their positions). Verify with `inspect` tests asserting each version's message appears in both outputs and that a record without a message shows none.
- [x] 4.2 Update `inspect` fixtures and tests that build records without a message; verify `cargo test`.

## 5. Web surfacing

- [x] 5.1 In `src/web/app.js`, render each timeline row's message (`renderTimeline`) and include it in `versionTitle` so the version chip and row tooltip name the change; add CSS so a long message truncates while the full text stays in the tooltip. Verify by running `memorija web` against a store with messages: a change's message shows on its timeline row and in the chip tooltip, a version without a message falls back to cause and size, and `cargo test --test web_posture` still passes.

## 6. Integration verification

- [x] 6.1 End to end: through the `memory` tool, create, edit, and restore a file each with a message, then confirm `history`, `memorija versions`, `memorija changes`, and the web timeline all show each change's own message; confirm a store written before this change still reads its rows with the cause-and-size fallback. Verify with `cargo test` and a manual pass over the four surfaces.

## Workflow follow-up

- Archive the change once the project's review requirements are satisfied.
- On archive, update `README.md`: document the required `message` in Usage/Features and note the additive version-record field in Development; bump the crate minor version in `Cargo.toml` (`0.17.1` → `0.18.0`).
