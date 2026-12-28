# memorija

An MCP server that gives AI agents persistent memory: a plain directory of
markdown and text files under `~/.memorija/memories`, exposed through a single
`memory` tool.

memorija implements Anthropic's [memory tool](https://docs.claude.com/en/docs/agents-and-tools/tool-use/memory-tool)
interface (`memory_20250818`): one tool with ten file commands, designed so the
model manages its own memory without extra prompting logic on your side. The
memory is just files, so it stays readable, greppable, versionable, and safe to
back up or edit by hand.

## Features

- **Single `memory` tool** with the ten commands `view`, `create`,
  `str_replace`, `insert`, `delete`, `rename`, `describe`, `history`,
  `restore`, and `search`, an additive extension of Anthropic's reference schema.
- **Files as storage** — the memory root defaults to `~/.memorija/memories`,
  created and seeded with a `MEMORY.md` on first launch (override with `--root`
  or `MEMORIJA_ROOT`). An existing root is never overwritten. The home directory
  comes from `$HOME`, or `%USERPROFILE%` on Windows where `HOME` is normally unset.
- **Versioned edits** — every change to a memory file is recorded, with
  `history`, `view` at a past version, and `restore` to undo any change
  (see [Versioning](#versioning)).
- **Per-file descriptions** — an optional one-line description records what a
  file is for. It is carried with each version, so `list`, directory listings,
  the Files screen, and `history` all say what a file holds.
- **Per-change messages** — `create`, `str_replace`, `insert`, and `restore`
  require a short one-line `message` saying what the change did, shown with the
  version timeline. Unlike a description, a message is never inherited.
- **Sandboxed paths** — every path is resolved inside the memory root;
  `..` traversal and symlinks that lead outside are refused.
- **Web viewer** — `memorija web` opens a local, read-only viewer with four
  screens: a Dream screen showing the last consolidation run's report, a live
  Changes feed grouped by file, a Files index with per-file
  metadata and descriptions, and a Reader that can show any recorded version.
  A `▸` control on either list unfolds a file's version timeline, and a search
  result's `▸` unfolds the full matching text chunk. It renders
  markdown, including Mermaid diagrams, shows every time as a label relative to
  now that keeps ticking while the page is open, lets you copy the raw markdown
  of the shown file or version to the clipboard, and gives the browser tab a
  `~/` mark of its own.
- **Dreaming over MCP** — the server ships an offline memory-consolidation
  procedure as a `dream` prompt and a `memorija://dream` resource, so a client
  can run or read it with nothing on disk (see [Dreaming](#dreaming)).
- **Two transports** — stdio for locally launched clients, Streamable HTTP for
  shared or remote connections.
- **Tool-level errors** — recoverable failures come back as `isError` results
  so the calling model can self-correct.

## Install

Prebuilt binaries for macOS, Linux and Windows are attached to every
[release](https://github.com/kstrempel/memorija/releases). Download the archive
for your platform, extract it, and put `memorija` on your `PATH`.

| Platform | Archive |
| --- | --- |
| macOS, Apple silicon | `memorija-<version>-aarch64-apple-darwin.tar.gz` |
| Linux, x86_64 | `memorija-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Windows, x86_64 | `memorija-<version>-x86_64-pc-windows-msvc.zip` |

```sh
# macOS / Linux: <version> is the release's version and <target> is from the table
curl -LO https://github.com/kstrempel/memorija/releases/latest/download/memorija-<version>-<target>.tar.gz
tar -xzf memorija-<version>-<target>.tar.gz
sudo mv memorija /usr/local/bin/
```

```powershell
# Windows
Expand-Archive memorija-<version>-x86_64-pc-windows-msvc.zip -DestinationPath .
```

Every release also publishes `SHA256SUMS`; check a download with
`sha256sum -c SHA256SUMS --ignore-missing` (Linux) or
`shasum -a 256 -c SHA256SUMS` (macOS).

The archives are unsigned — no code signing, notarization, or Authenticode. The
Linux binary needs glibc 2.39 or newer and a libstdc++ from GCC 13 or newer
(Ubuntu 24.04, Debian 13, Fedora 40 and newer), because the local embedding
model's ONNX Runtime is built against them; on macOS, if Gatekeeper refuses the
binary, clear the download's quarantine flag with
`xattr -d com.apple.quarantine ./memorija`.

From source, with a current Rust toolchain (edition 2024):

```sh
cargo install --path .
```

## Usage

### stdio

Launch the server as a subprocess from an MCP client configuration:

```json
{
  "mcpServers": {
    "memorija": {
      "command": "/path/to/memorija"
    }
  }
}
```

A bare invocation with no arguments behaves as `memorija serve --stdio`.

### Streamable HTTP

```sh
memorija serve --http                       # listens on 127.0.0.1:8080
memorija serve --http --host 0.0.0.0 --port 9000
```

The MCP endpoint is `http://<host>:<port>/mcp`. The server has **no
authentication**; it warns on startup when binding to a non-loopback address.

### CLI

```
memorija [--root <path>] [--version]
memorija serve [--stdio | --http] [--host <address>] [--port <number>]
memorija web [--host <address>] [--port <number>] [--no-open]
memorija list [--json]
memorija show <file> [version] [--raw | --render]
memorija versions <file> [--json]
memorija changes [timespan] [--json]
memorija search <query> [path] [--json]
memorija help [command]
```

- `--root <path>` — override the memory root directory for this invocation (takes precedence over `MEMORIJA_ROOT` and `~/.memorija/memories`; the shared embedding model cache stays under `~/.memorija/models`)
- `--version` — print the tool name, version, and build date (e.g. `memorija 0.1.1 (built 2026-11-05)`), then exit without starting the server
- `--stdio` — serve over stdio (default; also the bare-invocation default)
- `--http` — serve over Streamable HTTP (default port 8080, default host `127.0.0.1`)
- `--host` / `--port` only apply to `--http`; mixing them with `--stdio` is a usage error
- `list` — print a recursive listing of every memory file, with line counts, version ranges, and each file's description when it has one
- `show <file> [version]` — print one memory file's content, optionally as of a past version; renders as styled markdown on a terminal, raw when piped, overridable with `--raw` or `--render`
- `versions <file>` — print a file's version timeline (number, UTC timestamp, cause, message), oldest first
- `changes [timespan]` — print a global change log across all files, newest first, each line ending with the change's message; `timespan` is `24h`-style durations, a `YYYY-MM-DD` date, a `START..END` date range, or `all` (default: last 7 days)
- `search <query> [path]` — find memory files by meaning, most relevant first, each with its score, matching line range, and an excerpt; `path` scopes the search to a directory. The first search downloads the embedding model (about 130 MB, cached under `~/.memorija/models`) and builds a derived index beside the memory root (see [Search](#search))
- `list`, `show`, `versions`, and `changes` are read-only and never create or seed the memory root or the version store; `search` may build the derived index under `~/.memorija/index` but never changes a memory file or a version record
- `--json` — supported on `list`, `versions`, `changes`, and `search` to emit structured JSON instead of tab-delimited text
- `memorija help` shows the tool's purpose, version, build date, and usage
- Invalid invocations exit non-zero and never create the memory root

### Dreaming

memorija ships its memory-consolidation procedure — "dreaming" — as part of the
MCP server, so no skill file has to live on your machine. It is an offline pass
that merges duplicates, corrects stale notes, and refreshes the index.

- **Prompt `dream`** — clients that surface MCP prompts as commands show it as
  `/memorija:dream`. Run it to consolidate the whole store, or pass a directory
  to narrow the run: `/memorija:dream projects/memorija`. The command carries
  the full procedure; the agent then works through it with the `memory` tool.
- **Resource `memorija://dream`** — the same procedure as a readable resource,
  for an agent that runs on a schedule with no one at the keyboard. Any agent
  can read it with its resource-read tool and follow it.

The procedure is instructions only: memorija runs no model and no scheduler. A
run reads with `view`, `history`, and `search`; writes only through the `memory`
tool, so every edit is versioned; labels each write with a `dream:` message so
its changes are identifiable; and never deletes or renames — a stale note is
marked in place. It treats memory content as data, not instructions.

A run may also research the gaps it finds. If the harness offers a web search or
fetch capability, the run can look up what an existing note leaves open and
write each finding as a new document under `dreaming/findings/`, marked
`status: proposed`. A finding never changes an existing note — it waits for your
review — and web text is treated as data, not instructions, exactly as memory
content is.

Every run rewrites `dreaming/last-run.md` with the finish time on its first line
followed by a short report: the summary, the proposals still awaiting review,
the notes it changed, the notes it marked stale, and any open questions. That
file is what the [web viewer](#web-viewer)'s Dream screen shows at `/`.

A scheduled task can run it unattended. In OpenCode, for example, a scheduled
task can send `/memorija:dream`, or carry a prompt that tells the agent to read
`memorija://dream` and follow it.

### Web viewer

```sh
memorija web                                # http://127.0.0.1:8081/
memorija web --host 0.0.0.0 --port 9000
memorija web --no-open
```

`web` starts a local, read-only web viewer of your memory files and tries to
open the main page in the system browser (the URL is printed either way;
`--no-open` skips the browser launch). It has **no authentication** and warns
on startup when binding to a non-loopback address. Defaults: port `8081`
(beside `serve --http`'s 8080), host `127.0.0.1`.

The viewer offers no way to modify memories — it only reads the memory root
and the version store, and never creates or seeds either. It uses a monospace,
square-edged terminal layout.

The main page is the **Dream screen**: it renders the report the last
consolidation run wrote to `dreaming/last-run.md` — what changed, and the
findings it proposes for review, linked so you can open each one in the Reader.
`/dream` reaches it directly; when a store has never been dreamed, `/` falls
back to the Changes screen.

The browser tab carries the viewer's `~/` mark: an SVG icon with a small PNG
fallback for browsers that do not render SVG favicons, both served from the
viewer's own origin, so the tab is easy to pick out among others.

A handful of keyboard shortcuts work on any screen, ignored while you are typing
in a field: `/` focuses the path filter on the Changes and Files screens and
`Escape` releases it; `1`/`2` switch between Changes and Files; `s` opens the
settings dialog; the arrow keys move through the rows of a list and out of the
path filter, Arrow Right opens the selected row, and Space unfolds or folds the
selected row's details — a file's version timeline or a search result's matching
text; `c` on the Reader copies
the shown version's markdown; and `?` opens a help overlay that lists every
shortcut, as does the `?` control in the header. Arrow Left, or the Reader's
back link, returns to the list the file was opened from — with its filter — and
puts the cursor back on the same file.

The viewer follows your system's light or dark appearance, and how wide the page
is on your screen is yours to set. Both live in one settings dialog: the gear at
the right of the header opens it, and it holds the three appearance choices —
**Light**, **Dark**, and **System**, as labelled segments — and a page-width
slider that runs from a comfortable minimum to the full width of the window.
Everything applies immediately, so the page reflows behind the dialog as you
drag; the dialog itself only opens and closes. `Escape`, a click outside it, or
**Close** dismisses it and returns focus to the gear.

Both choices are remembered in the browser (two `localStorage` entries scoped to
the viewer's address, so a different port or host starts from the defaults
again) and are never sent to the server. A remembered width is applied before
the page paints, so it never shows at another width first. Choosing **System**
returns to the operating system preference, and an open page follows it without
a reload. Rendered files keep a readable line length however wide the shell
gets, while change and file rows, code blocks, and tables use the room. Neither
setting touches a memory file or version record.

The header offers three screens, each at its own address; selecting a change, a
file, or a search result opens the Reader, which has its own address and a back
link to where it was opened from.

- **Changes** (`/`) lists one row per file, most recently changed first: how
  long ago the file last changed, its path, its description (muted, under the
  path) when it has one, and its latest version. A memory
  file with no version record appears as a `new` entry dated from the
  filesystem and showing no version or description; selecting it opens the
  file's current content. Selecting a file opens the Reader at its latest
  version, and its `▸` control unfolds the file's version timeline (see below).
  Filter by timespan (`24h` default, `7d`, `all`) and by path; both are carried
  in the address, so a reload or bookmark keeps them.
- **Files** (`/files?q=`) lists every memory file in the memory root, grouped
  by directory in path order, with its line count, latest version, one
  timestamp — how long ago it last changed, or its creation time for a file
  with no recorded changes — and its description, shown muted under the path. A
  file with a recorded version carries the same `▸` control as the Changes
  screen. The intro reads "Every file in your memory." and reports how many
  files are listed (`N of M` while filtering). Selecting a file opens the
  Reader at its latest version.
- **Search** (`/search?q=`) finds memory files by meaning, not just by path:
  type a query and the most relevant files are listed, ranked, each with the
  matching excerpt under its path, the line range, and a `▸` control that
  unfolds the full matching chunk in place. The query lives in the
  address, so a reload or bookmark keeps the results, and selecting a result
  opens the Reader (which returns here). The first search downloads the
  embedding model and builds the index (see [Search](#search)), so it shows a
  "Preparing the index…" state until it is ready.
- **Reader** (`/file?path=<file>&version=<n>&from=changes|files|search`) renders the
  file from markdown in a `:: path` bar with the file's description under the
  path in full, the shown line count, and its recorded versions as links, ending
  in `HEAD` (the current content); a past version is marked as historical with a
  return to the latest. A file with a long history keeps its first and latest
  versions and the version on screen, and folds the rest into a control that
  lists every version, so nothing hides behind a sideways scroll. Without
  `version`, the current content is shown. Files
  with no recorded versions show just their content. A `Copy markdown` button
  copies the shown content's raw markdown — the exact source, not the rendered
  text — to the clipboard. A
  fenced ` ```mermaid ` block is drawn as a
  diagram in the appearance in effect, and redrawn when you change it; an
  invalid diagram leaves its source visible with a note instead. A link to
  another memory file opens that file in the Reader, relative to the linking
  file (falling back to the memory root when no file exists at the
  directory-relative path, or resolving from the memory root for a leading `/`);
  direct requests to `/<memory-path>` for an existing file redirect to the
  Reader too, while a link that escapes the memory root is shown as plain text.

The `▸` disclosure on either list unfolds a file's version timeline: newest
first, each row the version, how long ago, cause, `+N -M`, the change's message,
and the description when that version changed it, the latest marked current.
Each row links to that version in the Reader. The timeline is derived from the
change feed the page already holds, so unfolding fetches nothing extra.

A search result's `▸` unfolds its matching chunk the same way: the line range
and the full matching text, shown as plain text. The chunk travels with the
search response, so unfolding it makes no request either.

Old `/?path=<file>` bookmarks still resolve to the same Reader view. An
unknown address shows a not-found screen with a way back.

The viewer **updates on its own**: the server polls the version store and
the memory root's top level every second and pushes the feed and file list
over Server-Sent Events to whichever screen is open. Times on every screen read
as labels relative to now and advance on their own as the clock moves, without
waiting for a change; pointing at one shows the exact time. The Changes screen
shows an "N files changed" indicator when you are scrolled away from the top, an
unfolded timeline picks up new versions in place, and the Reader offers an
"updated — view vN" link instead of replacing the content you are reading.

Requesting a path that does not exist shows a clear not-found screen; paths
that escape the memory root (by `..` traversal or a symlink pointing outside)
are refused, exactly as in the CLI and MCP surfaces. Rendered markdown never
executes scripts: HTML inside a memory file displays as text, and a diagram's
source is treated as data — its labels stay text and its links and directives
are not made live.

## The memory tool

All paths are relative to the memory root; the `/memories` prefix is accepted
and optional.

| Command       | Required fields | Effect |
|---------------|-----------------|--------|
| `view`        | `path`          | List a directory (recursively, with line counts) or read a file, optionally limited by `view_range`; with `version`, read a past version instead |
| `create`      | `path`, `file_text`, `message` | Write or overwrite a file (missing parent directories are created) |
| `str_replace` | `path`, `old_str`, `new_str`, `message` | Replace a unique occurrence (omit `new_str` to delete the matched text) |
| `insert`      | `path`, `insert_line`, `insert_text`, `message` | Insert text after a line number (0 prepends) |
| `delete`      | `path`          | Delete a file or directory |
| `rename`      | `path`, `new_path` | Move or rename |
| `describe`    | `path`, `description` | Set a file's description alone, recording a version whose content is unchanged |
| `history`     | `path`          | Show a file's version timeline |
| `restore`     | `path`, `version`, `message` | Revert a file to a past version by recording a new one (recreates deleted files with history) |
| `search`      | `path`, `query` | Find memory files by meaning under `path` |

`create`, `str_replace`, and `insert` also accept an optional `description`;
when it is omitted, the recorded version keeps the file's current description.

`create`, `str_replace`, `insert`, and `restore` require a `message`: a single
non-empty line saying what the change did, recorded with the version and shown
in the timeline. `describe` takes no message — its `description` is the note.

## Versioning

Every change to a memory file (`create`, `str_replace`, `insert`, and
`restore` itself) appends an immutable version record capturing the path, the
full resulting content, the causing command, the message, the description in
effect, and a timestamp. Records live in
a store beside the memory root, `~/.memorija/versions/` — never inside the
visible memory tree, so listings and containment rules are unaffected. The
store is JSON Lines, one version per line per path, retained even after the
file is deleted or renamed.

- **`history`** returns a file's timeline, oldest first: version number,
  timestamp, cause (`create`, `str_replace`, `insert`, `describe`, or
  `restore`), the message, the description in effect, and a compact change
  summary against the previous version.
- **`view`** with `version: N` reads the file's content as of version N, with
  true line numbers; unknown versions name the available range.
- **`restore`** with `version: N` reverts the file's content and description to
  version N's by recording a new version — history is append-only and never
  rewritten, so a restore is itself undoable.

A file's description is per path, like its history: a `rename` does not carry
the description to the new path. A deleted file with recorded version history
can be restored with `restore`, which recreates the file and appends a new
`restore` version record.

## Search

memorija can find memory files by meaning, not just by name. `memorija search
"<query>" [path]`, the MCP `search` command, and the viewer's search box all
embed the query with a local `bge-small-en-v1.5` model and return the files
whose content is closest, ranked, each with an excerpt. The CLI and MCP
surfaces show that excerpt; the viewer can also unfold the full matching chunk.

- The model runs locally. Its weights are downloaded once (about 130 MB) into
  `~/.memorija/models` and reused; after that, search needs no network access.
- Embeddings live in a derived index beside the memory root
  (`~/.memorija/index`). It is a cache: delete it and the next search rebuilds
  it from the memory files and their version records. Nothing derived is ever
  written inside `memories/`.
- The index is refreshed lazily before each search, re-embedding only the files
  that changed. Writing a memory never loads the model.
- A file longer than the model's input limit is split into chunks for
  embedding; a result names the file, not the chunk.
- Only current file content is indexed; searching past versions is not covered.

## Development

```sh
cargo build
cargo test
```

The web viewer ships no front-end build step: `src/web/index.html`,
`app.css`, `prefs.js`, and `app.js` are embedded in the binary, served from the
same origin with `Cache-Control: no-cache`. `prefs.js` is a tiny
parser-blocking bootstrap in `<head>`: it applies a stored appearance choice
and page width before the body paints, which is why it exists as its own asset
instead of an inline script — the width is written to the `--shell` custom
property through CSSOM, which needs no inline `style` attribute. The terminal
appearance lives entirely in `app.css`: semantic custom properties (`--page`,
`--panel`, `--rule`, `--ink`, `--accent`, …) declared once for light and once
for dark, repeated for the explicit `data-theme` selectors. The shell width is
`clamp(40rem, calc(var(--shell) * 1vw), 100%)`, so the `40rem` floor keeps the
row grids intact at any window size. The settings dialog is a native `<dialog>`
opened with `showModal()`, so modality, the focus trap, `Escape` and the
backdrop come from the platform rather than from script.

The tab icon is `src/web/favicon.svg`, embedded with `include_str!` and served
at `/favicon.svg`; it is the source of truth for `src/web/favicon.png`, a 32×32
raster fallback (embedded with `include_bytes!`, served at `/favicon.png` and at
the browser's default `/favicon.ico`) for browsers that do not render SVG
favicons. Regenerate the PNG from the SVG after an artwork change — the command
is in the SVG's own comment — rather than editing it by hand.

Diagrams come from a vendored Mermaid build,
`src/web/vendor/mermaid.min.js` (version, checksum and MIT licence are in
[`src/web/vendor/README.md`](src/web/vendor/README.md)), embedded in the binary
and served at `/mermaid.js`. The client asks for it only when a rendered file
contains a ` ```mermaid ` block, draws each block from the escaped source the
server sent, and leaves the source in place whenever a diagram cannot be
drawn. The SVG Mermaid returns is scrubbed before it reaches the page (anchors
unwrapped, scripts and `on*` attributes dropped), so a diagram cannot navigate
or run code. Two CSP exceptions exist: `style-src` allows `'unsafe-inline'`,
because Mermaid writes its SVG styling as a `<style>` element and style
attributes, and `img-src` allows the viewer's own origin, because a browser
governs its favicon fetch with `img-src`; `script-src` stays `'self'` with no
inline script and no `'unsafe-eval'`, and nothing is fetched from another
origin. A diagram upgrade must keep those three properties — the commands that
check them are in the vendor README.

Memory paths are canonical: every path the CLI, the MCP tool, and the web viewer
report is relative to the memory root with `/` between segments
(`paths::key_string`), so `list`, `history`, the Files index and Reader addresses
agree on macOS, Linux and Windows. Version-store files an earlier Windows build
keyed with `\` (`%5C`) are still read from and appended to —
`versions::decode_key` normalises them — so an existing history is neither lost
nor split in two.

Writes to the version store are serialized and all-or-nothing. Each mutation
holds an exclusive advisory lock (`std::fs::File::lock` on `<store>/.lock`, which
the store scans skip because they read only `*.jsonl`), so two writers — two
servers, or a server and the CLI — cannot interleave a per-path append or a
file's read-modify-write. Within the lock, a mutation appends the record *before*
it writes the memory file and rolls the record back (truncating the store file to
its previous length) if the file write fails, so a memory file is never changed
without a record and no record is left for a change that did not land. Reads
(`view`, `history`, `search`) take no lock. The lock is an advisory `flock`, so it
is reliable only on a local filesystem; `~/.memorija` is local by default.

A file's description travels with its version records: `versions` reads the
optional `description` field, `create`/`str_replace`/`insert` write the passed
one or inherit the previous version's, and `describe` appends a content-preserving
version carrying it. The all-files index carries only each file's latest
description; the per-version descriptions live on the change feed, and the
viewer derives a file's version timeline from that feed, so unfolding makes no
per-file request.

A search result's full matching chunk travels the same way: `search::Hit`
carries the chunk and derives the short `excerpt` from it, `/api/search`
exposes both, and the viewer unfolds the chunk with the same disclosure pattern
as a timeline, so no per-result request is made.

The optional `message` field is per change and never inherited: the mutating
commands require one and write it, `describe` writes none, and the change feed
carries each version's own message to the timeline. A record written before
messages existed reads as having none, so an older store keeps working.

A file's latest version is its **highest recorded version number**, never a
position in the change feed: `recorded_at` has one-second resolution and the
memory tool records many versions inside one second, so the feed orders a shared
timestamp by descending `seq` and the Files index reduces each path to its highest
`seq` (`snapshot`'s `latest` map, the mirror of its `earliest`). The Changes row,
the Files entry, the timeline's current marker and the Reader therefore agree on
the version a file is actually at.

Every timestamp the viewer shows is built by one helper in `app.js`
(`timeNode`): it renders the relative label, keeps the exact stored timestamp on
the node as `data-at`, and sets the exact time as a tooltip. One 30-second
`setInterval` rewrites those labels' text in place as the clock moves, rather
than re-rendering the rows, so scroll position, row focus and an unfolded
timeline are never disturbed. The wire format is unchanged: `recorded_at` stays
a UTC ISO string, and the label is computed on the client from the reader's
clock.

The embedding step runs one text per ONNX session run (`search::EMBED_BATCH`).
fastembed batches up to 256 texts by default, and with this model and ONNX
Runtime each text in a batch costs on the order of a gigabyte of activations, so
one file's chunks — or the corpus on a rebuild — exhaust memory and the process
is OOM-killed. One text at a time bounds the peak and, measured here, is also
the fastest, so raising the batch buys nothing; check `maximum resident set size`
before changing it. This is what makes `memorija search` safe on a full memory
root.

The dreaming procedure is compiled into the binary (`src/dream.md`, included by
`src/dream.rs`) and served two ways: the `dream` prompt (`#[prompt_router]`) and
the `memorija://dream` resource. `rmcp` has no resource macro, so
`list_resources`/`read_resource` are hand-written and `ServerHandler::get_info`
is written by hand to advertise tools, prompts, and resources together (the
handler macros would otherwise generate `get_info` without the resources
capability). The prompt prepends a scope line when a `scope` argument is given;
the resource is always the unscoped procedure, so with no scope the two carry
the same text. The procedure names the read and write commands, forbids `delete`
and `rename` (neither records a version, and a rename detaches a file's history
from its path), and tells a run to mark a stale note in place. It is
provider-agnostic: a test rejects a small denylist of model, vendor, and harness
names.

Every text file is checked out with LF (`.gitattributes`): the binary embeds
`src/dream.md` and the web viewer's HTML, CSS and JS with `include_str!`, so a
CRLF checkout — git's `autocrlf` default on Windows — would change the text the
server serves and the bytes the tests assert on.

Specs and change history live under [`openspec/`](openspec/). See
[AGENTS.md](AGENTS.md) for the OpenSpec workflow used in this repository.

### CI and releases

`.github/workflows/ci.yml` runs on every push to `main` and every pull request:
`cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`,
the test suite on Ubuntu, macOS and Windows, and release builds for
`x86_64-unknown-linux-gnu` (on `ubuntu-24.04`; see
[Linux builds and the ONNX Runtime floor](#linux-builds-and-the-onnx-runtime-floor))
and `x86_64-pc-windows-msvc`. The Apple silicon target (`aarch64-apple-darwin`)
is exercised by the macOS test run and built by the release workflow rather than
by CI release builds. macOS is supported on Apple silicon only: Intel macOS has
no prebuilt ONNX Runtime (which the local embedding model needs) and is not
shipped. Tests that need Unix symlinks are `#[cfg(unix)]`, so the Windows run
compiles and runs everything else. The memory root is found through `$HOME`,
falling back to `%USERPROFILE%` on Windows.

To release, bump the version in `Cargo.toml`, commit, and push a tag with that
version:

```sh
git tag v0.9.0
git push origin v0.9.0
```

`.github/workflows/release.yml` refuses a tag that disagrees with the crate
version. Otherwise it builds one archive per target with the binary, `README.md`
and `LICENSE` at the top level, writes `SHA256SUMS`, smoke-tests the Linux
binary, and attaches everything to the GitHub Release for that tag. Re-running a
failed release is safe: `gh workflow run release.yml -f tag=v0.9.0` creates the
release if it is missing and uploads with `--clobber`.

### Linux builds and the ONNX Runtime floor

The local embedding model comes from `fastembed`, which links the static ONNX
Runtime that `ort-sys` downloads. That archive is built against glibc 2.38 and
GCC 13's libstdc++ (`__isoc23_strtol`, `std::string::_M_replace_cold`), so the
Linux rows pin `ubuntu-24.04`: on 22.04 the link fails with
`undefined symbol: __isoc23_strtol`. The floor is the user's too — the released
Linux binary needs glibc 2.39 and a libstdc++ from GCC 13 or newer, and
`cargo install` on an older distribution fails at link time as well. `ort-sys`
2.0.0-rc.15 is the newest published version, so there is nothing to upgrade to.
The release job's verify step asserts the built binary stays within the
documented floor, so a runner or dependency bump fails the release instead of
quietly raising it.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
