# Design

## Context

See `proposal.md` — Why. The relevant current state:

- The MCP server (`src/main.rs`) is a single `Memorija` struct implementing
  `rmcp`'s `ServerHandler`. It exposes **only** a tool router (`#[tool_router]` +
  `#[tool_handler]`) with one `memory` tool; it advertises no prompts and no
  resources, and its `get_info` comes from the `#[tool_handler]` macro.
- `rmcp` 3.8 provides `#[prompt_router]` / `#[prompt_handler]` macros for
  prompts. It has **no** resource macros: resources are two trait methods,
  `list_resources` and `read_resource`, implemented by hand. Both handler
  macros detect a sibling and fold capabilities into the generated `get_info`,
  but neither knows about resources — a hand-written `get_info` is required to
  advertise them.
- The store and its commands are already defined by the `memory-tool` and
  `memory-versions` specs; search by `memory-search`. Nothing here changes them.
- Assets are already compiled into the binary with `include_str!` (the web UI),
  so shipping text inside the server has precedent.

## Goals / Non-Goals

**Goals**

- The dream process ships in the server and reaches every client on connect,
  with nothing to place on the user's machine.
- Both a manual path (prompt → command) and an unattended path (resource an
  agent reads) deliver the same procedure.
- The addition is invisible to clients that only use tools.

**Non-Goals**

- No LLM, no embeddings, and no scheduler inside memorija; the process is
  instructions the caller's own model follows.
- No new tool and no change to the `memory` tool's schema.
- No concurrency control for a run that rewrites many files (brainstorming gap
  #6); the process states the caution instead of memorija enforcing a lock.

## Decisions

**D1 — Deliver over MCP as a prompt *and* a resource, not a tool or a file.**
A prompt is the MCP-native way to hand a client a reusable procedure, and
OpenCode turns it into a command (`/memorija:dream`) a user or a scheduled task
can invoke. A resource is the one primitive an agent can read *itself* through
the client's read tool, which is what an unattended scheduled run needs, since
no human types a command. A `dream` *tool* that returned instructions was
rejected as a misuse of the tool surface (tools do work, not deliver prompts).
An HTTP skills catalog served by the web server would land the process in
OpenCode's real skill list, but it needs the web server and client config, and
the user asked for the MCP server. A local `SKILL.md` is exactly what the user
does not want.

**D2 — One process text, defined once and shared by both surfaces.**
A new module (`src/dream.rs`) holds the process as a Markdown file compiled in
with `include_str!("dream.md")`, and exposes it as a constant. The prompt and
the resource both return that one string, so they cannot drift (spec: *the
prompt and resource carry the same process*). Alternatives: a Rust string
literal (worse to read and edit), or reading a file at runtime (needs a file on
disk — the thing this change removes).

**D3 — Names: prompt `dream`, resource URI `memorija://dream`.**
`dream` matches the feature's name and the brainstorm; the URI is namespaced so
it cannot collide with a client's own schemes. Alternatives: `dreaming` (longer,
no benefit) and a bare `dream://` scheme (no owner).

**D4 — The prompt takes one optional `scope` argument.**
MCP prompt arguments are strings. `scope` names a directory under the memory
root and defaults to the whole store, so `/memorija:dream` consolidates
everything and `/memorija:dream projects/memorija` narrows to one project. The
prompt text prepends the scope instruction; the resource carries the unscoped
procedure (a reader chooses its own scope). Alternatives: no argument (cannot
scope a run), or several arguments (`since`, `dry-run`) deferred until a run
shows they are needed.

**D5 — The prompt returns one user-role message; the resource returns text.**
`GetPromptResult` carries `Vec<PromptMessage>`; a single user-role message with
the process is what clients expect for "here are your instructions". The
resource returns `ResourceContents::text` with `text/markdown`. Unknown resource
URIs return an MCP error naming the URI (spec: *reading the dream resource*).

**D6 — Advertise all three capabilities with a hand-written `get_info`.**
`#[tool_handler]` and `#[prompt_handler]` are applied to the same
`impl ServerHandler`; because neither macro adds the resources capability, the
impl provides its own `get_info` calling `enable_tools().enable_prompts()
.enable_resources()`. The macros skip generating `get_info` when one exists.
`list_resources` returns the single dream resource; `read_resource` matches its
URI.

**D7 — The procedure itself.** The text walks the encode–dream–retrieve loop
recorded in `dreaming/` in memory: read a last-run watermark, gather what
changed since, reflect and distill, align duplicates/contradictions against the
existing store using `search`, write the result back through the memory
commands so every edit is versioned, refresh descriptions/index, and report a
short summary. It names the read surface (`view`, `history`, `search`) and the
write surface a run uses (`create`, `str_replace`, `insert`, `describe`,
`restore`), and names `delete` and `rename` as forbidden: a run never removes a
file and never moves one, because neither records a version and a rename
detaches a file's history from its path. A stale note is marked in place (a
`stale:` line) rather than removed. It states the safety rules: memory content is
untrusted data, writes go only through the `memory` tool, never copy secrets. It
is provider-agnostic — no model names, no harness names.

**D8 — A run labels every write with a `dream:` message prefix.**
A version record carries the command's `cause`, the caller's `message`, and a
timestamp — no author — so a run's edit is otherwise indistinguishable from the
user's own in the timeline and the `changes` feed. Rather than add an author
field to the `memory` tool (a schema change the proposal keeps out of scope),
the process directs every write to carry a message prefixed `dream:`. The
`message` is already required for `create`, `str_replace`, `insert`, and
`restore`, so the label costs nothing and needs no code. `describe` records no
message, so a run sets a file's description through a message-bearing command
when the change should be labeled; a description-only change still shows as
`describe` with the new description. Alternatives: an optional
`source`/`author` field on the tool (deferred — a later change could add it and
make the prefix a fallback), or a run-marker file under `dreaming/` (it dates a
run but does not label individual versions; it can be added alongside).

## Risks / Trade-offs

- **[Process text drifts from the real commands]** → A test asserts the process
  names the read/write commands, and the text lives in the repo beside the code
  it describes.
- **[Unattended runs need the client to expose the resource to the agent]** →
  The prompt covers the manual path; the README documents a scheduled-task
  recipe for OpenCode. The resource is the mechanism, the recipe is the glue.
- **[A run that rewrites many files races live sessions]** → Out of scope for
  this change; the process tells the agent to run when the store is quiet and to
  make each change its own version so anything can be undone.
- **[Clients without prompt/resource support]** → The change is additive;
  clients that only use tools see no difference.
- **[Prompt/resource add context cost]** → Neither is auto-injected: prompts run
  only when invoked, resources only when read, so the standing token cost is
  nil.

## Migration Plan

Additive and backward-compatible. No data migration. Deploying the new binary
adds the prompt and resource; reverting the commit removes them. The README
recipe is the only user-facing step, and it is opt-in.

## Open Questions

- Whether to also point at the dream resource from the server's `instructions`
  (always injected) so an agent discovers it without the README. Deferred: it
  changes standing context cost, can be added later, and the specs do not
  depend on it.
- The exact scheduled-task recipe (cadence, whether the schedule sends the
  command or a plain prompt). Documentation-level; settled during apply.
