# Proposal

## Why

Dreaming today only reshuffles what is already in the store: it merges duplicates, marks stale notes, and refreshes the index, then leaves a one-line watermark. It never brings in outside knowledge, and that watermark is buried in the file tree — the viewer's landing page shows the Changes feed, so you cannot see what the last dream did without hunting for `dreaming/last-run.md`. Two gaps follow: a run has no way to propose new material without writing it into existing memories, and the one place a run's output should surface is the one place that ignores it.

## What Changes

- The viewer's root address `/` shows a **Dream screen** that renders the last run's report (`dreaming/last-run.md`), with its own navigation entry. When no run exists, `/` falls back to the Changes screen as it does today.
- The dream process gains an **optional web-research step**: a run may research gaps it notices in existing notes, using whatever web capability the harness offers, and writes each finding as a **new document under `dreaming/findings/`** — never by adding web content to an existing memory.
- `dreaming/last-run.md` gains a **stable report structure**: the watermark line stays first (so the next run still reads it cheaply), followed by a summary, a list of proposed documents to review, the notes that changed, the notes marked stale, and open questions for the user.
- Proposed documents carry a **review lifecycle marker** (`status: proposed`, later `accepted`/`rejected`); a run reports proposals still awaiting review and never deletes one.
- The safety section is extended so **web content is untrusted data** exactly as memory content is, sources are recorded, and a proposal is explicitly not-yet-memory.

## Capabilities

### New Capabilities

<!-- None: both changes modify existing capabilities. -->

### Modified Capabilities

- `memory-dreaming`: add requirements for the web-research step, the proposed-document output and its review lifecycle, the structured last-run report, and the extended safety rules; the process remains provider- and harness-agnostic.
- `web-ui`: the root address lands on a Dream screen showing the last run report, the shared navigation offers that screen, and the screen degrades to Changes when no run exists.

## Impact

- `src/dream.md` — the consolidation process text (new research step, report structure, proposal convention, safety).
- `src/dream.rs` — prompt/resource descriptions and the unit tests that assert the process text.
- `src/web/app.js`, `src/web/index.html`, `src/web/app.css` — the Dream screen, its nav entry, and the root route.
- `src/web/mod.rs` — the root address already serves the shell; no new API is expected, since the report is an ordinary memory file read through the existing file endpoint.
- `README.md` — the Dreaming and Web viewer sections; `Cargo.toml` version bump on archive.
- No change to the `memory` tool schema, no new runtime dependency, and the viewer stays read-only.
