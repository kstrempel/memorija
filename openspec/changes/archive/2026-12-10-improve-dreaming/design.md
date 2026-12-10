# Design

## Context

See `proposal.md` for motivation. The relevant current state:

- `src/dream.md` is compiled into the binary (`include_str!`) and served as both the `dream` prompt and the `memorija://dream` resource. A run is an ordinary agent following that text with the `memory` tool; memorija runs no model, no scheduler, and has no network capability of its own. Web access therefore belongs to the harness, described generically.
- A run writes `dreaming/last-run.md` as a plain watermark (finish time + one paragraph). Because it is written through the `memory` tool, every run's report is already a recorded version, so the Reader's version strip is a free history of past runs.
- The viewer (`src/web/app.js`, `index.html`, `app.css`, `mod.rs`) has four routes: `/` and `/changes`, `/files`, `/search`, `/file`. `parseRoute()` maps `/` to the Changes screen. The root address serves a static shell; the client fetches data through `/api/*` and reuses the Reader's markdown pipeline, document-link rules, and live-update stream.
- Existing specs `memory-dreaming` and `web-ui` are the two modified capabilities; the delta specs are the contract.

**Assumptions.** The four open questions from the preceding exploration were not answered before this change was requested, so the design takes the recommended option on each and they are cheap to revise during review: a dedicated Dream screen (not a redirect), findings under `dreaming/findings/`, bounded proactive research with an optional queue, and one evolving `last-run.md` (not dated files).

## Goals / Non-Goals

**Goals:**

- Make the last dream run the viewer's landing page and a first-class, reviewable surface.
- Let a run bring in outside knowledge without ever writing it into existing memories.
- Keep dreaming provider- and harness-agnostic: the process describes capabilities, never tools, models, or vendors.
- Reuse the viewer's existing markdown, sandbox, document-link, and live-update machinery rather than adding a parallel path.

**Non-Goals:**

- No model, scheduler, or network client inside memorija; the binary stays a substrate.
- No accept/reject buttons or any write path in the viewer — it remains read-only.
- No automatic folding of a proposal into its target note; a human (or a later, explicitly told run) does that.
- No change to the `memory` tool's schema or commands.

## Decisions

**D1 — A dedicated Dream screen at `/dream`; `/` shows it, falling back to Changes.**
The report is a memory file, so a redirect to the Reader would work almost for free, but it would land on a generic file view with no navigation entry and no place to grow. A first-class screen gives the run a stable home, marks Dream in the shared navigation, and lets the report's own links reach proposed documents. When `dreaming/last-run.md` is absent (a fresh store), `/` shows the Changes screen, so nothing regresses.
*Alternatives:* redirect `/` to `/file?path=dreaming/last-run.md` (cheapest, but no nav entry and a file-shaped URL); leave `/` on Changes and rely on a bookmark (does not meet the ask).

**D2 — One evolving `dreaming/last-run.md`, not dated report files.**
The version store already records every write, so past runs are recoverable through the Reader's version strip; a dated-file scheme would duplicate that and add a second convention to maintain. The next run still needs a cheap watermark, which is why the finish-time line stays first.
*Alternative:* `dreaming/runs/YYYY-MM-DD.md` plus a pointer file — rejected as redundant with versioning and heavier to read.

**D3 — Findings live under `dreaming/findings/<date>-<slug>.md`, each marked `status: proposed`.**
The `dreaming/` tree already holds the process and its design notes, so findings sit beside the thing that produced them and are visibly not part of the memory proper. `MEMORY.md` does not link proposals as memory; the last-run report is their entry point, and the Files screen lists them.
*Alternatives:* a top-level `inbox/` or `research/` (competes with real memory at the root and reads as durable knowledge); storing them outside the memory root (the viewer only serves the root, so they would be unreviewable).

**D4 — Bounded, proactive research with an optional queue.**
A run may research gaps it notices while reflecting, capped to a small number of findings per run so cost stays predictable, and always writes a proposal rather than editing a note. An optional `dreaming/research.md` lets the user name questions the run should answer first.
*Alternatives:* queue-only (predictable but weak — does not deliver the requested power); fully open-ended (unbounded cost and noise, and hard to review).

**D5 — The web capability is described generically.**
The process says "if your harness offers a web search or fetch capability, use it; otherwise skip this step." It names no tool, model, or vendor, preserving the existing provider-agnostic guarantee and its unit test.
*Alternative:* naming common tools — rejected; it would couple the process to specific harnesses.

**D6 — Research never writes to an existing note.**
A finding produces exactly one new file. A run does not even add a pointer line to the target note, so the store's existing content is untouched by research; the proposal names its target and the report links it.
*Alternative:* add a "see also (proposed)" pointer to the target note — deferred, since it blurs the "not memory yet" line the review gate depends on.

**D7 — The viewer adds no new endpoint.**
The Dream screen reads the report through the existing `/api/file` endpoint and renders it with the same markdown pipeline, document-link resolution, and live-update stream the Reader uses. The root route already serves the shell; the only client change is a new route and renderer. When the file is missing, the client renders the Changes screen instead.
*Alternative:* a server-side `/api/dream` endpoint — unnecessary, since the report is an ordinary file and the sandbox already governs it.

## Risks / Trade-offs

- [A run proposes low-quality or hallucinated findings] → Proposals are explicitly not-yet-memory, must cite sources, and require human review; a run never edits existing notes, so bad output cannot corrupt the store, only add reviewable files.
- [Unbounded research cost or noise] → Cap findings per run and offer a queue file; proposals accumulate only as reviewable files and can be marked `rejected` (never deleted).
- [Prompt injection through fetched pages] → The process treats web text as untrusted data, and the viewer already escapes HTML and forbids inline and third-party script, so fetched content cannot act in the page either.
- [The compiled process text is stale in an already-installed binary] → Expected: the process ships with the binary, so the crate version bumps and release notes carry the change; users get the new process on upgrade.
- [Proposals mistaken for memory] → A dedicated `dreaming/findings/` path, a `status: proposed` marker, and no index entry keep them visibly separate.
- [Fresh store lands on a missing report] → `/` falls back to the Changes screen; the spec states it as a scenario.

## Migration Plan

No data migration. Existing stores hold a plain-watermark `dreaming/last-run.md`, which is valid markdown and renders as-is on the Dream screen; the next run rewrites it in the structured shape. The viewer's legacy `/?path=<file>` address keeps resolving to the Reader. Rollback is a revert of the change; no stored data is transformed.

## Open Questions

- Whether the Dream screen should also offer the report's version strip directly, or leave that to the Reader (the report is a versioned file, so opening it in the Reader already gives history).
- The exact per-run cap on researched findings; a constant in the process text is enough to start.
