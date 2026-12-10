# Proposal

## Why

memorija can only be searched by exact path or by reading the whole tree. As the
memory grows, an agent asked "what do I know about X?" must list directories and
guess which file holds the answer, and a person browsing the viewer has only a
path filter. Semantic search — finding by meaning rather than by filename — is
the missing recall path, and it is the difference between a memory that is
written to and one that is actually used.

## What Changes

- Add semantic search over memory files on all three surfaces: a `search`
  command on the `memory` MCP tool, a `memorija search` CLI subcommand, and a
  search surface in the web viewer.
- Embed memory files locally with `bge-small-en-v1.5` through `fastembed`, with
  weights cached under `~/.memorija/models` and compiled into the binary
  always-on (no cargo feature, no external service).
- Store embeddings in a **derived, rebuildable index** beside the store
  (`~/.memorija/index`), keyed by path and version `seq`. Files remain the
  source of truth; the index may be deleted and rebuilt at any time.
- **No database.** Search is exact brute-force over in-memory vectors, refreshed
  lazily from the version store and file mtimes; multi-process sharing is safe
  because vectors are deterministic and the index is replaced atomically.
- Chunk long files (markdown-aware, ~512-token windows, since the model's limit
  is 512 tokens) and dedupe results to file level, returning each file's best
  matching chunk as an excerpt with its line range.
- Extend the `memory` tool schema additively: a tenth command `search` and an
  optional `query` property, keeping `required` exactly `["command", "path"]`
  and reading `path` as the scope to search under. **BREAKING (deliberate):**
  the pinned Anthropic reference-schema test and the "Single unified memory
  tool" requirement grow from nine commands to ten, following the same additive
  pattern as `describe`, `history`, and `restore`.
- Index current file content only. Historical (per-version) search is out of
  scope, but the index carries `seq` so it can be added later without a redesign.

## Capabilities

### New Capabilities

- `memory-search`: the semantic search subsystem — the derived embedding index
  and its lifecycle, the local model and its cache location, chunking and
  ranking, freshness and refresh rules, and the shared result shape every
  surface renders.

### Modified Capabilities

- `memory-tool`: the tool schema gains a `search` command and a `query`
  property, and the tool description documents search as part of recall.
- `cli-inspection`: a `search <query> [path]` subcommand is added, with the
  derived index cache permitted as a side effect.
- `web-ui`: the viewer gains a search surface — a query control and a results
  view — reading the same index.

## Impact

- New always-on dependency: `fastembed`, pulling ONNX Runtime into every build
  and release archive; binary size and the four-target release matrix are
  affected and must be verified.
- New on-disk artifacts under `~/.memorija`: `models/` (downloaded weights) and
  `index/` (derived vectors). Neither is inside `memories/`.
- New index/model module; the `ops.rs` write path stays model-free, with index
  refresh happening on the search path.
- First run downloads roughly 130 MB of weights; the MCP stdio server can only
  report progress on standard error.
- `src/args.rs` tests pinned to the nine-command reference schema are updated
  deliberately as part of this change.
