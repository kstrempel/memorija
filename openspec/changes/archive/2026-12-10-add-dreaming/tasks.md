# Tasks

## 1. Process text

- [x] 1.1 Add `src/dream.md` holding the consolidation procedure (the watermark/gather/reflect/align/write/report steps, the read surface `view`/`history`/`search`, the write surface `create`/`str_replace`/`insert`/`describe`/`restore` with `delete` and `rename` named as forbidden, the mark-stale rule, and the safety rules), and `src/dream.rs` exposing it via `include_str!`. Verify with `cargo build` and a unit test asserting the text names every read and write command, forbids `delete` and `rename`, and states the safety rules.
- [x] 1.2 Verify the process text is provider-agnostic — no model, vendor, or harness names — with a test that rejects a small denylist of such names.
- [x] 1.3 State the write-label convention in the process text: every `create`/`str_replace`/`insert`/`restore` a run makes carries a message prefixed `dream:`. Verify with a unit test asserting the text directs the prefix, and that the text names `describe` as the one change that records no message.

## 2. Dream prompt

- [x] 2.1 Add a `#[prompt_router]` with a `dream` prompt that returns one user-role message carrying the process, takes an optional `scope` argument, and prepends the scope instruction when given. Verify with a test that lists prompts (the `dream` prompt is present with a description) and fetches it with and without `scope` (the returned text names the scope only when given).
- [x] 2.2 Apply `#[prompt_handler]` to the `impl ServerHandler` block and verify `list_prompts` returns `dream`.

## 3. Dream resource

- [x] 3.1 Implement `list_resources` and `read_resource` for the `memorija://dream` resource and a hand-written `get_info` advertising tools, prompts, and resources. Verify with tests: the resource is listed with its URI and description; reading it returns the process text; an unknown URI returns an error naming the URI; `get_info` capabilities include all three.

## 4. Documentation

- [x] 4.1 Document the `dream` prompt (surfaced as `/memorija:dream`), the `memorija://dream` resource, and a scheduled-task recipe in `README.md` under Usage and Development. Verify the documented command and URI match the implementation (the recipe's command runs and the resource reads).

## 5. Integration

- [x] 5.1 Add an end-to-end MCP session test (as in `tests/http_transport.rs`) that initializes, checks the server advertises prompts and resources, lists prompts and finds `dream`, fetches it, lists resources and finds `memorija://dream`, and reads it — verifying the fetched prompt and read resource carry the same process text. Verify the test passes.

## Workflow follow-up

- Bump the crate version (minor) in `Cargo.toml` per AGENTS.md.
- Re-check `README.md` for user-facing changes before archiving.
- Archive the change.
