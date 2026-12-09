# Proposal

## Why

The viewer reports a file's latest version from a record's **position** in a feed
sorted by `recorded_at`, which has one-second resolution and breaks ties on `seq`
ascending. The memory tool routinely records many versions inside the same
second, so the newest second is a tie group whose first entry is its *lowest*
version. Every surface that reads "the first entry for a path" as the latest then
shows the wrong number:

- the Changes row's version badge, and the link that badge carries, so selecting a
  file's row opens a **historical** version while the file is at its latest;
- the Files index's version cell, and the same value the live-update banner
  compares against;
- the timeline's "current" marker.

The Reader alone is correct, because it derives the latest from the store read
(`versions::read(...).last()`), not from the feed. On a real memory file (94
versions) the Changes row read `v74` and opened `v74` while the file was at
`v94`; the tie group `seq 74..87` sharing one second is what produced it.

## What Changes

- Order the feed so a tie on `recorded_at` breaks newest-version-first, so the
  feed is genuinely newest-first inside a second.
- Derive a file's latest version from its **highest recorded version number**
  instead of its position in the feed, on the server (`snapshot`) and in the
  client (the Changes row's group head and the timeline's current marker), so the
  derivation cannot silently depend on sort order.
- Pin the same-second case in the spec: a file whose versions share a timestamp
  still shows its highest version as the latest, and its row opens that version.
- No change to the version store, the record format, the memory tool, or the CLI.

## Capabilities

### New Capabilities

None. The change repairs behaviour the existing viewer already promises.

### Modified Capabilities

- `web-ui`: gains a requirement that a file's latest version is its highest
  recorded version number on every surface that reports one, with the
  same-second case pinned. The existing scenarios "A row opens the latest
  version" (changes feed) and "the latest version marked current" (timeline)
  already require this and are currently violated.

## Impact

- `src/web/mod.rs` — `sort_feed`'s tie-break; `snapshot`'s `latest` map becomes a
  highest-seq reduction (its `earliest` sibling already reduces to the lowest
  seq); tests covering a same-second group.
- `src/web/app.js` — the Changes row's group head takes the highest seq rather
  than the array head, and `renderTimeline` marks the highest version current;
  tests.
- `openspec/specs/web-ui/spec.md` — the new requirement, via this change's delta.
- `README.md` — the Development section notes the invariant (a file's latest
  version is its highest version number, never a feed position).
