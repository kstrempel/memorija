//! The local, read-only web viewer (spec: `web-ui`).
//!
//! An axum app serving one embedded shell (Changes, Files, Reader at their
//! own addresses) plus its stylesheet and client script, and read-only JSON
//! endpoints over the shared structured store scan (design D5) and the
//! memory files (via `paths::resolve`). Nothing here can modify memory files
//! or version records.

use std::convert::Infallible;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse};
use axum::routing::get;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use tokio_stream::StreamExt;

use crate::cli;
use crate::inspect::{self, Timespan};

mod markdown;

/// How often the version store is checked for movement (design D4).
const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// The embedded shell (design D2): one document, one stylesheet, two client
/// scripts, and the vendored diagram renderer — no front-end build step.
/// `prefs.js` is the preference bootstrap loaded from `<head>`, `app.js` the
/// client router and screen renderers, and the Mermaid bundle is fetched only
/// for a file that contains a diagram (design D5).
const INDEX_HTML: &str = include_str!("index.html");
const APP_CSS: &str = include_str!("app.css");
const APP_JS: &str = include_str!("app.js");
const PREFS_JS: &str = include_str!("prefs.js");
const MERMAID_JS: &str = include_str!("vendor/mermaid.min.js");

/// The tab icon (design D1, D3): an SVG for the browsers that render SVG
/// favicons, and a 32×32 PNG for those that do not (Safari before 26). The SVG
/// is the source of truth; `favicon.png` is regenerated from it.
const FAVICON_SVG: &str = include_str!("favicon.svg");
const FAVICON_PNG: &[u8] = include_bytes!("favicon.png");

/// The viewer's Content-Security-Policy (design D2 of the web viewer, D2 of
/// `add-mermaid-diagram-rendering`, and D2 of `add-web-favicon`): assets and
/// connections from this origin only, and no inline script or event handlers.
///
/// Two relaxations are documented. `style-src` allows `'unsafe-inline'`: Mermaid
/// writes a `<style>` element and style attributes into the SVG it draws, and
/// the policy would otherwise blank the diagram (spec: `web-ui`, "Diagram
/// content cannot run code or reach the network", which keeps script
/// inline-free). `img-src` allows this origin: a browser governs its favicon
/// fetch with `img-src`, so without it the declared tab icon is blocked (spec:
/// `web-ui`, "The tab icon keeps the script policy strict"). Both are
/// same-origin only — no `data:` and no third party — and neither is a reason
/// to widen `script-src`; do not.
const CSP: &str = "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'";

/// State shared by all handlers: the memory root the viewer reads from and
/// the latest feed + index snapshot pushed by the poller (design D4).
#[derive(Clone)]
struct WebState {
    root: PathBuf,
    events: watch::Receiver<String>,
    searcher: Searcher,
}

/// A test-only fake search: `(query, scope) -> hits`.
#[cfg(test)]
type FakeSearch =
    std::sync::Arc<dyn Fn(&str, &str) -> Result<Vec<crate::search::Hit>, String> + Send + Sync>;

/// How the viewer runs a semantic search: the real local model, or a
/// deterministic fake in tests so the endpoint can be exercised without
/// loading the model.
#[derive(Clone)]
enum Searcher {
    Real,
    #[cfg(test)]
    Fake(FakeSearch),
}

impl Searcher {
    fn run(
        &self,
        root: &Path,
        query: &str,
        scope: &str,
    ) -> Result<Vec<crate::search::Hit>, String> {
        match self {
            Searcher::Real => {
                crate::search::search_with_model(root, query, scope, crate::search::DEFAULT_LIMIT)
            }
            #[cfg(test)]
            Searcher::Fake(fake) => fake(query, scope),
        }
    }
}

/// The axum app of the viewer.
pub fn app(root: PathBuf) -> Router {
    app_with(root, Searcher::Real)
}

fn app_with(root: PathBuf, searcher: Searcher) -> Router {
    // The poller's baseline is taken before the channel is created, so no
    // movement between the two can be missed.
    let initial_signal = MovementSignal::of(&root);
    let (events, receiver) = watch::channel(updates_json(&root));
    tokio::spawn(poll_store(root.clone(), initial_signal, events));
    Router::new()
        .route("/", get(shell))
        .route("/changes", get(shell))
        .route("/files", get(shell))
        .route("/search", get(shell))
        .route("/file", get(shell))
        .route("/app.css", get(app_css))
        .route("/app.js", get(app_js))
        .route("/prefs.js", get(prefs_js))
        .route("/mermaid.js", get(mermaid_js))
        .route("/favicon.svg", get(favicon_svg))
        .route("/favicon.png", get(favicon_png))
        .route("/favicon.ico", get(favicon_ico))
        .route("/api/changes", get(api_changes))
        .route("/api/files", get(api_files))
        .route("/api/search", get(api_search))
        .route("/api/file", get(api_file))
        .route("/api/events", get(api_events))
        .fallback(fallback)
        .with_state(WebState {
            root,
            events: receiver,
            searcher,
        })
}

/// A movement signal of the whole viewer surface (design D4): the version
/// store's newest modification time and total size across its JSONL files,
/// plus the memory root's top-level shape (entry count + newest mtime).
/// Cheap metadata-only reads; a recorded change always moves the store pair,
/// and a file created or removed without a record still moves the root pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MovementSignal {
    store_mtime: u128,
    store_size: u64,
    root_entries: u64,
    root_mtime: u128,
}

impl MovementSignal {
    fn of(root: &Path) -> Self {
        let (store_mtime, store_size) = store_signal(&crate::versions::store_dir(root));
        let (root_entries, root_mtime) = root_signal(root);
        Self {
            store_mtime,
            store_size,
            root_entries,
            root_mtime,
        }
    }
}

fn store_signal(store: &Path) -> (u128, u64) {
    let mut newest_mtime = 0u128;
    let mut total_size = 0u64;
    if let Ok(entries) = std::fs::read_dir(store) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.extension().is_some_and(|ext| ext == "jsonl") {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            total_size += meta.len();
            if let Some(nanos) = mtime_nanos(&meta) {
                newest_mtime = newest_mtime.max(nanos);
            }
        }
    }
    (newest_mtime, total_size)
}

/// The memory root's recursive metadata shape: total visible entry count and
/// newest modification time across all files and subdirectories (symlinks and
/// hidden entries skipped, matching `walk_files`).
fn root_signal(root: &Path) -> (u64, u128) {
    fn walk(dir: &Path, entries_count: &mut u64, newest_mtime: &mut u128) {
        let Ok(dir_entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in dir_entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            *entries_count += 1;
            if let Some(nanos) = mtime_nanos(&meta) {
                *newest_mtime = (*newest_mtime).max(nanos);
            }
            if meta.is_dir() {
                walk(&path, entries_count, newest_mtime);
            }
        }
    }

    let mut entries = 0u64;
    let mut newest_mtime = 0u128;
    walk(root, &mut entries, &mut newest_mtime);
    (entries, newest_mtime)
}

fn mtime_nanos(meta: &std::fs::Metadata) -> Option<u128> {
    meta.modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .map(|since_epoch| since_epoch.as_nanos())
}

/// The current feed plus the all-files index as the SSE event payload: the
/// same JSON shapes `GET /api/changes` and `GET /api/files` return, or an
/// error object the page can show.
fn updates_json(root: &Path) -> String {
    match inspect::scan_changes(root, Some(&Timespan::All)) {
        Ok(changes) => {
            let (changes, files) = snapshot(root, &changes);
            serde_json::to_string(&UpdatesResponse { changes, files })
                .expect("UpdatesResponse serializes as JSON")
        }
        Err(message) => serde_json::to_string(&ErrorResponse { error: message })
            .expect("ErrorResponse serializes as JSON"),
    }
}

/// The ~1s poll (design D4): emit the latest feed and index whenever the
/// store or the root's shape moves. Runs for the server's lifetime; a scan
/// error still updates the watchers so the page can show it.
async fn poll_store(root: PathBuf, mut signal: MovementSignal, events: watch::Sender<String>) {
    loop {
        tokio::time::sleep(POLL_INTERVAL).await;
        let next = MovementSignal::of(&root);
        if next == signal {
            continue;
        }
        signal = next;
        let _ = events.send(updates_json(&root));
    }
}

/// Run the `web` subcommand: resolve the memory root (never creating it — a
/// fresh machine shows the empty state), bind, and serve until interrupted.
pub async fn run_web(
    cli_root: Option<&Path>,
    args: &cli::WebArgs,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = crate::root::resolve_with(cli_root)?;
    eprintln!("memorija: memory root: {}", root.display());
    if !args.host.is_loopback() {
        eprintln!(
            "Warning: the web viewer has no authentication and is listening on a non-loopback address ({}); anyone who can reach this address can read your memory files",
            args.host
        );
    }
    let address = SocketAddr::new(args.host, args.port);
    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => return Err(format!("cannot bind {address}: {error}").into()),
    };
    let url = format!("http://{}/", display_host(args.host, args.port));
    eprintln!("memorija: web viewer at {url}");
    if !args.no_open {
        open_browser(&url);
    }
    let router = app(root);
    axum::serve(listener, router).await?;
    eprintln!("memorija: web viewer stopped");
    Ok(())
}

/// Host as it appears in a URL: bracketed for IPv6.
fn display_host(host: IpAddr, port: u16) -> String {
    match host {
        IpAddr::V4(ip) => format!("{ip}:{port}"),
        IpAddr::V6(ip) => format!("[{ip}]:{port}"),
    }
}

/// Open `url` in the system's default browser (design D7): spawn the
/// platform opener. Failure is non-fatal — the URL is printed regardless.
fn open_browser(url: &str) {
    let command = if cfg!(target_os = "macos") {
        std::process::Command::new("/usr/bin/open")
    } else if cfg!(target_os = "windows") {
        let mut command = std::process::Command::new("cmd");
        command.args(["/c", "start", ""]);
        command
    } else {
        std::process::Command::new("xdg-open")
    };
    open_with(command, url);
}

/// Spawn `command` pointed at `url`, reporting a failed spawn without
/// stopping the server (the URL is printed regardless).
fn open_with(mut command: std::process::Command, url: &str) {
    command.arg(url);
    if let Err(error) = command.spawn() {
        eprintln!("memorija: could not open the browser: {error}");
    }
}

/// `GET /api/events`: the live-update stream (design D4). Yields the current
/// feed plus the all-files index immediately on connect, then a fresh pair
/// each time the poller detects movement (in the store or the root's shape).
/// `EventSource` in the page reconnects on its own if the stream drops.
async fn api_events(
    State(state): State<WebState>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let updates = tokio_stream::wrappers::WatchStream::new(state.events.clone());
    let events = updates.map(|feed| Ok(Event::default().event("changes").data(feed)));
    Sse::new(events).keep_alive(KeepAlive::default())
}

/// The shell document for every screen address (design D1): the client reads
/// `location` and renders the matching screen.
async fn shell() -> axum::response::Response {
    // Defense in depth (design D2): assets come from this origin only, and
    // no inline script or event handler can run; inline style is allowed
    // solely because Mermaid writes its SVG's styling that way (see `CSP`).
    // `no-cache` keeps a rebuilt binary from serving a stale shell whose
    // markup predates its assets.
    let mut response = Html(INDEX_HTML).into_response();
    response.headers_mut().insert(
        "Content-Security-Policy",
        axum::http::HeaderValue::from_static(CSP),
    );
    response.headers_mut().insert(
        "Cache-Control",
        axum::http::HeaderValue::from_static("no-cache"),
    );
    response
}

/// `GET /app.css`: the embedded stylesheet, served from the same origin.
async fn app_css() -> axum::response::Response {
    asset_response(APP_CSS, "text/css; charset=utf-8")
}

/// `GET /app.js`: the embedded client script, served from the same origin.
async fn app_js() -> axum::response::Response {
    asset_response(APP_JS, "text/javascript; charset=utf-8")
}

/// `GET /prefs.js`: the embedded preference bootstrap, served from the same
/// origin so the strict CSP keeps working (design D3, D6).
async fn prefs_js() -> axum::response::Response {
    asset_response(PREFS_JS, "text/javascript; charset=utf-8")
}

/// `GET /mermaid.js`: the vendored Mermaid bundle that draws diagrams in the
/// Reader (design D1, D5). Same origin, so `script-src 'self'` covers it; the
/// client asks for it only when a rendered file actually contains a diagram.
async fn mermaid_js() -> axum::response::Response {
    asset_response(MERMAID_JS, "text/javascript; charset=utf-8")
}

/// `GET /favicon.svg`: the tab icon (design D1, D3), served from this origin so
/// `img-src 'self'` covers it and the tab is recognizable.
async fn favicon_svg() -> axum::response::Response {
    asset_response(FAVICON_SVG, "image/svg+xml")
}

/// `GET /favicon.png`: the raster tab icon for a browser that does not render an
/// SVG favicon (design D3), served from this origin.
async fn favicon_png() -> axum::response::Response {
    asset_response_bytes(FAVICON_PNG, "image/png")
}

/// `GET /favicon.ico`: the browser's default icon probe (design D5) — the same
/// PNG bytes, not the shell this path used to fall through to.
async fn favicon_ico() -> axum::response::Response {
    asset_response_bytes(FAVICON_PNG, "image/png")
}

/// An embedded text asset with its content type, and `no-cache` so a rebuilt
/// binary never serves a stale asset from the browser cache (design D2).
fn asset_response(body: &'static str, content_type: &'static str) -> axum::response::Response {
    asset_response_bytes(body.as_bytes(), content_type)
}

/// An embedded binary asset with its content type, and `no-cache` so a rebuilt
/// binary never serves a stale asset from the browser cache (design D2, D6).
fn asset_response_bytes(
    body: &'static [u8],
    content_type: &'static str,
) -> axum::response::Response {
    let mut response = axum::response::Response::new(axum::body::Body::from(body));
    let headers = response.headers_mut();
    headers.insert(
        "Content-Type",
        axum::http::HeaderValue::from_static(content_type),
    );
    headers.insert(
        "Cache-Control",
        axum::http::HeaderValue::from_static("no-cache"),
    );
    response
}

/// Every other path (design D1, D10): redirect paths that resolve safely to
/// an existing file under the memory root to the Reader, return a plain JSON
/// 404 for unknown API paths so a typo never masquerades as a page, and serve
/// the shell for everything else so the client renders its not-found screen.
async fn fallback(State(state): State<WebState>, uri: axum::http::Uri) -> axum::response::Response {
    let path = uri.path();
    if path == "/api" || path.starts_with("/api/") {
        return api_error(StatusCode::NOT_FOUND, format!("No API endpoint at {path}"))
            .into_response();
    }
    if let Ok(decoded) = percent_encoding::percent_decode_str(path).decode_utf8()
        && let Ok(resolved) = crate::paths::resolve(&state.root, &decoded)
        && !resolved.is_root
        && resolved.path.is_file()
        && let Ok(key) = crate::ops::rel_key(&state.root, &resolved)
    {
        let target = format!(
            "/file?path={}",
            percent_encoding::utf8_percent_encode(&key, markdown::PATH_ENCODE)
        );
        return axum::response::Redirect::to(&target).into_response();
    }
    shell().await
}

#[derive(Serialize)]
struct ChangesResponse {
    changes: Vec<FeedEntry>,
}

#[derive(Serialize)]
struct UpdatesResponse {
    changes: Vec<FeedEntry>,
    files: Vec<FileEntry>,
}

#[derive(Serialize)]
struct FilesResponse {
    files: Vec<FileEntry>,
}

/// One row of the Changes feed (design D2): a recorded change carries its
/// per-path sequence, while a `new` entry for a memory file the store has no
/// record of carries `null` and the cause `new`.
#[derive(Serialize)]
struct FeedEntry {
    recorded_at: String,
    path: String,
    cause: String,
    added: usize,
    removed: usize,
    seq: Option<u64>,
    /// The file's current description, when it has one (design D1). Every row
    /// for a file shows the same, current value — the one the Files screen
    /// shows — and a `new` entry (a file with no record) carries `null`.
    description: Option<String>,
    /// The description in effect at this version, when the file has one (design
    /// D2): the per-version value the unfolded timeline shows, distinct from
    /// the file's current `description` above.
    version_description: Option<String>,
    /// Whether this version changed the file's description (design D2), so a
    /// timeline row shows the description only where it moved.
    description_changed: bool,
    /// What this change did, when its record carries a message (design D2),
    /// shown on the unfolded timeline's row and in its tooltip.
    message: Option<String>,
}

/// One memory file in the all-files index (design D4): its path, line count,
/// latest recorded version, the time of that version's record, and its created
/// date. `lines` is `null` for an unreadable or non-text file; version, times
/// and created date are `null` when the file has no recorded history and the
/// filesystem reports no date.
#[derive(Serialize)]
struct FileEntry {
    path: String,
    lines: Option<usize>,
    latest_version: Option<u64>,
    last_changed: Option<String>,
    created: Option<String>,
    /// The file's current description, when it has one.
    description: Option<String>,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

type ApiResult<T> = Result<(StatusCode, Json<T>), (StatusCode, Json<ErrorResponse>)>;

fn api_error(status: StatusCode, message: String) -> (StatusCode, Json<ErrorResponse>) {
    (status, Json(ErrorResponse { error: message }))
}

/// `GET /api/changes`: the changes feed, newest first (design D1, D5). The
/// recorded changes plus a `new` entry for every memory file the store has no
/// record of. An empty or fresh machine returns an empty list, never an error.
async fn api_changes(State(state): State<WebState>) -> ApiResult<ChangesResponse> {
    let changes = match inspect::scan_changes(&state.root, Some(&Timespan::All)) {
        Ok(changes) => changes,
        Err(message) => return Err(api_error(StatusCode::INTERNAL_SERVER_ERROR, message)),
    };
    let (changes, _) = snapshot(&state.root, &changes);
    Ok((StatusCode::OK, Json(ChangesResponse { changes })))
}

#[derive(Deserialize)]
struct FileQuery {
    path: String,
    /// Optional recorded version; absent means the file's current content.
    version: Option<String>,
    /// The Reader's origin (`files` or `changes`); a rewritten document link
    /// carries it so the back link keeps its list (design D5).
    from: Option<String>,
}

/// The Changes feed and the all-files index from one scan (design D1, D3, D4):
/// the recorded changes mapped into feed entries, one `new` entry for every
/// memory file the store has no record of, and every memory file with its
/// metadata. The root is walked once, so both surfaces agree.
///
/// The latest version per path is its **highest** recorded sequence, and its
/// first version its smallest, each reduced over the scan rather than read from
/// the scan's order (design D2): `recorded_at` has one-second resolution, so a
/// file's newest versions can share a second and the scan's first record is not
/// reliably its latest. Line counts and created dates read each file once;
/// symlinks are never followed, so no content or metadata beyond the root is
/// read.
fn snapshot(root: &Path, changes: &[inspect::ChangeRecord]) -> (Vec<FeedEntry>, Vec<FileEntry>) {
    // The largest sequence per path is the file's latest version.
    let mut latest: std::collections::HashMap<&str, (u64, &str)> = std::collections::HashMap::new();
    // The smallest sequence per path is the file's first recorded version.
    let mut earliest: std::collections::HashMap<&str, (u64, &str)> =
        std::collections::HashMap::new();
    // The description in effect at the latest version, keyed by path.
    let mut descriptions: std::collections::HashMap<&str, Option<String>> =
        std::collections::HashMap::new();
    for change in changes {
        latest
            .entry(change.path.as_str())
            .and_modify(|entry| {
                if change.seq > entry.0 {
                    *entry = (change.seq, change.recorded_at.as_str());
                }
            })
            .or_insert((change.seq, change.recorded_at.as_str()));
        earliest
            .entry(change.path.as_str())
            .and_modify(|entry| {
                if change.seq < entry.0 {
                    *entry = (change.seq, change.recorded_at.as_str());
                }
            })
            .or_insert((change.seq, change.recorded_at.as_str()));
        descriptions
            .entry(change.path.as_str())
            .or_insert_with(|| change.description.clone());
    }

    let mut feed: Vec<FeedEntry> = changes
        .iter()
        .map(|change| FeedEntry {
            recorded_at: change.recorded_at.clone(),
            path: change.path.clone(),
            cause: change.cause.clone(),
            added: change.added,
            removed: change.removed,
            seq: Some(change.seq),
            // The description in effect at the latest version, already gathered
            // for the Files index, so the feed and the index agree (design D1).
            description: descriptions.get(change.path.as_str()).cloned().flatten(),
            // The record's own description and whether it moved, for the
            // unfolded timeline (design D2).
            version_description: change.description.clone(),
            description_changed: change.description_changed,
            message: change.message.clone(),
        })
        .collect();

    // A nonexistent root (fresh machine) is the empty-index case, not an
    // error; everything the walker sees is already inside the canonical root.
    let Ok(canon) = root.canonicalize() else {
        sort_feed(&mut feed);
        return (feed, Vec::new());
    };
    let mut paths = Vec::new();
    walk_files(&canon, &canon, &mut paths);
    paths.sort();

    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        let full = canon.join(&path);
        let lines = line_count(&full);
        let latest_entry = latest.get(path.as_str());
        let fs_created = file_created_stamp(&full);
        // A recorded file's creation is its first version; otherwise the
        // filesystem's creation time, when it reports one.
        let created = earliest
            .get(path.as_str())
            .map(|(_, at)| (*at).to_string())
            .or_else(|| fs_created.clone());
        // A memory file the store has no record of joins the feed as `new`,
        // dated from the filesystem (design D3).
        if latest_entry.is_none()
            && let Some(at) = fs_created
        {
            feed.push(FeedEntry {
                recorded_at: at,
                path: path.clone(),
                cause: "new".to_string(),
                added: lines.unwrap_or(0),
                removed: 0,
                seq: None,
                // A file with no record carries no description.
                description: None,
                version_description: None,
                description_changed: false,
                // A `new` entry has no recorded change, so no message.
                message: None,
            });
        }
        files.push(FileEntry {
            lines,
            latest_version: latest_entry.map(|(seq, _)| *seq),
            last_changed: latest_entry.map(|(_, at)| (*at).to_string()),
            created,
            description: descriptions.get(path.as_str()).cloned().flatten(),
            path,
        });
    }
    sort_feed(&mut feed);
    (feed, files)
}

/// Order the feed newest first: by `recorded_at` descending, ties on path, and
/// within one timestamp the **highest version first** (design D1). `recorded_at`
/// has one-second resolution, so a file's newest versions routinely share a
/// second; ordering that second by descending `seq` is what makes "newest first"
/// true there and what lets a consumer read a path's first record as its latest.
fn sort_feed(feed: &mut [FeedEntry]) {
    feed.sort_by(|a, b| {
        b.recorded_at
            .cmp(&a.recorded_at)
            .then_with(|| a.path.cmp(&b.path))
            .then_with(|| b.seq.cmp(&a.seq))
    });
}

/// A file's created date from the filesystem (design D4): its creation time
/// when the platform reports one, otherwise its last-modified time. `None`
/// only when neither is available.
fn created_stamp(
    created: Option<std::time::SystemTime>,
    modified: Option<std::time::SystemTime>,
) -> Option<String> {
    let at = created.or(modified)?;
    let secs = at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
    Some(crate::versions::format_utc(secs))
}

/// The created date of a memory file (design D4). A symlink or any other
/// non-regular file is `None`, matching its unknown line count, so no metadata
/// beyond the root is read.
fn file_created_stamp(path: &Path) -> Option<String> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    created_stamp(meta.created().ok(), meta.modified().ok())
}

/// The line count of a memory file, or `None` when it is not a readable text
/// file. A symlink is `None` too: its target may live outside the root.
fn line_count(path: &Path) -> Option<usize> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return None;
    }
    std::fs::read_to_string(path)
        .ok()
        .map(|content| content.lines().count())
}

/// Recursive read of `dir`, collecting memory files as relative keys (design
/// D2). Skips hidden entries and the version-store directory. Symlinks are
/// never followed — `DirEntry::metadata` is link-only — so a link pointing
/// outside the root is listed by its in-root path alone, and no path or
/// content beyond the root is ever read.
fn walk_files(root: &Path, dir: &Path, files: &mut Vec<String>) {
    let store = crate::versions::store_dir(root);
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let path = entry.path();
        if path == store {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if meta.is_dir() {
            walk_files(root, &path, files);
        } else {
            let target = crate::paths::Target {
                path,
                is_root: false,
            };
            if let Ok(rel) = crate::ops::rel_key(root, &target) {
                files.push(rel);
            }
        }
    }
}

#[derive(Serialize)]
struct FileResponse {
    /// The path as the page should keep addressing it (`/file?path=…`).
    path: String,
    /// The version rendered: the requested record's seq, or the latest
    /// recorded seq for the current content (`null` without history).
    version: Option<u64>,
    /// The latest recorded version of the file, if it has one.
    latest_version: Option<u64>,
    /// Whether the rendered content is the file's current content and latest
    /// recorded version (design D4).
    is_current: bool,
    /// The line count of the content actually returned: the live file or the
    /// chosen record (design D7).
    lines: usize,
    /// The content rendered from markdown into HTML (design D2).
    html: String,
    /// The raw markdown of the content actually returned, for the Reader's
    /// copy control (design D1 of `add-reader-copy-markdown`): the exact
    /// source, never reconstructed from `html`.
    markdown: String,
    /// The description in effect for the shown version, when the file has one.
    description: Option<String>,
    /// The file's version timeline, oldest first (design D8).
    history: Vec<HistoryEntry>,
}

/// One entry of the Reader's version strip (design D4, D8): the record plus
/// its `+N -M` line-count summary against the previous version.
#[derive(Serialize)]
struct HistoryEntry {
    seq: u64,
    recorded_at: String,
    cause: String,
    added: usize,
    removed: usize,
}

/// The version timeline of one file, oldest first, with diff counts against
/// the previous record (design D4).
fn history_of(records: &[crate::versions::Record]) -> Vec<HistoryEntry> {
    records
        .iter()
        .enumerate()
        .map(|(index, record)| {
            let previous = if index == 0 {
                ""
            } else {
                records[index - 1].content.as_str()
            };
            let (added, removed) = crate::ops::diff_counts(previous, &record.content);
            HistoryEntry {
                seq: record.seq,
                recorded_at: record.recorded_at.clone(),
                cause: record.cause.clone(),
                added,
                removed,
            }
        })
        .collect()
}

/// `GET /api/files`: the all-files index (design D1, D4) — every memory file
/// in the root with its line count, latest version, created date, and last
/// change, sorted by path, regardless of recorded changes. A nonexistent root
/// returns an empty list, never an error.
async fn api_files(State(state): State<WebState>) -> ApiResult<FilesResponse> {
    let changes = match inspect::scan_changes(&state.root, Some(&Timespan::All)) {
        Ok(changes) => changes,
        Err(message) => return Err(api_error(StatusCode::INTERNAL_SERVER_ERROR, message)),
    };
    let (_, files) = snapshot(&state.root, &changes);
    Ok((StatusCode::OK, Json(FilesResponse { files })))
}

#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    /// Optional scope: only files at or under this path.
    path: Option<String>,
}

#[derive(Serialize)]
struct SearchHit {
    path: String,
    score: f32,
    start_line: usize,
    end_line: usize,
    excerpt: String,
    /// The full text of the matching chunk, so the viewer can unfold it.
    chunk: String,
}

#[derive(Serialize)]
struct SearchResponse {
    query: String,
    results: Vec<SearchHit>,
}

/// `GET /api/search?q=…[&path=…]`: memory files matching the query by meaning,
/// ranked, each with an excerpt and the full matching chunk (spec: `web-ui` —
/// Viewer offers semantic search). The index is refreshed and the model loaded
/// on demand, which can
/// take a while on first use; the client shows a "preparing" state meanwhile.
/// A missing query is a clear 400. Nothing here changes a memory file or a
/// version record.
async fn api_search(
    State(state): State<WebState>,
    Query(query): Query<SearchQuery>,
) -> ApiResult<SearchResponse> {
    let q = query.q.trim().to_string();
    if q.is_empty() {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "a query is required".to_string(),
        ));
    }
    let scope = query.path.unwrap_or_default();
    let root = state.root.clone();
    let searcher = state.searcher.clone();
    let asked = q.clone();
    let hits = tokio::task::spawn_blocking(move || searcher.run(&root, &asked, &scope))
        .await
        .map_err(|e| {
            api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("the search task failed: {e}"),
            )
        })?;
    match hits {
        Ok(hits) => Ok((
            StatusCode::OK,
            Json(SearchResponse {
                query: q,
                results: hits
                    .into_iter()
                    .map(|hit| SearchHit {
                        path: hit.path,
                        score: hit.score,
                        start_line: hit.start_line,
                        end_line: hit.end_line,
                        excerpt: hit.excerpt,
                        chunk: hit.chunk,
                    })
                    .collect(),
            }),
        )),
        Err(message) => Err(api_error(StatusCode::INTERNAL_SERVER_ERROR, message)),
    }
}

/// `GET /api/file?path=…[&version=…]`: one memory file rendered as HTML, with
/// its latest recorded version and version timeline (design D4). Without
/// `version` the current content is rendered; with it, that record's content.
/// The path goes through the same `paths::resolve` sandbox as every other
/// surface (design D6), so traversal and symlink escapes are refused, a
/// missing file is a clear 404, and an unknown version a clear 400 naming the
/// available range.
async fn api_file(
    State(state): State<WebState>,
    Query(query): Query<FileQuery>,
) -> ApiResult<FileResponse> {
    let target = match crate::paths::resolve(&state.root, &query.path) {
        Ok(target) => target,
        Err(message) => return Err(api_error(StatusCode::BAD_REQUEST, message)),
    };
    if target.is_root {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            format!(
                "The path {} is the memory root itself; pick a memory file",
                query.path
            ),
        ));
    }
    let meta = match std::fs::symlink_metadata(&target.path) {
        Ok(meta) => meta,
        Err(_) => {
            return Err(api_error(
                StatusCode::NOT_FOUND,
                format!("The path {} does not exist", query.path),
            ));
        }
    };
    if meta.is_dir() {
        return Err(api_error(
            StatusCode::NOT_FOUND,
            format!("The path {} is a directory; pick a memory file", query.path),
        ));
    }
    let rel = crate::ops::rel_key(&state.root, &target)
        .map_err(|message| api_error(StatusCode::INTERNAL_SERVER_ERROR, message))?;
    // A rewritten document link carries the Reader's origin so its back link
    // keeps the list it came from (design D5); anything unexpected is
    // `changes`, the Reader's own default.
    let from = match query.from.as_deref() {
        Some("files") => "files",
        Some("search") => "search",
        _ => "changes",
    };
    let store = crate::versions::store_dir(&state.root);
    let records = crate::versions::read(&store, &rel)
        .map_err(|message| api_error(StatusCode::INTERNAL_SERVER_ERROR, message))?;
    let latest_version = records.last().map(|record| record.seq);
    let history = history_of(&records);

    let (version, is_current, lines, html, markdown, description) = match query.version.as_deref() {
        None => {
            let content = std::fs::read_to_string(&target.path).map_err(|error| {
                api_error(
                    StatusCode::NOT_FOUND,
                    format!(
                        "The path {} is not a readable text file: {error}",
                        query.path
                    ),
                )
            })?;
            (
                latest_version,
                true,
                content.lines().count(),
                markdown::render(&content, &state.root, &rel, from),
                content,
                records.last().and_then(|record| record.description.clone()),
            )
        }
        Some(raw) => {
            let version: i64 = raw.trim().parse().map_err(|_| {
                api_error(
                    StatusCode::BAD_REQUEST,
                    format!("Error: `{raw}` is not a version number"),
                )
            })?;
            let record = crate::ops::record_at(&store, &state.root, &query.path, &target, version)
                .map_err(|message| api_error(StatusCode::BAD_REQUEST, message))?;
            let description = record.description.clone();
            (
                Some(record.seq),
                Some(record.seq) == latest_version,
                record.content.lines().count(),
                markdown::render(&record.content, &state.root, &rel, from),
                record.content,
                description,
            )
        }
    };
    Ok((
        StatusCode::OK,
        Json(FileResponse {
            path: rel,
            version,
            latest_version,
            is_current,
            lines,
            html,
            markdown,
            description,
            history,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::time::Duration;

    use crate::root;
    use crate::testutil::temp_dir;

    /// Serve the app on a random loopback port; returns the port.
    async fn spawn_app(root: PathBuf) -> u16 {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            axum::serve(listener, app(root)).await.unwrap();
        });
        port
    }

    /// Serve the app with a fake searcher, so the search endpoint is exercised
    /// without loading the real model.
    async fn spawn_app_with(root: PathBuf, searcher: Searcher) -> u16 {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            axum::serve(listener, app_with(root, searcher))
                .await
                .unwrap();
        });
        port
    }

    /// A fake searcher returning one hit built from the query.
    fn one_hit_searcher() -> Searcher {
        Searcher::Fake(std::sync::Arc::new(|query, _scope| {
            Ok(vec![crate::search::Hit {
                path: "deploy.md".to_string(),
                score: 0.9,
                start_line: 1,
                end_line: 2,
                excerpt: format!("how to {query}"),
                chunk: format!("how to {query}"),
            }])
        }))
    }

    /// A blocking HTTP GET over a raw TCP connection (no client dependency).
    /// The server closes the connection (`Connection: close`), which ends
    /// the read.
    fn raw_get(port: u16, path: &str) -> String {
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut raw = String::new();
        stream.read_to_string(&mut raw).unwrap();
        raw
    }

    /// A raw response's status, headers, and body.
    fn split_response(raw: &str) -> (u16, String, String) {
        let (head, body) = raw.split_once("\r\n\r\n").expect("headers and body");
        let status: u16 = head
            .split_whitespace()
            .nth(1)
            .expect("a status line")
            .parse()
            .expect("a numeric status");
        (status, head.to_string(), body.to_string())
    }

    /// One header's value from a raw response, case-insensitively.
    fn header_value(raw: &str, name: &str) -> Option<String> {
        let (_, head, _) = split_response(raw);
        head.lines().skip(1).find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.trim()
                .eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
    }

    /// One header's value from a response's header block, case-insensitively.
    fn header_in(head: &str, name: &str) -> Option<String> {
        head.lines().skip(1).find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.trim()
                .eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
    }

    /// A blocking HTTP GET returning the status, the header block as text, and
    /// the raw body bytes, so a binary asset survives the round trip.
    fn http_get_bytes(port: u16, path: &str) -> (u16, String, Vec<u8>) {
        let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        write!(
            stream,
            "GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).unwrap();
        let split = raw
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("headers and body");
        let head = String::from_utf8(raw[..split].to_vec()).expect("a text header block");
        let status: u16 = head
            .split_whitespace()
            .nth(1)
            .expect("a status line")
            .parse()
            .expect("a numeric status");
        (status, head, raw[split + 4..].to_vec())
    }

    /// A blocking HTTP GET returning the status and body.
    fn http_get(port: u16, path: &str) -> (u16, String) {
        let (status, _, body) = split_response(&raw_get(port, path));
        (status, body)
    }

    /// Seed the store with records at fixed, distinct timestamps (written
    /// directly, like the `inspect` tests, for deterministic ordering).
    fn seed_store(root: &std::path::Path, records: &[(&str, u64, &str, &str, &str)]) {
        let store = crate::versions::store_dir(root);
        std::fs::create_dir_all(&store).unwrap();
        let mut by_path: std::collections::BTreeMap<&str, Vec<String>> = Default::default();
        for (path, seq, content, cause, at) in records {
            by_path.entry(path).or_default().push(
                serde_json::json!({
                    "path": path, "seq": seq, "content": content,
                    "cause": cause, "recorded_at": at,
                })
                .to_string(),
            );
        }
        for (path, lines) in by_path {
            std::fs::write(
                store.join(format!("{}.jsonl", crate::versions::encode_key(path))),
                lines.join("\n") + "\n",
            )
            .unwrap();
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn every_screen_address_serves_the_shell_with_a_tight_csp() {
        let root = root::root_in(&temp_dir("web-shell"));
        let port = spawn_app(root).await;

        for path in [
            "/",
            "/dream",
            "/changes",
            "/files",
            "/file",
            "/not-a-screen",
        ] {
            let raw = raw_get(port, path);
            let (status, _, body) = split_response(&raw);
            assert_eq!(status, 200, "{path}: {body}");
            assert!(
                body.contains("<!DOCTYPE html"),
                "{path} returns the document: {body}"
            );
            assert!(
                body.contains("/app.css") && body.contains("/app.js") && body.contains("/prefs.js"),
                "{path} references the split assets: {body}"
            );
            // The shell declares the tab icon from this origin (spec: `web-ui`,
            // "Viewer declares a tab icon"): an SVG with a raster fallback, and
            // no third-party host.
            assert!(
                body.contains(
                    r#"<link rel="icon" type="image/svg+xml" sizes="any" href="/favicon.svg">"#
                ) && body.contains(
                    r#"<link rel="icon" type="image/png" sizes="32x32" href="/favicon.png">"#
                ),
                "{path} declares the tab icon: {body}"
            );
            for icon in body.lines().filter(|line| line.contains(r#"rel="icon""#)) {
                assert!(
                    icon.contains(r#"href="/"#) && !icon.contains("://"),
                    "{path} points the icon at its own origin: {icon}"
                );
            }
            // The header navigation offers the navigable screens only: the
            // Reader is a detail view reached from a row, not a tab, and the
            // Dream screen is the first entry (design D1).
            assert!(
                body.contains(r#"data-screen="dream""#)
                    && body.contains(r#"data-screen="changes""#)
                    && body.contains(r#"data-screen="files""#)
                    && body.contains(r#"data-screen="search""#)
                    && !body.contains(r#"data-screen="file""#),
                "{path} navigates Dream, Changes, Files, and Search with no Reader entry: {body}"
            );
            // The header also offers the shortcuts help, and its dialog is
            // served closed carrying the full key list (design D6, D7).
            assert!(
                body.contains(r#"aria-label="Keyboard shortcuts""#)
                    && body.contains(r#"id="shortcuts-open""#),
                "{path} carries the shortcuts control: {body}"
            );
            let shortcuts = body.find("<dialog class=\"shortcuts\"").unwrap_or_else(|| {
                panic!("{path} serves the shortcuts dialog: {body}");
            });
            assert!(
                body.contains("Keyboard shortcuts")
                    && body.contains("data-shortcuts-close")
                    && body.contains(">Esc<"),
                "{path} fills the shortcuts dialog: {body}"
            );
            for key in [
                ">/<", ">1<", ">2<", ">c<", ">&darr;<", ">&uarr;<", ">&larr;<", ">&rarr;<", ">s<",
                ">?<", ">Space<",
            ] {
                assert!(
                    body.contains(key),
                    "{path} lists the shortcut `{key}`: {body}"
                );
            }
            let shortcuts_tag_end =
                shortcuts + body[shortcuts..].find('>').expect("a shortcuts start tag");
            let shortcuts_start = &body[shortcuts..shortcuts_tag_end];
            assert!(
                !shortcuts_start.contains(" open"),
                "{path} serves the shortcuts dialog closed: {shortcuts_start}"
            );
            // The settings control and its dialog are part of the shared shell
            // on every screen, and the dialog is closed in the served markup so
            // it stays out of the way without JavaScript (design D1, D2).
            assert!(
                body.contains(r#"aria-label="Settings""#)
                    && body.contains(r#"aria-haspopup="dialog""#),
                "{path} carries the settings control: {body}"
            );
            let dialog = body.find("<dialog class=\"settings\"").unwrap_or_else(|| {
                panic!("{path} serves the settings dialog: {body}");
            });
            assert!(
                body.contains(r#"id="settings-title""#)
                    && body.contains("Appearance")
                    && body.contains("Page width")
                    && body.contains("data-settings-close"),
                "{path} fills the settings dialog: {body}"
            );
            // Served closed: the opening tag carries no `open` attribute, so
            // the dialog stays out of the way without JavaScript.
            let tag_end = dialog + body[dialog..].find('>').expect("a dialog start tag");
            let start_tag = &body[dialog..tag_end];
            assert!(
                !start_tag.contains(" open"),
                "{path} serves the dialog closed: {start_tag}"
            );
            // Both settings live inside the dialog, not in the header, and the
            // appearance choice is a labelled three-segment control named by
            // its legend - no separate status readout (design D3).
            assert!(
                body.contains(r#"<legend class="settings-label">Appearance</legend>"#)
                    && body.contains("<span>Light</span>")
                    && body.contains("<span>Dark</span>")
                    && body.contains("<span>System</span>")
                    && !body.contains("THEME:")
                    && !body.contains(r#"id="theme-label""#),
                "{path} carries the labelled appearance control: {body}"
            );
            let settings_group = body
                .find("settings-label\">Appearance")
                .expect("an appearance group");
            let close = body.find("data-settings-close").expect("a close control");
            assert!(
                dialog < settings_group && dialog < close,
                "{path} keeps the appearance control inside the dialog: {body}"
            );
            assert!(
                !body[..dialog].contains("data-theme-choice"),
                "{path} keeps the appearance controls out of the header: {body}"
            );
            // The width control is a range inside the dialog with a name and a
            // spoken value, beside a visible readout and its end labels
            // (design D5).
            assert!(
                body.contains(r#"type="range""#)
                    && body.contains(r#"aria-label="Page width""#)
                    && body.contains(r#"aria-valuetext="55% of the window""#)
                    && body.contains(r#"id="width-value""#)
                    && body.contains(">40%<")
                    && body.contains(">100%<"),
                "{path} carries the page-width control: {body}"
            );
            let width_control = body.find(r#"id="page-width""#).expect("the width control");
            assert!(
                dialog < width_control,
                "{path} keeps the width control inside the dialog: {body}"
            );
            let csp = header_value(&raw, "content-security-policy").expect("a CSP header");
            // Two documented relaxations: styles, because Mermaid writes its
            // SVG's styling inline, and images from this origin, because a
            // browser governs its favicon fetch with `img-src` (design D2 of
            // the web viewer and of `add-web-favicon`). Script stays
            // same-origin and inline-free on every screen.
            assert_eq!(
                csp,
                "default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'",
                "{path} carries the tightened policy"
            );
            let directives: std::collections::HashMap<&str, &str> = csp
                .split(';')
                .filter_map(|directive| directive.trim().split_once(' '))
                .collect();
            assert_eq!(
                directives.get("script-src"),
                Some(&"'self'"),
                "{path} allows script only from this origin: {csp}"
            );
            assert_eq!(
                directives.get("img-src"),
                Some(&"'self'"),
                "{path} allows images only from this origin: {csp}"
            );
            assert_eq!(
                directives.get("connect-src"),
                Some(&"'self'"),
                "{path} connects only to this origin: {csp}"
            );
            assert_eq!(
                directives.get("default-src"),
                Some(&"'none'"),
                "{path} allows nothing by default: {csp}"
            );
            assert!(
                !csp.contains("unsafe-eval") && !csp.contains("script-src 'self' 'unsafe-inline'"),
                "{path} must not execute inline or evaluated script: {csp}"
            );
            assert_eq!(
                header_value(&raw, "cache-control").as_deref(),
                Some("no-cache"),
                "{path} must not be cached across rebuilds"
            );
        }

        // An unknown API path stays a JSON 404, never the shell.
        let (status, body) = http_get(port, "/api/nope");
        assert_eq!(status, 404, "{body}");
        assert!(body.contains(r#""error""#), "an error object: {body}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn assets_are_served_with_their_content_types_and_no_cache() {
        let root = root::root_in(&temp_dir("web-assets"));
        let port = spawn_app(root).await;

        for (path, content_type) in [
            ("/app.css", "text/css"),
            ("/app.js", "text/javascript"),
            ("/prefs.js", "text/javascript"),
            ("/mermaid.js", "text/javascript"),
        ] {
            let raw = raw_get(port, path);
            let (status, _, body) = split_response(&raw);
            assert_eq!(status, 200, "{path}: {body}");
            let kind = header_value(&raw, "content-type").expect("a content type");
            assert!(
                kind.starts_with(content_type),
                "{path} is served as {content_type}, got {kind}"
            );
            assert_eq!(
                header_value(&raw, "cache-control").as_deref(),
                Some("no-cache"),
                "{path} must not be cached across rebuilds"
            );
            assert!(!body.is_empty(), "{path} has content");
        }

        // The diagram renderer is the vendored bundle, not a stub: it is
        // large and exposes the global the client uses (design D1).
        let (status, bundle) = http_get(port, "/mermaid.js");
        assert_eq!(status, 200, "{}", &bundle[..bundle.len().min(80)]);
        assert!(
            bundle.len() > 1_000_000,
            "the embedded Mermaid bundle, got {} bytes",
            bundle.len()
        );
        assert!(
            bundle.contains(r#"globalThis["mermaid"]"#),
            "the bundle exposes the mermaid global"
        );

        // The stylesheet carries both palettes: the system preference, and the
        // explicit choices the header control sets on the root element
        // (design D2).
        let (status, css) = http_get(port, "/app.css");
        assert_eq!(status, 200, "{css}");
        for marker in [
            "prefers-color-scheme: dark",
            ":root:not([data-theme])",
            ":root[data-theme=\"dark\"]",
            ":root[data-theme=\"light\"]",
            "color-scheme: dark",
            "color-scheme: light",
        ] {
            assert!(css.contains(marker), "app.css carries `{marker}`: {css}");
        }

        // The file bar stacks, the description wraps, and the version row wraps
        // with a bounded panel instead of scrolling sideways (spec: `web-ui`,
        // "A long version history stays reachable" / "Reader shows the file's
        // description"; design D1, D4, D5, D6).
        let versions_rule = css
            .split(".versions {")
            .nth(1)
            .expect("the version row rule")
            .split('}')
            .next()
            .expect("the version row body");
        assert!(
            versions_rule.contains("flex-wrap: wrap") && !versions_rule.contains("overflow-x"),
            "the version row wraps instead of scrolling sideways: {versions_rule}"
        );
        let desc_rule = css
            .split(".file-bar .name .desc {")
            .nth(1)
            .expect("the description rule")
            .split('}')
            .next()
            .expect("the description body");
        assert!(
            !desc_rule.contains("text-overflow") && !desc_rule.contains("white-space: nowrap"),
            "the description wraps in full: {desc_rule}"
        );
        assert!(
            css.contains(".versions-panel") && css.contains(".versions-jump"),
            "app.css carries the collapse control's panel: {css}"
        );

        // The client carries the plain Files copy rather than the old
        // implementation wording (spec: `web-ui`, "Files screen introduces the
        // index in plain language").
        let (status, script) = http_get(port, "/app.js");
        assert_eq!(status, 200, "{script}");
        for marker in ["Every file in your memory.", "No memory files yet."] {
            assert!(script.contains(marker), "app.js carries `{marker}`");
        }
        assert!(
            !script.contains("whether or not it has recorded changes"),
            "the old technical Files copy is gone"
        );
        // The client wires the shortcuts and the overlay (spec: `web-ui`,
        // "Keyboard shortcuts drive the viewer" / "Shortcuts help overlay").
        for marker in [
            r#"getElementById("shortcuts")"#,
            "openShortcuts",
            "moveRowCursor",
            "focusCurrentFilter",
            "currentCopyButton",
        ] {
            assert!(script.contains(marker), "app.js carries `{marker}`");
        }
        // The Reader's version navigation keeps the ends and collapses the
        // middle (spec: `web-ui`, "A long version history stays reachable"): the
        // elision, the disclosure control and its panel links, and no strip
        // auto-scroll any more (design D2, D3, D6).
        for marker in [
            "appendVersionChips",
            "jumpControl",
            "versions-jump",
            "versions-panel",
            "version-link",
        ] {
            assert!(script.contains(marker), "app.js carries `{marker}`");
        }
        assert!(
            !script.contains("versions.scrollLeft"),
            "the version strip no longer scrolls itself"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn tab_icons_are_served_from_the_viewers_origin() {
        let root = root::root_in(&temp_dir("web-favicon"));
        let port = spawn_app(root).await;

        // The SVG icon: an image type from this origin, and never the shell
        // (spec: `web-ui`, "Viewer declares a tab icon").
        let (status, head, body) = http_get_bytes(port, "/favicon.svg");
        assert_eq!(status, 200, "{head}");
        assert!(
            header_in(&head, "content-type")
                .expect("a content type")
                .starts_with("image/svg+xml"),
            "{head}"
        );
        assert_eq!(
            header_in(&head, "cache-control").as_deref(),
            Some("no-cache"),
            "{head}"
        );
        let svg = String::from_utf8(body).expect("the SVG icon is text");
        assert!(
            svg.contains("<svg") && svg.contains("#0b62d6") && svg.contains("M4 17"),
            "the icon carries the accent square and the `~/` mark: {svg}"
        );
        assert!(
            !svg.contains("<!DOCTYPE html"),
            "the icon is not the HTML shell"
        );

        // The raster fallback and the browser's default probe are the same PNG
        // bytes (design D3, D5), never the shell.
        let (status, head, png) = http_get_bytes(port, "/favicon.png");
        assert_eq!(status, 200, "{head}");
        assert!(
            header_in(&head, "content-type")
                .expect("a content type")
                .starts_with("image/png"),
            "{head}"
        );
        assert_eq!(
            header_in(&head, "cache-control").as_deref(),
            Some("no-cache"),
            "{head}"
        );
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "the PNG signature");

        let (status, head, ico) = http_get_bytes(port, "/favicon.ico");
        assert_eq!(status, 200, "{head}");
        assert!(
            header_in(&head, "content-type")
                .expect("a content type")
                .starts_with("image/png"),
            "{head}"
        );
        assert_eq!(ico, png, "the default probe serves the same icon bytes");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_shared_second_reports_the_files_highest_version() {
        // `recorded_at` has one-second resolution, so a file's newest versions
        // routinely share a second (spec: `web-ui`, "A file's latest version is
        // its highest version number"). The feed must order that second newest
        // version first, and the index must report the highest version — never
        // whichever record the feed happens to list first.
        let home = temp_dir("web-same-second");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("doc.md"), "d\n").unwrap();
        seed_store(
            &root,
            &[
                ("doc.md", 1, "a\n", "create", "2026-12-09T15:27:32Z"),
                ("doc.md", 2, "b\n", "str_replace", "2026-12-09T15:36:55Z"),
                ("doc.md", 3, "c\n", "str_replace", "2026-12-09T15:36:55Z"),
                ("doc.md", 4, "d\n", "str_replace", "2026-12-09T15:36:55Z"),
            ],
        );
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/changes");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let seqs: Vec<u64> = json["changes"]
            .as_array()
            .expect("a changes array")
            .iter()
            .map(|change| change["seq"].as_u64().expect("a sequence"))
            .collect();
        assert_eq!(
            seqs,
            [4, 3, 2, 1],
            "the shared second comes back newest version first: {json}"
        );

        let (status, body) = http_get(port, "/api/files");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            json["files"][0]["latest_version"], 4,
            "the index reports the file's highest version: {json}"
        );
        assert_eq!(
            json["files"][0]["last_changed"], "2026-12-09T15:36:55Z",
            "the latest version's own time: {json}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_changes_returns_newest_first_json_for_a_seeded_store() {
        let root = root::root_in(&temp_dir("web-changes"));
        seed_store(
            &root,
            &[
                ("a.txt", 1, "a1\n", "create", "2027-01-01T10:00:00Z"),
                ("a.txt", 2, "a1\na2\n", "insert", "2027-01-05T12:30:00Z"),
                ("b.txt", 1, "b1\n", "create", "2027-01-03T08:00:00Z"),
            ],
        );
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/changes");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let changes = json["changes"].as_array().expect("a changes array");
        let paths: Vec<&str> = changes
            .iter()
            .map(|c| c["path"].as_str().unwrap())
            .collect();
        assert_eq!(paths, ["a.txt", "b.txt", "a.txt"], "newest first: {json}");
        assert_eq!(changes[0]["seq"], 2, "the a.txt edit: {json}");
        assert_eq!(changes[0]["cause"], "insert");
        assert_eq!(changes[0]["added"], 1, "+1 -0 against the previous version");
        assert_eq!(changes[0]["removed"], 0);
        assert_eq!(changes[0]["recorded_at"], "2027-01-05T12:30:00Z");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_changes_on_a_fresh_machine_is_an_empty_list() {
        let root = root::root_in(&temp_dir("web-changes-empty"));
        assert!(!root.exists(), "the viewer must not need the root to exist");
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/changes");
        assert_eq!(status, 200, "{body}");
        assert_eq!(body, r#"{"changes":[]}"#, "an empty feed, not an error");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_changes_lists_unrecorded_files_as_new_entries() {
        let home = temp_dir("web-changes-new");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("recorded.md"), "one\ntwo\n").unwrap();
        std::fs::write(root.join("scratch.md"), "a\nb\nc\n").unwrap();
        // A record far in the past, so the filesystem-dated `new` entry leads.
        seed_store(
            &root,
            &[(
                "recorded.md",
                1,
                "one\ntwo\n",
                "create",
                "2020-01-01T10:00:00Z",
            )],
        );
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/changes");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let changes = json["changes"].as_array().expect("a changes array");
        assert_eq!(
            changes.len(),
            2,
            "the recorded change and the unrecorded file: {json}"
        );
        // The unrecorded file is newer than the 2020 record, so it leads.
        assert_eq!(changes[0]["path"], "scratch.md", "{json}");
        assert_eq!(changes[0]["cause"], "new", "{json}");
        assert_eq!(changes[0]["seq"], serde_json::Value::Null, "{json}");
        assert_eq!(changes[0]["added"], 3, "its line count: {json}");
        assert_eq!(changes[0]["removed"], 0, "{json}");
        assert!(
            changes[0]["recorded_at"].as_str().unwrap().ends_with('Z'),
            "dated from the filesystem: {json}"
        );
        // The recorded file is not repeated as a `new` entry.
        assert_eq!(changes[1]["path"], "recorded.md", "{json}");
        assert_eq!(changes[1]["seq"], 1, "{json}");
        assert_eq!(changes[1]["cause"], "create", "{json}");
        // Neither the recorded file nor the unrecorded one carries a
        // description here.
        assert_eq!(
            changes[0]["description"],
            serde_json::Value::Null,
            "an unrecorded file has no description: {json}"
        );
        assert_eq!(
            changes[1]["description"],
            serde_json::Value::Null,
            "an undescribed file has no description: {json}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_changes_carries_the_files_current_description() {
        let home = temp_dir("web-changes-descriptions");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("notes.md"), "one\n").unwrap();
        // Records written directly, the second changing the description, so the
        // latest (newest-first) value is unambiguous.
        let store = crate::versions::store_dir(&root);
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(
            store.join(format!("{}.jsonl", crate::versions::encode_key("notes.md"))),
            concat!(
                r#"{"path":"notes.md","seq":1,"content":"one\n","cause":"create","recorded_at":"2027-01-01T10:00:00Z","description":"What notes.md is"}"#,
                "\n",
                r#"{"path":"notes.md","seq":2,"content":"one\n","cause":"describe","recorded_at":"2027-01-05T12:30:00Z","description":"What notes.md really is"}"#,
                "\n",
            ),
        )
        .unwrap();
        seed_store(
            &root,
            &[("plain.md", 1, "p\n", "create", "2027-01-02T09:00:00Z")],
        );
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/changes");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let changes = json["changes"].as_array().expect("a changes array");
        let notes: Vec<&serde_json::Value> = changes
            .iter()
            .filter(|change| change["path"] == "notes.md")
            .collect();
        assert_eq!(notes.len(), 2, "both recorded versions: {json}");
        // Every row for the file shows the same, current description.
        for row in &notes {
            assert_eq!(row["description"], "What notes.md really is", "{json}");
        }
        // Each row also carries its own version's description and the flag
        // that it moved (task 1.1).
        let first = changes
            .iter()
            .find(|c| c["path"] == "notes.md" && c["seq"] == 1)
            .unwrap();
        let second = changes
            .iter()
            .find(|c| c["path"] == "notes.md" && c["seq"] == 2)
            .unwrap();
        assert_eq!(
            first["version_description"], "What notes.md is",
            "the first version's own description: {json}"
        );
        assert_eq!(
            second["version_description"], "What notes.md really is",
            "the second version's own description: {json}"
        );
        assert_eq!(first["description_changed"], true, "{json}");
        assert_eq!(second["description_changed"], true, "{json}");
        let plain = changes
            .iter()
            .find(|change| change["path"] == "plain.md")
            .unwrap();
        assert_eq!(plain["description"], serde_json::Value::Null, "{json}");
        assert_eq!(
            plain["version_description"],
            serde_json::Value::Null,
            "{json}"
        );
        assert_eq!(plain["description_changed"], false, "{json}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_changes_carries_each_changes_message() {
        let home = temp_dir("web-changes-messages");
        let root = root::root_in(&home);
        crate::root::ensure(&root).unwrap();
        let mut create = memory_args("create", "/memories/notes.md", "one\n");
        create.message = Some("created notes".to_string());
        crate::ops::run(&root, &create).unwrap();
        let mut edit = memory_args("str_replace", "/memories/notes.md", "");
        edit.old_str = Some("one".to_string());
        edit.new_str = Some("two".to_string());
        edit.message = Some("changed the value".to_string());
        crate::ops::run(&root, &edit).unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/changes");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let changes = json["changes"].as_array().expect("a changes array");
        let first = changes
            .iter()
            .find(|c| c["path"] == "notes.md" && c["seq"] == 1)
            .unwrap();
        let second = changes
            .iter()
            .find(|c| c["path"] == "notes.md" && c["seq"] == 2)
            .unwrap();
        assert_eq!(first["message"], "created notes", "{json}");
        assert_eq!(second["message"], "changed the value", "{json}");
    }

    #[test]
    fn created_stamp_prefers_creation_and_falls_back_to_modification() {
        use std::time::{Duration, UNIX_EPOCH};
        let created = UNIX_EPOCH + Duration::from_secs(1_700_000_000);
        let modified = UNIX_EPOCH + Duration::from_secs(1_800_000_000);

        assert_eq!(
            created_stamp(Some(created), Some(modified)),
            Some(crate::versions::format_utc(1_700_000_000)),
            "the creation time wins"
        );
        assert_eq!(
            created_stamp(Some(created), None),
            Some(crate::versions::format_utc(1_700_000_000))
        );
        assert_eq!(
            created_stamp(None, Some(modified)),
            Some(crate::versions::format_utc(1_800_000_000)),
            "no creation time falls back to the modification time"
        );
        assert_eq!(created_stamp(None, None), None);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn served_app_js_carries_the_new_entry_and_one_date() {
        let root = root::root_in(&temp_dir("web-app-js"));
        let port = spawn_app(root).await;

        let (status, js) = http_get(port, "/app.js");
        assert_eq!(status, 200, "{js}");
        assert!(
            js.contains("change.seq === null"),
            "the client renders a versionless `new` row: {js}"
        );
        assert!(
            js.contains("file.last_changed || file.created"),
            "the client shows one timestamp, the created time when unrecorded: {js}"
        );
        assert!(
            js.contains("function feedKey"),
            "the live-update diff keys a `new` entry: {js}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn served_app_js_carries_the_dream_screen_and_root_fallback() {
        let root = root::root_in(&temp_dir("web-dream"));
        let port = spawn_app(root).await;

        let (status, js) = http_get(port, "/app.js");
        assert_eq!(status, 200, "{js}");
        assert!(
            js.contains(r#""/dream""#) && js.contains("function renderDream"),
            "the client routes and renders the Dream screen: {js}"
        );
        assert!(
            js.contains("dreaming/last-run.md"),
            "the Dream screen reads the last run report: {js}"
        );
        assert!(
            js.contains("name: \"dream\", params: params, root: true"),
            "the root address maps to the Dream screen: {js}"
        );
        assert!(
            js.contains("function fallBackToChanges"),
            "the root falls back to Changes when there is no run: {js}"
        );
        assert!(
            js.contains("function refreshDream"),
            "the Dream screen follows the live stream: {js}"
        );
        assert!(
            js.contains("history.replaceState(null, \"\", \"/file?path=\""),
            "the legacy file address still translates to the Reader: {js}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_renders_markdown_with_version_metadata() {
        let root = root::root_in(&temp_dir("web-file"));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("notes.md"),
            "# Heading\n\n- item\n\n```rust\ncode\n```\n",
        )
        .unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/file?path=notes.md");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["path"], "notes.md");
        let html = json["html"].as_str().unwrap();
        assert!(html.contains("<h1>Heading</h1>"), "heading: {html}");
        assert!(html.contains("<li>item</li>"), "list: {html}");
        assert!(html.contains("language-rust"), "code: {html}");
        assert_eq!(
            json["latest_version"],
            serde_json::Value::Null,
            "no records yet"
        );
        assert_eq!(json["version"], serde_json::Value::Null, "no records yet");
        assert_eq!(json["is_current"], true, "the live content is current");
        assert_eq!(json["lines"], 7, "the rendered content's line count");
        assert_eq!(
            json["markdown"], "# Heading\n\n- item\n\n```rust\ncode\n```\n",
            "the raw markdown is the exact source, for the copy control: {json}"
        );
        assert_eq!(
            json["history"],
            serde_json::json!([]),
            "no version strip without records"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_rewrites_document_links_to_the_reader_address() {
        let home = temp_dir("web-file-links");
        let root = root::root_in(&home);
        std::fs::create_dir_all(root.join("projects")).unwrap();
        std::fs::write(root.join("MEMORY.md"), "root\n").unwrap();
        std::fs::write(
            root.join("projects/alpha.md"),
            "See [beta](beta.md) and [up](../MEMORY.md).\n\n[bad](../../secrets.txt)\n",
        )
        .unwrap();
        std::fs::write(root.join("projects/beta.md"), "beta\n").unwrap();
        seed_store(
            &root,
            &[
                (
                    "projects/alpha.md",
                    1,
                    "Old [beta](beta.md)\n",
                    "create",
                    "2027-01-01T10:00:00Z",
                ),
                (
                    "projects/alpha.md",
                    2,
                    "Newer [beta](beta.md)\n",
                    "edit",
                    "2027-01-02T10:00:00Z",
                ),
            ],
        );
        let port = spawn_app(root).await;

        // The current content rewrites a relative link and a `../` link, and
        // refuses a traversal link, carrying the Reader origin.
        let (status, body) = http_get(port, "/api/file?path=projects/alpha.md&from=files");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let html = json["html"].as_str().unwrap();
        assert!(
            html.contains(r#"href="/file?path=projects/beta.md&amp;from=files""#),
            "the sibling link: {html}"
        );
        assert!(
            html.contains(r#"href="/file?path=MEMORY.md&amp;from=files""#),
            "the parent link: {html}"
        );
        assert!(
            !html.contains("secrets.txt\""),
            "the escape is not an anchor: {html}"
        );

        // A recorded version's links are rewritten too, with the origin default
        // when the request names none.
        let (status, body) = http_get(port, "/api/file?path=projects/alpha.md&version=1");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["is_current"], false, "{json}");
        let html = json["html"].as_str().unwrap();
        assert!(
            html.contains(r#"href="/file?path=projects/beta.md&amp;from=changes""#),
            "a past version's link: {html}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_dream_report_and_its_proposals_are_served() {
        let home = temp_dir("web-dream-report");
        let root = root::root_in(&home);
        std::fs::create_dir_all(root.join("dreaming/findings")).unwrap();
        std::fs::write(
            root.join("dreaming/last-run.md"),
            "# Dream - last run\n\nFinished: 2026-12-10 16:31 CET (scope: whole store)\n\n\
             ## Proposed documents\n\n\
             - [pgvector vs sqlite-vec](findings/2026-12-10-pgvector-vs-sqlite-vec.md)\n",
        )
        .unwrap();
        std::fs::write(
            root.join("dreaming/findings/2026-12-10-pgvector-vs-sqlite-vec.md"),
            "status: proposed\n\n# pgvector vs sqlite-vec\n\nFor `projects/memorija/vector-search-exploration.md`.\n",
        )
        .unwrap();
        let port = spawn_app(root).await;

        // `/` serves the shell the client turns into the Dream screen.
        let (status, shell) = http_get(port, "/");
        assert_eq!(status, 200, "{shell}");
        assert!(shell.contains("/app.js"), "{shell}");

        // The report renders, and its link to the proposal is rewritten to the
        // Reader address, so following it opens the proposal.
        let (status, body) = http_get(port, "/api/file?path=dreaming/last-run.md");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let html = json["html"].as_str().unwrap();
        assert!(
            html.contains("Finished: 2026-12-10 16:31 CET"),
            "the report body renders: {html}"
        );
        assert!(
            html.contains(
                r#"href="/file?path=dreaming/findings/2026-12-10-pgvector-vs-sqlite-vec.md&amp;from=changes""#
            ),
            "the report links its proposal: {html}"
        );

        // The proposal itself opens through the Reader.
        let (status, body) = http_get(
            port,
            "/api/file?path=dreaming/findings/2026-12-10-pgvector-vs-sqlite-vec.md",
        );
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert!(
            json["html"]
                .as_str()
                .unwrap()
                .contains("pgvector vs sqlite-vec"),
            "the proposal renders: {json}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_renders_a_past_version_with_its_history() {
        let home = temp_dir("web-file-history");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("a.txt"), "a2\n").unwrap();
        seed_store(
            &root,
            &[
                ("a.txt", 1, "a1\n", "create", "2027-01-01T10:00:00Z"),
                ("a.txt", 2, "a1\na2\n", "insert", "2027-01-05T12:30:00Z"),
                ("a.txt", 3, "a2\n", "str_replace", "2027-01-06T08:00:00Z"),
            ],
        );
        let port = spawn_app(root).await;

        // The current view renders the live content at the latest version.
        let (status, body) = http_get(port, "/api/file?path=a.txt");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["version"], 3, "{json}");
        assert_eq!(json["latest_version"], 3, "{json}");
        assert_eq!(json["is_current"], true, "{json}");
        assert_eq!(json["lines"], 1, "the live content's line count: {json}");
        let html = json["html"].as_str().unwrap();
        assert!(html.contains("a2"), "the live content: {html}");
        assert!(!html.contains("a1"), "not the older line: {html}");
        assert_eq!(
            json["markdown"], "a2\n",
            "the live source is what a copy takes: {json}"
        );

        // The version timeline is oldest first, with diff counts.
        let history = json["history"].as_array().expect("a history array");
        let seqs: Vec<u64> = history
            .iter()
            .map(|entry| entry["seq"].as_u64().unwrap())
            .collect();
        assert_eq!(seqs, [1, 2, 3], "oldest first: {json}");
        assert_eq!(history[0]["cause"], "create", "{json}");
        assert_eq!(history[0]["recorded_at"], "2027-01-01T10:00:00Z", "{json}");
        let counts: Vec<(u64, u64)> = history
            .iter()
            .map(|entry| {
                (
                    entry["added"].as_u64().unwrap(),
                    entry["removed"].as_u64().unwrap(),
                )
            })
            .collect();
        assert_eq!(
            counts,
            [(1, 0), (1, 0), (0, 1)],
            "each entry counts against the previous version: {json}"
        );

        // A past version renders its own recorded content.
        let (status, body) = http_get(port, "/api/file?path=a.txt&version=1");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["version"], 1, "{json}");
        assert_eq!(json["latest_version"], 3, "{json}");
        assert_eq!(json["is_current"], false, "{json}");
        assert_eq!(json["lines"], 1, "version 1 is one line: {json}");
        let html = json["html"].as_str().unwrap();
        assert!(html.contains("a1"), "version 1's content: {html}");
        assert!(!html.contains("a2"), "nothing from later versions: {html}");
        assert_eq!(
            json["markdown"], "a1\n",
            "a past version copies its own recorded source, not the live file: {json}"
        );

        // A multi-line past version reports its own line count, not the live
        // file's.
        let (_, body) = http_get(port, "/api/file?path=a.txt&version=2");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["lines"], 2, "version 2 is two lines: {json}");
        assert_eq!(
            json["markdown"], "a1\na2\n",
            "version 2's recorded source: {json}"
        );

        // The latest recorded version is still current when requested.
        let (_, body) = http_get(port, "/api/file?path=a.txt&version=3");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["is_current"], true, "{json}");

        // An unknown version names the available range.
        let (status, body) = http_get(port, "/api/file?path=a.txt&version=9");
        assert_eq!(status, 400, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let message = json["error"].as_str().unwrap();
        assert!(message.contains("no version 9"), "{message}");
        assert!(message.contains("1..=3"), "names the range: {message}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_reports_the_latest_recorded_version() {
        let home = temp_dir("web-file-version");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        crate::ops::run(&root, &memory_args("create", "/memories/notes.md", "one\n")).unwrap();
        crate::ops::run(&root, &memory_args("create", "/memories/notes.md", "two\n")).unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/file?path=notes.md");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["latest_version"], 2, "{json}");
    }

    #[test]
    fn a_failed_browser_spawn_does_not_stop_the_server() {
        // The opener may be missing (headless machine, unusual platform);
        // `open_with` reports and returns instead of panicking.
        open_with(
            std::process::Command::new("memorija-nonexistent-opener-for-tests"),
            "http://127.0.0.1:8081/",
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_events_pushes_an_event_when_the_store_moves() {
        let home = temp_dir("web-events");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        crate::ops::run(&root, &memory_args("create", "/memories/first.md", "one\n")).unwrap();
        let port = spawn_app(root.clone()).await;

        let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        write!(
            stream,
            "GET /api/events HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n"
        )
        .unwrap();

        // The current feed arrives immediately on connect.
        read_until_contains(
            &mut stream,
            "first.md",
            Duration::from_secs(10),
            "initial feed",
        );

        // An agent records a change while the page is open; the event must
        // arrive within a few seconds, without a reconnect.
        crate::ops::run(
            &root,
            &memory_args("create", "/memories/second.md", "two\n"),
        )
        .unwrap();
        read_until_contains(
            &mut stream,
            "second.md",
            Duration::from_secs(10),
            "store movement",
        );
    }

    /// Read from the SSE stream until a chunk containing `needle` arrives or
    /// the deadline passes (the read timeout only paces the polling).
    fn read_until_contains(
        stream: &mut std::net::TcpStream,
        needle: &str,
        deadline: Duration,
        what: &str,
    ) {
        let start = std::time::Instant::now();
        let mut seen = String::new();
        loop {
            assert!(
                start.elapsed() < deadline,
                "no {what} event containing {needle:?} within {deadline:?}; got: {seen}"
            );
            let mut chunk = [0u8; 4096];
            match stream.read(&mut chunk) {
                Ok(0) => panic!("connection closed while waiting for {what}: {seen}"),
                Ok(n) => seen.push_str(&String::from_utf8_lossy(&chunk[..n])),
                Err(error)
                    if error.kind() == std::io::ErrorKind::WouldBlock
                        || error.kind() == std::io::ErrorKind::TimedOut =>
                {
                    continue;
                }
                Err(error) => panic!("read error while waiting for {what}: {error}"),
            }
            if seen.contains(needle) {
                return;
            }
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_renders_script_in_a_memory_file_as_escaped_text() {
        let root = root::root_in(&temp_dir("web-file-xss"));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("evil.md"),
            "# note\n\n<script>alert('xss')</script>\n",
        )
        .unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/file?path=evil.md");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let html = json["html"].as_str().unwrap();
        assert!(
            !html.contains("<script>"),
            "no live tag in the rendered output: {html}"
        );
        assert!(
            html.contains("&lt;script&gt;"),
            "the tag shows as text: {html}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_refuses_paths_that_escape_the_root() {
        let home = temp_dir("web-file-escape");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        // A file outside the root, reached by traversal everywhere and, on
        // Unix only, through a symlink inside it (design D8).
        std::fs::write(home.join("secrets.txt"), "classified\n").unwrap();
        let mut escaping = vec!["/memories/../secrets.txt", "../secrets.txt"];
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(home.join("secrets.txt"), root.join("escape.md")).unwrap();
            escaping.push("escape.md");
        }
        let port = spawn_app(root).await;

        for path in escaping {
            let requested = path.replace(' ', "%20");
            let (status, body) = http_get(port, &format!("/api/file?path={requested}"));
            assert_ne!(status, 200, "{path} must be refused: {body}");
            let json: serde_json::Value = serde_json::from_str(&body).unwrap();
            let message = json["error"].as_str().unwrap();
            assert!(
                message.contains("outside the memory root"),
                "{path}: {message}"
            );
            assert!(!body.contains("classified"), "no outside content: {body}");
            assert!(
                !body.contains("\"markdown\""),
                "a refused request exposes no raw markdown: {body}"
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_names_missing_files_clearly() {
        let root = root::root_in(&temp_dir("web-file-missing"));
        std::fs::create_dir_all(&root).unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/file?path=gone.md");
        assert_eq!(status, 404, "{body}");
        assert!(body.contains("gone.md"), "names the path: {body}");
        assert!(
            body.contains("does not exist"),
            "a clear not-found message: {body}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_files_reports_metadata_for_recorded_and_unrecorded_files() {
        let home = temp_dir("web-files");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        // Files the version store knows nothing about, nested and top-level.
        std::fs::create_dir_all(root.join("projects/alpha")).unwrap();
        std::fs::write(root.join("scratch.md"), "scratch\n").unwrap();
        std::fs::write(root.join("projects/alpha/notes.txt"), "one\ntwo\nthree\n").unwrap();
        // Hidden entries and the store itself are not memory files.
        std::fs::write(root.join(".hidden"), "h\n").unwrap();
        // A recorded file, present on disk with the latest content.
        std::fs::write(root.join("notes.md"), "one\ntwo\n").unwrap();
        seed_store(
            &root,
            &[
                ("notes.md", 1, "one\n", "create", "2027-01-01T10:00:00Z"),
                (
                    "notes.md",
                    2,
                    "one\ntwo\n",
                    "insert",
                    "2027-01-05T12:30:00Z",
                ),
            ],
        );
        // A non-text file: its line count is unknown, not an error.
        std::fs::write(root.join("binary.dat"), [0xff, 0xfe, 0x00]).unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/files");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let files = json["files"].as_array().expect("a files array");
        let paths: Vec<&str> = files
            .iter()
            .map(|f| f["path"].as_str().expect("a path string"))
            .collect();
        assert_eq!(
            paths,
            [
                "binary.dat",
                "notes.md",
                "projects/alpha/notes.txt",
                "scratch.md"
            ],
            "every memory file, sorted, nothing hidden: {json}"
        );

        // The recorded file joins the scan: lines, latest version, last change.
        let recorded = &files[1];
        assert_eq!(recorded["lines"], 2, "{json}");
        assert_eq!(recorded["latest_version"], 2, "{json}");
        assert_eq!(recorded["last_changed"], "2027-01-05T12:30:00Z", "{json}");
        assert_eq!(
            recorded["created"], "2027-01-01T10:00:00Z",
            "the recorded file's created date is its first version: {json}"
        );

        // Nested and unrecorded files still carry their line count, and their
        // created date comes from the filesystem.
        assert_eq!(files[2]["lines"], 3, "{json}");
        assert_eq!(
            files[2]["latest_version"],
            serde_json::Value::Null,
            "{json}"
        );
        assert_eq!(files[2]["last_changed"], serde_json::Value::Null, "{json}");
        assert_eq!(files[3]["lines"], 1, "{json}");
        for index in [0, 2, 3] {
            let created = files[index]["created"]
                .as_str()
                .unwrap_or_else(|| panic!("file {index} has a created date: {json}"));
            assert!(
                created.len() == 20 && created.ends_with('Z'),
                "file {index} created date is a stored timestamp: {json}"
            );
        }

        // Unreadable non-text files have no line count.
        assert_eq!(files[0]["lines"], serde_json::Value::Null, "{json}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_files_reads_versions_from_a_legacy_windows_store() {
        let home = temp_dir("web-files-legacy");
        let root = root::root_in(&home);
        std::fs::create_dir_all(root.join("projects/alpha")).unwrap();
        std::fs::write(root.join("projects/alpha/notes.txt"), "one\ntwo\n").unwrap();
        // The store an earlier Windows build wrote for that same file.
        seed_store(
            &root,
            &[
                (
                    "projects\\alpha\\notes.txt",
                    1,
                    "one\n",
                    "create",
                    "2027-01-01T10:00:00Z",
                ),
                (
                    "projects\\alpha\\notes.txt",
                    2,
                    "one\ntwo\n",
                    "insert",
                    "2027-01-05T12:30:00Z",
                ),
            ],
        );
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/files");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let files = json["files"].as_array().expect("a files array");
        assert_eq!(files.len(), 1, "{json}");
        assert_eq!(files[0]["path"], "projects/alpha/notes.txt", "{json}");
        assert_eq!(files[0]["latest_version"], 2, "{json}");
        assert_eq!(files[0]["last_changed"], "2027-01-05T12:30:00Z", "{json}");
        assert_eq!(files[0]["lines"], 2, "{json}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_files_on_a_missing_root_is_an_empty_list() {
        let root = root::root_in(&temp_dir("web-files-missing"));
        assert!(!root.exists(), "the viewer must not need the root to exist");
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/files");
        assert_eq!(status, 200, "{body}");
        assert_eq!(body, r#"{"files":[]}"#, "an empty index, not an error");
    }

    // Symlinks are a Unix feature here, so the whole test is Unix-only
    // (design D8); the traversal half is covered on every platform above.
    #[cfg(unix)]
    #[tokio::test(flavor = "multi_thread")]
    async fn api_files_never_leaks_content_or_paths_outside_the_root() {
        let home = temp_dir("web-files-escape");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        // Files outside the root, reached through in-root symlinks.
        let outside = home.join("secrets.txt");
        std::fs::write(&outside, "classified\n").unwrap();
        std::os::unix::fs::symlink(&outside, root.join("escape.md")).unwrap();
        std::fs::create_dir_all(home.join("elsewhere")).unwrap();
        std::fs::write(home.join("elsewhere/deep.md"), "buried\n").unwrap();
        std::os::unix::fs::symlink(home.join("elsewhere"), root.join("links")).unwrap();
        let port = spawn_app(root).await;

        // The per-file view refuses the escaping link as before.
        let (status, body) = http_get(port, "/api/file?path=escape.md");
        assert_ne!(status, 200, "the symlink escape must stay refused: {body}");

        // The listing may name the in-root link paths, but nothing beyond.
        let (_, body) = http_get(port, "/api/files");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let files: Vec<&str> = json["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["path"].as_str().unwrap())
            .collect();
        assert_eq!(
            files,
            ["escape.md", "links"],
            "in-root link paths only: {json}"
        );
        // A symlink's line count and created date are unknown rather than read
        // through.
        for file in json["files"].as_array().unwrap() {
            assert_eq!(file["lines"], serde_json::Value::Null, "{json}");
            assert_eq!(file["created"], serde_json::Value::Null, "{json}");
        }
        assert!(!body.contains("secrets"), "no outside file names: {body}");
        assert!(
            !body.contains("elsewhere"),
            "no outside directory names: {body}"
        );
        assert!(
            !body.contains("deep.md"),
            "no paths from beyond the root: {body}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_events_pushes_the_file_list_when_the_root_moves_without_the_store() {
        let home = temp_dir("web-events-files");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let port = spawn_app(root.clone()).await;

        let mut stream = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        write!(
            stream,
            "GET /api/events HTTP/1.1\r\nHost: localhost\r\nAccept: text/event-stream\r\n\r\n"
        )
        .unwrap();

        // The current feed and index arrive immediately on connect.
        read_until_contains(
            &mut stream,
            "MEMORY.md",
            Duration::from_secs(10),
            "initial update",
        );

        // A file created without any store record (a manual touch) must
        // still reach the page, and must arrive as a `new` feed entry: the
        // root's shape moves the poller.
        std::fs::write(root.join("unrecorded.md"), "scratch\n").unwrap();
        read_until_contains(
            &mut stream,
            "\"path\":\"unrecorded.md\",\"cause\":\"new\"",
            Duration::from_secs(10),
            "root movement",
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_files_carries_the_latest_description() {
        let home = temp_dir("web-files-descriptions");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("notes.md"), "one\n").unwrap();
        std::fs::write(root.join("plain.md"), "p\n").unwrap();
        // Records written directly with distinct timestamps, so the newest is
        // unambiguous (same-second records tie on sequence, an existing quirk).
        let store = crate::versions::store_dir(&root);
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(
            store.join(format!("{}.jsonl", crate::versions::encode_key("notes.md"))),
            concat!(
                r#"{"path":"notes.md","seq":1,"content":"one\n","cause":"create","recorded_at":"2027-01-01T10:00:00Z","description":"What notes.md is"}"#,
                "\n",
                r#"{"path":"notes.md","seq":2,"content":"one\n","cause":"describe","recorded_at":"2027-01-05T12:30:00Z","description":"What notes.md really is"}"#,
                "\n",
            ),
        )
        .unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/files");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let files = json["files"].as_array().unwrap();
        let notes = files
            .iter()
            .find(|file| file["path"] == "notes.md")
            .unwrap();
        assert_eq!(notes["description"], "What notes.md really is", "{json}");
        let plain = files
            .iter()
            .find(|file| file["path"] == "plain.md")
            .unwrap();
        assert_eq!(plain["description"], serde_json::Value::Null, "{json}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_descriptions_is_gone() {
        let home = temp_dir("web-descriptions-gone");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let mut create = memory_args("create", "/memories/notes.md", "one\n");
        create.description = Some("first".to_string());
        crate::ops::run(&root, &create).unwrap();
        let content_before = std::fs::read_to_string(root.join("notes.md")).unwrap();
        let port = spawn_app(root.clone()).await;

        // The endpoint is removed; the fallback answers with a JSON 404, and
        // no memory file is touched.
        let (status, body) = http_get(port, "/api/descriptions?path=notes.md");
        assert_eq!(status, 404, "{body}");
        assert!(body.contains(r#""error""#), "an error object: {body}");
        assert_eq!(
            std::fs::read_to_string(root.join("notes.md")).unwrap(),
            content_before
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn served_assets_carry_the_unified_timeline_controls() {
        let root = root::root_in(&temp_dir("web-timeline-assets"));
        let port = spawn_app(root).await;

        let (status, js) = http_get(port, "/app.js");
        assert_eq!(status, 200, "{js}");
        for marker in [
            "function fileEntry",
            "function changeGroup",
            "function renderTimeline",
            "function toggleTimeline",
            "function fileTimeline",
            "twisty",
            "group-row",
            "version_description",
            "description_changed",
            // The timeline row and tooltip name the change's message (spec:
            // the message appears in the timeline).
            "change.message",
            "function versionTitle",
            // The disclosure is active for any recorded version (task 6.1).
            "latest_version !== null",
            // The row's latest version is the file's highest recorded version,
            // not the feed's first entry (spec: `web-ui`, "A file's latest
            // version is its highest version number").
            "function highestVersion",
            // Space toggles the selected row's timeline (task 8.1).
            "function toggleFocusedRow",
            // A search result unfolds its matching chunk in place, and the row
            // cursor reaches the Search screen (spec: a search result unfolds
            // its matching chunk; keyboard shortcuts drive the viewer).
            "function searchEntry",
            "function toggleChunk",
            "function renderChunk",
            "openChunk",
            "function isListScreen",
        ] {
            assert!(js.contains(marker), "app.js carries `{marker}`");
        }
        for gone in [
            "function loadHistory",
            "/api/descriptions?path=",
            "description_changes",
        ] {
            assert!(!js.contains(gone), "app.js drops `{gone}`");
        }

        let (status, css) = http_get(port, "/app.css");
        assert_eq!(status, 200, "{css}");
        for marker in [
            ".twisty",
            ".twisty.static",
            ".row-wrap",
            ".row.group-row",
            ".timeline",
            ".timeline .tl-row",
            ".chunk",
            ".chunk .chunk-text",
        ] {
            assert!(css.contains(marker), "app.css carries `{marker}`");
        }
        for gone in [".row.change-row", ".history"] {
            assert!(!css.contains(gone), "app.css drops `{gone}`");
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_carries_the_shown_versions_description() {
        let home = temp_dir("web-file-description");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let mut create = memory_args("create", "/memories/notes.md", "one\n");
        create.description = Some("first".to_string());
        crate::ops::run(&root, &create).unwrap();
        let mut edit = memory_args("str_replace", "/memories/notes.md", "");
        edit.old_str = Some("one".to_string());
        edit.new_str = Some("two".to_string());
        edit.description = Some("second".to_string());
        crate::ops::run(&root, &edit).unwrap();
        let port = spawn_app(root).await;

        let (_, body) = http_get(port, "/api/file?path=notes.md");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["description"], "second", "the latest: {json}");

        let (_, body) = http_get(port, "/api/file?path=notes.md&version=1");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["description"], "first", "the shown version's: {json}");
    }

    fn memory_args(command: &str, path: &str, file_text: &str) -> crate::args::MemoryArgs {
        crate::args::MemoryArgs {
            command: serde_json::from_str(&format!("\"{command}\"")).unwrap(),
            path: path.to_string(),
            file_text: Some(file_text.to_string()),
            old_str: None,
            new_str: None,
            insert_line: None,
            insert_text: None,
            new_path: None,
            view_range: None,
            version: None,
            description: None,
            message: Some("test change".to_string()),
            query: None,
        }
    }

    // --- search (spec: web-ui — Viewer offers semantic search) ---

    /// Every file under `dir`, as sorted `relative path -> contents` pairs.
    fn dir_snapshot(dir: &Path) -> Vec<(String, String)> {
        fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
            let Ok(entries) = std::fs::read_dir(dir) else {
                return;
            };
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, base, out);
                } else if let Ok(rel) = path.strip_prefix(base) {
                    let content = std::fs::read_to_string(&path).unwrap_or_default();
                    out.push((rel.to_string_lossy().to_string(), content));
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn the_search_screen_is_served() {
        let home = temp_dir("web-search-screen");
        let root = root::root_in(&home);
        let port = spawn_app(root).await;
        let raw = raw_get(port, "/search");
        let (status, _head, body) = split_response(&raw);
        assert_eq!(status, 200);
        assert!(body.contains("Search"), "the nav offers Search: {body}");
        assert!(body.contains("app.js"), "{body}");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_search_returns_ranked_results_with_excerpts() {
        let home = temp_dir("web-search-results");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        std::fs::write(root.join("deploy.md"), "how to deploy\n").unwrap();
        let port = spawn_app_with(root, one_hit_searcher()).await;

        let raw = raw_get(port, "/api/search?q=deploy");
        let (status, _head, body) = split_response(&raw);
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(json["query"], "deploy");
        assert_eq!(json["results"][0]["path"], "deploy.md");
        assert!(
            json["results"][0]["excerpt"]
                .as_str()
                .unwrap()
                .contains("deploy")
        );
        assert!(
            json["results"][0]["chunk"]
                .as_str()
                .unwrap()
                .contains("deploy"),
            "the result carries the matching chunk: {body}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_search_without_a_query_is_a_bad_request() {
        let home = temp_dir("web-search-empty");
        let root = root::root_in(&home);
        let port = spawn_app_with(
            root,
            Searcher::Fake(std::sync::Arc::new(|_q, _s| Ok(Vec::new()))),
        )
        .await;

        let raw = raw_get(port, "/api/search?q=");
        let (status, _head, _body) = split_response(&raw);
        assert_eq!(status, 400);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_search_does_not_change_memory_or_versions() {
        let home = temp_dir("web-search-readonly");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        std::fs::write(root.join("notes.md"), "deploy notes\n").unwrap();
        let store = crate::versions::store_dir(&root);
        let before_root = dir_snapshot(&root);
        let before_store = dir_snapshot(&store);

        let port = spawn_app_with(root.clone(), one_hit_searcher()).await;
        let raw = raw_get(port, "/api/search?q=deploy");
        let (status, _head, _body) = split_response(&raw);
        assert_eq!(status, 200);

        assert_eq!(dir_snapshot(&root), before_root, "memory files unchanged");
        assert_eq!(
            dir_snapshot(&store),
            before_store,
            "version store unchanged"
        );
    }

    #[test]
    fn movement_signal_detects_subdirectory_file_changes() {
        let home = temp_dir("web-sub-signal");
        let root = root::root_in(&home);
        std::fs::create_dir_all(root.join("projects/alpha")).unwrap();
        std::fs::write(root.join("projects/alpha/notes.md"), "v1\n").unwrap();

        let s1 = MovementSignal::of(&root);
        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(root.join("projects/alpha/extra.md"), "new\n").unwrap();
        let s2 = MovementSignal::of(&root);
        assert_ne!(s1, s2, "creating a file in a subdirectory moves signal");

        std::thread::sleep(std::time::Duration::from_millis(20));
        std::fs::write(root.join("projects/alpha/notes.md"), "v2 edited\n").unwrap();
        let s3 = MovementSignal::of(&root);
        assert_ne!(s2, s3, "editing a file in a subdirectory moves signal");

        std::fs::remove_file(root.join("projects/alpha/extra.md")).unwrap();
        let s4 = MovementSignal::of(&root);
        assert_ne!(s3, s4, "deleting a file in a subdirectory moves signal");
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn api_file_preserves_from_search_on_document_links() {
        let home = temp_dir("web-from-search");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        std::fs::create_dir_all(root.join("projects")).unwrap();
        std::fs::write(root.join("projects/alpha.md"), "see [beta](beta.md)\n").unwrap();
        std::fs::write(root.join("projects/beta.md"), "beta\n").unwrap();
        let port = spawn_app(root).await;

        let (status, body) = http_get(port, "/api/file?path=projects/alpha.md&from=search");
        assert_eq!(status, 200, "{body}");
        let json: serde_json::Value = serde_json::from_str(&body).unwrap();
        let html = json["html"].as_str().unwrap();
        assert!(
            html.contains(r#"href="/file?path=projects/beta.md&amp;from=search""#),
            "from=search preserved: {html}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn direct_memory_path_redirects_to_reader_when_file_exists() {
        let home = temp_dir("web-direct-redirect");
        let root = root::root_in(&home);
        std::fs::create_dir_all(root.join("dreaming/findings")).unwrap();
        std::fs::write(
            root.join("dreaming/findings/2026-12-17-proposal.md"),
            "status: proposed\n",
        )
        .unwrap();
        let port = spawn_app(root).await;

        let (status, head, _) = http_get_bytes(port, "/dreaming/findings/2026-12-17-proposal.md");
        assert_eq!(status, 303, "{head}");
        assert!(
            head.lines().any(|l| l.eq_ignore_ascii_case(
                "location: /file?path=dreaming/findings/2026-12-17-proposal.md"
            )),
            "expected Location redirect to Reader: {head}"
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn direct_missing_or_traversal_path_serves_shell_without_redirect() {
        let outside = temp_dir("web-direct-outside");
        std::fs::write(outside.join("secrets.txt"), "top secret\n").unwrap();
        let home = temp_dir("web-direct-missing");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(outside.join("secrets.txt"), root.join("leak.md")).unwrap();
        let port = spawn_app(root).await;

        for path in [
            "/dreaming/findings/missing.md",
            "/../secrets.txt",
            "/leak.md",
        ] {
            let (status, head, body) = http_get_bytes(port, path);
            assert_eq!(status, 200, "path={path}: {head}");
            let html = String::from_utf8(body).unwrap();
            assert!(html.contains("/app.js"), "serves shell for {path}");
            assert!(!html.contains("top secret"), "no leak for {path}");
        }
    }
}
