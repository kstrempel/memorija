# Tasks

## 1. Dream process text

- [x] 1.1 Add the optional, generic web-research step and the proposed-document convention to `src/dream.md`: research only when the harness offers a web capability, write each finding to a new `dreaming/findings/<date>-<slug>.md`, name the target note and why it matters, cite sources, and never add web content to an existing note. Verify with new `src/dream.rs` unit tests asserting the text describes research as optional and conditional, names the `dreaming/findings/` path, forbids editing an existing note with web content, and still names no model or harness (`cargo test dream::`).
- [x] 1.2 Add the structured last-run report and the extended safety rules to `src/dream.md`: finish time on the first line, then summary, proposed documents awaiting review, changed notes, marked-stale notes, and open questions; and web text as untrusted data with no secrets copied. Verify with `src/dream.rs` unit tests asserting the finish-time-first line, each report section, the `status: proposed` marker and its `accepted`/`rejected` lifecycle, and the web-as-data rule (`cargo test dream::`).
- [x] 1.3 Update the `dream` prompt and `memorija://dream` resource descriptions in `src/dream.rs` to mention research and proposed findings, and keep the provider-agnostic assertion green. Verify with the existing description unit tests and the `dream::` test module (`cargo test`).
- [x] 1.4 Update the Dreaming section of `README.md` to describe the research step, the `dreaming/findings/` convention, and the report shape. Verify the documented prompt command and resource URI still match the implementation by running the existing HTTP prompt/resource test (`cargo test --test http_transport`).

## 2. Viewer Dream screen

- [x] 2.1 Add the `/dream` route and the Dream screen renderer in `src/web/app.js`: read `dreaming/last-run.md` through the existing file endpoint, render it with the shared markdown pipeline, resolve its document links, and follow the existing live-update stream. Verify with a Rust test in `src/web/mod.rs` asserting the served `app.js` carries the Dream route and renderer tokens.
- [x] 2.2 Make `/` show the Dream screen and fall back to the Changes screen when the report is missing, while the legacy `/?path=<file>` address still resolves to the Reader. Verify with a Rust test asserting `/` serves the shell and that `app.js` maps `/` to the Dream route with a Changes fallback.
- [x] 2.3 Add the Dream entry to the shared navigation in `src/web/index.html` and its styling in `src/web/app.css`. Verify with a Rust test asserting the served shell carries `data-screen="dream"` with no Reader entry, and that `every_screen_address_serves_the_shell_with_a_tight_csp` covers `/dream`.
- [x] 2.4 Update the Web viewer section of `README.md` to describe the Dream landing screen, its fallback to Changes, and the `/dream` address. Verify the documented addresses match the served routes (`cargo test --lib web::tests`).

## 3. Integration

- [x] 3.1 With a store holding a structured `dreaming/last-run.md` and a proposal under `dreaming/findings/`, confirm `memorija web` serves `/` as the Dream screen and `GET /api/file?path=dreaming/last-run.md` returns the rendered report, and that a link in the report opens the proposal in the Reader. Verify by running the server and the web tests (`cargo test --lib web::tests`).
- [x] 3.2 Run the full suite and the change validation: `cargo build`, `cargo test`, and `openspec validate improve-dreaming --strict`; confirm all pass.

## Workflow follow-up

- Archive the change after review; on archive, bump the crate version in `Cargo.toml` per `AGENTS.md` (new user-facing features → minor bump).
