# Design

## Context

See `proposal.md` for motivation. The constraints that shape the approach:

- The memory root is plain files and the version store is append-only JSON Lines
  beside it; both are treated as the source of truth, and the existing
  `versions` module already anticipates a store that could map to rows.
- Three separate processes need search: the long-lived MCP server, the
  short-lived CLI, and the long-lived web viewer. All three share one index.
- The corpus is personal scale (tens of files, thousands of lines), and it is
  expected to stay in that range for a long time.
- The project builds and releases for four targets and pins the MCP tool schema
  to Anthropic's reference, so both the dependency footprint and the schema are
  deliberate, visible choices.

## Goals / Non-Goals

**Goals:**

- Semantic recall on all three surfaces, sharing one index and one code path.
- Files stay the source of truth; the index is derived, rebuildable, and safe to
  delete.
- No service to run and no database to operate.
- Multi-process access that is safe without a lock server.

**Non-Goals:**

- Approximate nearest-neighbour indexing; the corpus does not need it.
- Historical (per-version) search in this change.
- Multilingual embedding quality (a consequence of the chosen model, see D2).
- Any server-side or remote embedding service.

## Decisions

### D1: Derived flat index with brute-force search, no database

Embeddings live in a derived index beside the memory root, keyed by
`(path, version seq)`, and a query compares against every stored vector in
memory. Alternatives considered: SQLite with `sqlite-vec` (itself brute-force,
so it adds a dependency and a storage format without changing the algorithm),
LanceDB (heavy for this scale), and an embedded KV like `redb` (pure Rust, but
still requires implementing the vector math). At personal scale the vector math
is sub-millisecond and embedding dominates, so a database earns nothing today.
Revisit if the corpus reaches ~100k vectors, needs cross-file SQL, or gains
concurrent writers beyond the current processes.

### D2: `bge-small-en-v1.5`, always-on, cached under `~/.memorija/models`

The model is small (384 dimensions, ~130 MB), fast on CPU, and is fastembed's
default, so it is the lowest-friction start. Alternatives considered:
`Qwen3-Embedding-0.6B` (better multilingual quality and instruction-aware, but
1–2 GB of weights and a candle backend) — deferred as a future model swap, which
D3's index metadata makes safe. The model is compiled in with no cargo feature
because all three surfaces want search; the cost is ONNX Runtime in every build
and archive. The 512-token input limit is a hard constraint and drives D5.

Pinned dependency settings (they differ from fastembed's defaults):
`fastembed = "7.8.2"` with `default-features = false` and features
`onnx`, `onig`, `hf-hub`, `hf-hub-native-tls`,
`ort-download-binaries-native-tls` — `image-models` is dropped (unused), and
`onig` is required by `tokenizers` (it refuses to compile with neither `onig`
nor `fancy-regex`). `ort-download-binaries-native-tls` is what pulls prebuilt
ONNX Runtime binaries, which is what forces D9.

### D3: The index records its provenance and rebuilds on mismatch

`index/meta.json` records the model identity, the embedding dimension, and the
chunking parameters. Any mismatch with the running code triggers a full rebuild
before the next query. This is what makes D2's model swap and any chunking
retune safe: they are cache invalidations, not migrations.

### D4: Lazy refresh-on-query; writes never embed

The write path (`ops.rs`) stays model-free, so `create`, `str_replace`, and
`insert` never load the model. Before answering a query, the search path
compares each file's current version `seq` (and mtime, for hand-edits) against
the index and re-embeds only what changed. Alternatives considered: embedding
synchronously on write (slows the hot path and forces the model into every write)
and a background watcher (loads the model even when search is never used).

### D5: Markdown-aware chunking, results deduped to the file

Files longer than the 512-token limit are split on markdown headings into
windows with overlap, since whole-file embedding would truncate and lose the
tail. Results dedupe to the file, carrying the best-matching chunk as the
excerpt with its line range, so both the agent (which then `view`s the file) and
the viewer (which opens the Reader) get a file-level answer.

### D6: Atomic index replacement; determinism instead of locking

The index is written to a temporary file and renamed into place, so a reader
sees a complete index. Because the same input always yields the same vectors,
two processes refreshing concurrently produce equivalent output and last-writer
wins is benign — no lock is needed. This is the case that would otherwise
justify SQLite, and it is resolved without one.

### D7: A tenth `memory` command, not a second tool

The `memory-tool` spec requires exactly one tool, so search is a `search`
command with a new optional `query` property and `path` read as the scope,
keeping `required` exactly `["command", "path"]`. A second tool would contradict
the existing requirement. This follows the additive pattern of `describe`,
`history`, and `restore`, and the reference-schema tests in `src/args.rs` are
updated deliberately.

### D8: Explicit build command plus lazy auto-build

`memorija index` (or equivalent) builds and refreshes the index with visible
progress, giving the ~130 MB first-run download a place to be seen. Search then
auto-builds lazily with a clear message, since the MCP stdio server can only
report progress on standard error.

### D9: Drop `x86_64-apple-darwin` from the supported targets

`ort-sys` ships no prebuilt ONNX Runtime for Intel macOS, so that target cannot
build once the embedding model is a dependency; Microsoft is discontinuing
Intel macOS ONNX Runtime after v1.23.0. The project therefore stops shipping an
Intel macOS archive and supports macOS on Apple silicon only. Alternatives
considered: dynamic loading (`ort-load-dynamic`, which needs a
`libonnxruntime.dylib` present or bundled and gives up the single-file archive),
and a pure-Rust backend (candle/tract, which removes ONNX Runtime entirely but
replaces this design's embedding path). Both are recorded as the robust path if
Intel macOS must return. This narrows the `ci-release` supported-target set from
four targets to three.

## Risks / Trade-offs

- **ONNX Runtime has no prebuilt binary for Intel macOS** → resolved by dropping
  `x86_64-apple-darwin` from the supported targets (D9); the remaining three
  targets build with the pinned fastembed settings (D2).
- **Binary and archive size grows for everyone**, even users who never search →
  accepted, per the always-on decision; the release notes should state it.
- **512-token truncation and chunk boundaries lose context** → overlap windows
  and heading splits; parameters are tunable through D3's metadata.
- **English-only model under-serves non-English memories** → acceptable for a
  first cut; a model swap is a cache invalidation (D3), not a redesign.
- **Short-lived CLI pays model load on every search** → lazy load and measure;
  acceptable if it stays well under a second.
- **Hand-edits outside the tool go stale** → refresh-on-query compares mtime as
  well as `seq`.
- **First-run download stalls an MCP client with no UI** → explicit build
  command (D8) plus a standard-error message.

## Migration Plan

No data migration: the index and model cache are new artifacts under
`~/.memorija`, created on first search. Rollback is deleting `~/.memorija/index`
and `~/.memorija/models` and reverting the dependency; no memory file or version
record is affected either way. Existing stores need no change, and the MCP
schema change is additive except for the deliberate test and requirement update
from nine to ten commands.

## Open Questions

- Default number of results and any similarity threshold (start with a small
  top-K and no hard threshold).
- Exact chunk window and overlap sizes (start near the model limit with modest
  overlap).
- Whether file descriptions should also be embedded as their own high-signal
  vectors, or only influence ranking.
