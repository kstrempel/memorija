# Design

## Context

See `proposal.md` — Why. The pieces this design has to fit:

- `src/versions.rs` defines `Record { path, seq, content, cause, recorded_at, description? }` and appends one JSON line per change to a per-path store file. The store is append-only; `description` was added the same way (`#[serde(default, skip_serializing_if = "Option::is_none")]`) and is the template for adding a field.
- `src/args.rs` holds `MemoryArgs` and a hand-written tool input schema. The schema's `required` array is exactly `["command", "path"]`; every other field is declared optional and enforced per command in `src/ops.rs` via `require(&args.x, "x", Command::Y)`.
- `src/ops.rs` computes a mutation's effective description (`effective_description`: the argument, else the file's latest) and passes it to `versions::append`.
- `src/inspect.rs` builds `ChangeRecord` (the shared structured change) and the `versions` / `changes` text output.
- `src/web/app.js` renders the timeline (`renderTimeline`) and version chips (`versionTitle`).

## Goals / Non-Goals

**Goals:**
- A per-change message, distinct from the file-level description, recorded with every content change.
- The message visible everywhere a change is already shown: the web timeline and chip tooltips, `history`, `memorija versions`, `memorija changes`.
- No migration of existing stores; older records and older binaries both keep working.

**Non-Goals:**
- Tracking `delete` and `rename` (still record no version).
- A message on `describe` (its description is the message).
- Multi-line messages or a git-style subject/body split.
- Editing or removing a recorded message after the fact.

## Decisions

### D1: `message` is a new per-change field, not a reuse of `description`

`description` answers "what is this file" and is sticky — a mutation that omits it inherits the previous version's. A message answers "what did this change do" and must not be inherited. Reusing `description` per change would break the Files screen and file-bar, which rely on the description surviving edits.

- Alternatives considered: making `description` per-change (breaks stickiness); storing messages in a side file keyed by `(path, seq)` (more moving parts, and it loses the append-only one-line-per-change property).

### D2: Required, but enforced per command, not in the schema

`message` is declared optional in the tool schema; `create`, `str_replace`, `insert`, and `restore` require it in `ops.rs` through the existing `require(...)` helper, returning a recoverable error result naming the field. Putting `message` in the schema's `required` array would wrongly demand it for `view`, `history`, `delete`, and `rename`.

- Alternatives considered: schema-required (rejected above); optional everywhere with a generated fallback (the user chose required for a timeline that always explains itself).

### D3: Single non-empty line, validated

A message is rejected if it is empty or contains a newline, so the timeline stays a table of one-line rows. The web cell truncates a long message with the full text in the chip/cell tooltip; no hard character cap is enforced, to avoid failing a legitimate call.

- Alternatives considered: allow multi-line subject + body (complicates every display surface for little gain here); a hard length cap (adds a failure mode for no strong benefit).

### D4: Additive optional field, serde default

`Record` gains `message: Option<String>` with the same serde attributes as `description`. A record without the field deserializes to `None`, so pre-existing stores need no migration and old records read as "no message". Because the struct does not use `deny_unknown_fields`, an older binary reading a newer record simply ignores `message` — rollback-safe.

- Alternatives considered: a store-format version bump (unnecessary for an additive optional field).

### D5: Not inherited; `restore` supplies its own, `describe` supplies none

Unlike `description`, there is no `effective_description`-style inheritance: each mutating command must pass its own `message`. `restore` takes a required `message` like the other mutations. `describe` records a version whose content is unchanged and whose description is the note; it takes no message.

- Alternatives considered: deriving the restore message ("reverted to vN") automatically (the model's own words are more useful and consistent with the other commands).

### D6: Thread through the existing `ChangeRecord`, not a new channel

`ChangeRecord` gains `message: Option<String>` next to `description`, so the web feed, `changes`, and the timeline all pick it up without a new endpoint or a per-file fetch — the timeline still derives from the feed already held (web-ui: "The timeline needs no per-file fetch").

## Risks / Trade-offs

- **The model writes low-value messages** (e.g. "updated file") → the tool description must define a good message; `memory-tool` gains a requirement that it does, and the wording is a task.
- **Breaking change for callers that omit `message`** → acceptable for a single-user tool; the failure is a recoverable error result naming the field, and README documents the new requirement at archive.
- **Existing tests and fixtures call mutations without a message** → they will fail until updated; tasks cover updating `src/ops.rs` tests and any CLI/web fixtures.
- **Long messages crowd the timeline row** → single-line validation plus CSS truncation with a tooltip.
- **`changes` output line grows** → the message is appended last, not column-aligned, so the existing summary columns keep their positions.

## Migration Plan

- No store migration: the field is additive and optional.
- Deploy is a binary swap. Rollback: an older binary ignores the unknown `message` field on records it reads, so a rollback leaves messages in the store but invisible — no data loss, no corruption.
- README's Usage/Features and the crate version bump land at archive, per project convention.

## Open Questions

None that change the specs or the task breakdown. The exact wording of the tool description's message guidance and of the validation error is settled during implementation.
