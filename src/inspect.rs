//! Human-facing inspection commands (`list`, `show`, `versions`, `changes`,
//! `search`) (spec: `cli-inspection`).
//!
//! All are read-only with respect to memory: they never create or seed the
//! memory root, never append version records, and start no server. The root is
//! resolved via `root::resolve` (never `root::ensure`); on a machine with no
//! memory root yet the commands report `no memories yet` and exit zero.
//! `search` additionally builds the derived embedding index beside the root and
//! may download the model on first use; neither touches the memory files or the
//! version store.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use crate::cli;
use crate::ops;
use crate::paths;
use crate::root;
use crate::versions;

/// Run one inspection command; `main` dispatches the non-serve variants here.
/// Errors come back as `Error: ...` strings for stderr with a non-zero exit,
/// mirroring `ops`' message style (design D6).
pub fn run(cli_root: Option<&Path>, command: &cli::Command) -> Result<(), String> {
    match command {
        cli::Command::List(args) => {
            let root = resolve_root_with(cli_root)?;
            if args.json {
                println!("{}", list_json(root.path())?);
            } else {
                print!("{}", list_output(root.path())?);
            }
            Ok(())
        }
        cli::Command::Show(args) => show(cli_root, args),
        cli::Command::Versions(args) => {
            let root = resolve_root_with(cli_root)?;
            if args.json {
                println!("{}", versions_json(root.path(), &args.file)?);
            } else {
                print!("{}", versions_output(root.path(), &args.file)?);
            }
            Ok(())
        }
        cli::Command::Changes(args) => {
            let root = resolve_root_with(cli_root)?;
            if args.json {
                println!("{}", changes_json(root.path(), args.timespan.as_ref())?);
            } else {
                print!("{}", changes_output(root.path(), args.timespan.as_ref())?);
            }
            Ok(())
        }
        cli::Command::Search(args) => {
            let root = resolve_root_with(cli_root)?;
            let scope = args.path.as_deref().unwrap_or("");
            if args.json {
                match root {
                    MemoryRoot::Missing(_) => println!("[]"),
                    MemoryRoot::Present(path) => {
                        println!("{}", search_json(&path, &args.query, scope)?);
                    }
                }
            } else {
                match root {
                    MemoryRoot::Missing(_) => println!("no memories yet"),
                    MemoryRoot::Present(path) => {
                        print!("{}", search_output(&path, &args.query, scope)?);
                    }
                }
            }
            Ok(())
        }
        cli::Command::Serve(_) => unreachable!("serve never reaches the inspection layer"),
        cli::Command::Web(_) => unreachable!("web never reaches the inspection layer"),
    }
}

#[derive(serde::Serialize)]
struct ListJsonEntry {
    path: String,
    kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    lines: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    latest_version: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
}

fn list_json(root: &Path) -> Result<String, String> {
    let MemoryRoot::Present(root) = inspect_root(root) else {
        return Ok("[]".to_string());
    };
    let latest = store_latest(&root)?;
    let mut entries = Vec::new();
    for (line_count, relative, _key) in crate::ops::walk(&root, &root, &root)? {
        if relative.ends_with('/') {
            entries.push(ListJsonEntry {
                path: relative,
                kind: "dir",
                lines: None,
                latest_version: None,
                description: None,
            });
        } else {
            let meta = latest.get(&relative);
            entries.push(ListJsonEntry {
                path: relative,
                kind: "file",
                lines: line_count.parse::<usize>().ok(),
                latest_version: meta.map(|(seq, _)| *seq),
                description: meta.and_then(|(_, d)| d.clone()),
            });
        }
    }
    serde_json::to_string_pretty(&entries)
        .map_err(|e| format!("Error: cannot serialize list output: {e}"))
}

#[derive(serde::Serialize)]
struct VersionJsonEntry {
    version: u64,
    recorded_at: String,
    cause: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
}

fn versions_json(root: &Path, file: &str) -> Result<String, String> {
    let MemoryRoot::Present(root) = inspect_root(root) else {
        return Ok("[]".to_string());
    };
    let target = paths::resolve(&root, file)?;
    if target.is_root {
        return Err("Error: the memory root itself has no version records".to_string());
    }
    std::fs::symlink_metadata(&target.path).map_err(|_| missing(file))?;
    let rel = ops::rel_key(&root, &target)?;
    let records = versions::read(&versions::store_dir(&root), &rel)?;
    if records.is_empty() {
        return Err(format!(
            "Error: {file} has no version history (it was never changed through this tool)."
        ));
    }
    let entries: Vec<VersionJsonEntry> = records
        .into_iter()
        .map(|r| VersionJsonEntry {
            version: r.seq,
            recorded_at: r.recorded_at,
            cause: r.cause,
            message: r.message,
            description: r.description,
        })
        .collect();
    serde_json::to_string_pretty(&entries)
        .map_err(|e| format!("Error: cannot serialize versions output: {e}"))
}

fn changes_json(root: &Path, timespan: Option<&Timespan>) -> Result<String, String> {
    let MemoryRoot::Present(root) = inspect_root(root) else {
        return Ok("[]".to_string());
    };
    let records = scan_changes(&root, timespan)?;
    serde_json::to_string_pretty(&records)
        .map_err(|e| format!("Error: cannot serialize changes output: {e}"))
}

#[derive(serde::Serialize)]
struct SearchJsonHit {
    path: String,
    score: f32,
    start_line: usize,
    end_line: usize,
    excerpt: String,
    chunk: String,
}

fn search_json(root: &Path, query: &str, scope: &str) -> Result<String, String> {
    let hits = crate::search::search_with_model(root, query, scope, crate::search::DEFAULT_LIMIT)?;
    let out: Vec<SearchJsonHit> = hits
        .into_iter()
        .map(|h| SearchJsonHit {
            path: h.path,
            score: h.score,
            start_line: h.start_line,
            end_line: h.end_line,
            excerpt: h.excerpt,
            chunk: h.chunk,
        })
        .collect();
    serde_json::to_string_pretty(&out)
        .map_err(|e| format!("Error: cannot serialize search output: {e}"))
}

/// The output of `search`: the ranked files, each with its score, matching line
/// range, and an excerpt. Building the derived index here is the only
/// filesystem change `search` may make; it never touches the memory root or the
/// version store (spec: `cli-inspection` — Search does not modify memory).
fn search_output(root: &Path, query: &str, scope: &str) -> Result<String, String> {
    let hits = crate::search::search_with_model(root, query, scope, crate::search::DEFAULT_LIMIT)?;
    let mut out = String::new();
    for hit in &hits {
        out.push_str(&format!(
            "{}\t{:.3}\tlines {}-{}\n",
            hit.path, hit.score, hit.start_line, hit.end_line
        ));
        for line in hit.excerpt.lines() {
            out.push_str(&format!("    {line}\n"));
        }
    }
    Ok(out)
}

/// The output of `list`: the recursive listing with line counts, or
/// `no memories yet` on a fresh machine.
fn list_output(root: &Path) -> Result<String, String> {
    match inspect_root(root) {
        MemoryRoot::Missing(_) => Ok("no memories yet\n".to_string()),
        MemoryRoot::Present(root) => list(&root),
    }
}

/// The `list` listing: every file and directory under the root, files with
/// their line count, available version range, and description when they have
/// one, directories with a trailing slash.
fn list(root: &Path) -> Result<String, String> {
    let latest = store_latest(root)?;
    let mut out = String::new();
    for (line_count, relative, _key) in crate::ops::walk(root, root, root)? {
        if relative.ends_with('/') {
            out.push_str(&format!("{relative}\n"));
        } else {
            // Seq numbers are per-path and contiguous, so the last recorded
            // seq names every available version.
            let entry = latest.get(&relative);
            let versions = entry
                .map(|(last, _)| format_versions(*last))
                .unwrap_or_else(|| "-".to_string());
            match entry.and_then(|(_, description)| description.clone()) {
                Some(description) => {
                    out.push_str(&format!(
                        "{relative}\t{line_count}\t{versions}\t{description}\n"
                    ));
                }
                None => out.push_str(&format!("{relative}\t{line_count}\t{versions}\n")),
            }
        }
    }
    Ok(out)
}

/// The available version range for one recorded path (`v1` for a single
/// version, `v1..vN` otherwise).
fn format_versions(last: u64) -> String {
    if last == 1 {
        "v1".to_string()
    } else {
        format!("v1..v{last}")
    }
}

/// The last recorded seq and description per store path, keyed by display
/// path: one read per store file, the same scan shape the `changes` log uses
/// (design D4).
fn store_latest(
    root: &Path,
) -> Result<std::collections::HashMap<String, (u64, Option<String>)>, String> {
    let store = crate::versions::store_dir(root);
    let mut latest = std::collections::HashMap::new();
    if store.is_dir() {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&store)
            .map_err(|e| {
                format!(
                    "Error: cannot read the version store {}: {e}",
                    store.display()
                )
            })?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| {
                format!(
                    "Error: cannot read the version store {}: {e}",
                    store.display()
                )
            })?
            .into_iter()
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "jsonl"))
            .map(|entry| entry.path())
            .collect();
        files.sort();
        let mut seen = std::collections::HashSet::new();
        for file in files {
            let encoded = file
                .file_stem()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let rel = crate::versions::decode_key(&encoded);
            if !seen.insert(rel.clone()) {
                continue;
            }
            if let Some(meta) = crate::versions::latest_meta(&store, &rel)? {
                latest.insert(rel, meta);
            }
        }
    }
    Ok(latest)
}

/// The `show` subcommand: print one memory file (or one recorded version),
/// raw or rendered per the TTY gate (design D2).
fn show(cli_root: Option<&Path>, args: &cli::ShowArgs) -> Result<(), String> {
    let root = resolve_root_with(cli_root)?;
    let root = match root {
        MemoryRoot::Missing(_) => {
            print!("no memories yet");
            return Ok(());
        }
        MemoryRoot::Present(path) => path,
    };
    let content = show_content(&root, args)?;
    if force_raw(args.raw, args.render, std::io::stdout().is_terminal()) {
        print!("{content}");
        if !content.is_empty() && !content.ends_with('\n') {
            println!();
        }
    } else {
        termimad::print_text(&content);
    }
    Ok(())
}

/// Whether `show` prints raw content: `--raw` forces it, `--render` forces
/// rendering, otherwise stdout decides (raw when piped). `--raw` wins when
/// both flags are set (design D2).
fn force_raw(raw: bool, render: bool, stdout_is_terminal: bool) -> bool {
    raw || !(render || stdout_is_terminal)
}

/// The content `show` prints: the live file's content, or the content recorded
/// for the selected version.
fn show_content(root: &Path, args: &cli::ShowArgs) -> Result<String, String> {
    let target = paths::resolve(root, &args.file)?;
    if target.is_root {
        return Err(format!("Error: {} is a directory", args.file));
    }
    let meta = std::fs::symlink_metadata(&target.path).map_err(|_| missing(&args.file))?;
    if meta.is_dir() {
        return Err(format!("Error: The path {} is a directory", args.file));
    }
    match args.version {
        None => std::fs::read_to_string(&target.path).map_err(|e| {
            format!(
                "Error: The path {} is not a readable text file: {e}",
                args.file
            )
        }),
        Some(version) => {
            let store = versions::store_dir(root);
            let record = ops::record_at(&store, root, &args.file, &target, version as i64)?;
            Ok(record.content)
        }
    }
}

fn missing(display: &str) -> String {
    format!("Error: The path {display} does not exist. Please provide a valid path.")
}

/// A parsed `changes` timespan (design D3): no date library, the grammar
/// compiles against the stored `YYYY-MM-DDTHH:MM:SSZ` timestamp format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Timespan {
    /// Every recorded change.
    All,
    /// A rolling window of this many seconds before now.
    Window(u64),
    /// Every change from the start of this day (days since the epoch) on.
    Since(i64),
    /// Changes within `start..=end`, both days inclusive (days since epoch).
    Range { start: i64, end: i64 },
}

/// Seconds in an hour / day / week; `m` is a rolling 30-day window, not a
/// calendar month (design D3).
const HOUR: u64 = 3_600;
const DAY: u64 = 86_400;
const WEEK: u64 = 7 * DAY;
const MONTH: u64 = 30 * DAY;

/// Parse a timespan per the grammar: `<n>h`, `<n>d`, `<n>w`, `<n>m`,
/// `YYYY-MM-DD`, `START..END`, or `all`. Used as the clap value parser for
/// `changes`, so an error text becomes a usage error naming the value.
pub fn parse_timespan(spec: &str) -> Result<Timespan, String> {
    if spec == "all" {
        return Ok(Timespan::All);
    }
    if let Ok(seconds) = parse_duration(spec) {
        return Ok(Timespan::Window(seconds));
    }
    if let Some((start, end)) = spec.split_once("..") {
        let (start, end) = match (parse_date(start), parse_date(end)) {
            (Ok(start), Ok(end)) => (start, end),
            _ => {
                return Err(format!(
                    "invalid timespan `{spec}`; expected <n>h, <n>d, <n>w, <n>m, YYYY-MM-DD, START..END, or all"
                ));
            }
        };
        if start > end {
            return Err(format!(
                "invalid timespan `{spec}`: the range start is after its end"
            ));
        }
        return Ok(Timespan::Range { start, end });
    }
    if let Ok(days) = parse_date(spec) {
        return Ok(Timespan::Since(days));
    }
    Err(format!(
        "invalid timespan `{spec}`; expected <n>h, <n>d, <n>w, <n>m, YYYY-MM-DD, START..END, or all"
    ))
}

/// `<n>` followed by one of the duration suffixes, to seconds.
fn parse_duration(spec: &str) -> Result<u64, ()> {
    let (digits, suffix) = spec.split_at(spec.len().checked_sub(1).ok_or(())?);
    let unit = match suffix {
        "h" => HOUR,
        "d" => DAY,
        "w" => WEEK,
        "m" => MONTH,
        _ => return Err(()),
    };
    let count: u64 = digits.parse().map_err(|_| ())?;
    if count == 0 {
        return Err(());
    }
    Ok(count * unit)
}

/// A `YYYY-MM-DD` date, as days since the Unix epoch.
fn parse_date(spec: &str) -> Result<i64, ()> {
    let bytes = spec.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(());
    }
    let year: i64 = spec[..4].parse().map_err(|_| ())?;
    let month: u32 = spec[5..7].parse().map_err(|_| ())?;
    let day: u32 = spec[8..10].parse().map_err(|_| ())?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(());
    }
    let days = days_from_civil(year, month, day);
    if crate::versions::civil_from_days(days) != (year, month, day) {
        return Err(());
    }
    Ok(days)
}

/// `(year, month, day)` in the proleptic Gregorian calendar to days since the
/// Unix epoch (Hinnant's `days_from_civil`, inverse of `civil_from_days`).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64; // [0, 399]
    let mp = if m > 2 { m - 3 } else { m + 9 } as u64; // [0, 11]
    let doy = (153 * mp + 2) / 5 + u64::from(d) - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    era * 146_097 + doe as i64 - 719_468
}

/// The `[start, end)` cutoff pair of `YYYY-MM-DDTHH:MM:SSZ` strings for a
/// timespan, computed against `now` (seconds since the epoch). Stored
/// timestamps sort lexicographically in chronological order, so filtering is
/// a plain string comparison.
fn cutoffs(timespan: &Timespan, now: u64) -> (String, String) {
    const DAWN: &str = "0000-01-01T00:00:00Z";
    const FAR_FUTURE: &str = "9999-12-31T23:59:59Z";
    match timespan {
        Timespan::All => (DAWN.to_string(), FAR_FUTURE.to_string()),
        Timespan::Window(seconds) => (
            crate::versions::format_utc(now.saturating_sub(*seconds)),
            // Timestamps have second resolution, so the exclusive upper bound
            // of `now + 1` keeps changes made in the query's own second
            // visible.
            crate::versions::format_utc(now.saturating_add(1)),
        ),
        Timespan::Since(days) => (day_start(*days), FAR_FUTURE.to_string()),
        Timespan::Range { start, end } => (day_start(*start), day_start(end + 1)),
    }
}

/// The start of a day (days since the epoch) as a stored timestamp.
fn day_start(days: i64) -> String {
    let (year, month, day) = crate::versions::civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}T00:00:00Z")
}

/// The output of `changes`: one line per recorded change across all files,
/// newest first; `no memories yet` on a fresh machine.
fn changes_output(root: &Path, timespan: Option<&Timespan>) -> Result<String, String> {
    match inspect_root(root) {
        MemoryRoot::Missing(_) => Ok("no memories yet\n".to_string()),
        MemoryRoot::Present(root) => changes(&root, timespan),
    }
}

/// One recorded change in structured form (design D5): the version record
/// plus its `+N -M` line-count summary against the previous version. Shared
/// by the CLI `changes` text output and the web JSON API.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ChangeRecord {
    /// UTC timestamp of the change (`YYYY-MM-DDTHH:MM:SSZ`).
    pub recorded_at: String,
    /// Path of the memory file, relative to the memory root.
    pub path: String,
    /// Per-path 1-based sequence number.
    pub seq: u64,
    /// The command that produced this version.
    pub cause: String,
    /// Lines added against the previous version.
    pub added: usize,
    /// Lines removed against the previous version.
    pub removed: usize,
    /// The description in effect at this version, when the file has one.
    pub description: Option<String>,
    /// Whether this version changed the description against the previous one.
    pub description_changed: bool,
    /// What this change did, when its record carries a message.
    pub message: Option<String>,
}

/// The structured store scan behind `changes` (design D5): every recorded
/// change across all files, filtered by the timespan cutoff, newest first
/// with a path/seq tiebreak. `None` timespan means the CLI default (7d); the
/// web feed passes `Some(&Timespan::All)`.
pub fn scan_changes(root: &Path, timespan: Option<&Timespan>) -> Result<Vec<ChangeRecord>, String> {
    const DEFAULT: Timespan = Timespan::Window(7 * DAY);
    let (start, end) = cutoffs(timespan.unwrap_or(&DEFAULT), crate::versions::now_secs());

    let store = crate::versions::store_dir(root);
    let mut per_path: Vec<Vec<crate::versions::Record>> = Vec::new();
    if store.is_dir() {
        let mut files: Vec<PathBuf> = std::fs::read_dir(&store)
            .map_err(|e| {
                format!(
                    "Error: cannot read the version store {}: {e}",
                    store.display()
                )
            })?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| {
                format!(
                    "Error: cannot read the version store {}: {e}",
                    store.display()
                )
            })?
            .into_iter()
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "jsonl"))
            .map(|entry| entry.path())
            .collect();
        files.sort();
        let mut seen = std::collections::HashSet::new();
        for file in files {
            // Decode the store file name back to the recorded path.
            let encoded = file
                .file_stem()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let rel = crate::versions::decode_key(&encoded);
            if !seen.insert(rel.clone()) {
                continue;
            }
            per_path.push(crate::versions::read(&store, &rel)?);
        }
    }

    let mut records: Vec<ChangeRecord> = Vec::new();
    for path_records in &per_path {
        for (index, record) in path_records.iter().enumerate() {
            if record.recorded_at.as_str() < start.as_str()
                || record.recorded_at.as_str() >= end.as_str()
            {
                continue;
            }
            let previous = if index == 0 {
                ""
            } else {
                path_records[index - 1].content.as_str()
            };
            let previous_description = if index == 0 {
                None
            } else {
                path_records[index - 1].description.as_deref()
            };
            let (added, removed) = ops::diff_counts(previous, &record.content);
            records.push(ChangeRecord {
                recorded_at: record.recorded_at.clone(),
                // A record an earlier Windows build wrote carries `\`
                // separators; every surface prints the canonical `/` form.
                path: crate::versions::canonical_path(&record.path),
                seq: record.seq,
                cause: record.cause.clone(),
                added,
                removed,
                description: record.description.clone(),
                description_changed: record.description.as_deref() != previous_description,
                message: record.message.clone(),
            });
        }
    }
    // Newest first; ties are stable on path, then seq (design D4).
    records.sort_by(|a, b| {
        b.recorded_at
            .cmp(&a.recorded_at)
            .then_with(|| a.path.cmp(&b.path))
            .then_with(|| a.seq.cmp(&b.seq))
    });
    Ok(records)
}

/// The `changes` global log: the shared structured scan (design D5) printed
/// as date, time, path, cause, and the `+N -M` line-count summary, with the
/// change's message appended last (empty when the record has none).
fn changes(root: &Path, timespan: Option<&Timespan>) -> Result<String, String> {
    let mut out = String::new();
    for record in scan_changes(root, timespan)? {
        out.push_str(&format!(
            "{} {}\t{}\t{}\t+{} -{}\t{}\n",
            &record.recorded_at[..10],
            &record.recorded_at[11..19],
            record.path,
            record.cause,
            record.added,
            record.removed,
            record.message.as_deref().unwrap_or("")
        ));
    }
    Ok(out)
}

/// The output of `versions`: the file's version records as a table of
/// version, UTC timestamp, cause, and message, oldest first; `no memories yet`
/// on a fresh machine.
fn versions_output(root: &Path, file: &str) -> Result<String, String> {
    match inspect_root(root) {
        MemoryRoot::Missing(_) => Ok("no memories yet\n".to_string()),
        MemoryRoot::Present(root) => versions_table(&root, file),
    }
}

/// The `versions` table for one memory file.
fn versions_table(root: &Path, file: &str) -> Result<String, String> {
    let target = paths::resolve(root, file)?;
    if target.is_root {
        return Err("Error: the memory root itself has no version records".to_string());
    }
    std::fs::symlink_metadata(&target.path).map_err(|_| missing(file))?;
    let rel = ops::rel_key(root, &target)?;
    let records = versions::read(&versions::store_dir(root), &rel)?;
    if records.is_empty() {
        return Err(format!(
            "Error: {file} has no version history (it was never changed through this tool)."
        ));
    }
    let mut out = String::new();
    for record in &records {
        out.push_str(&format!(
            "v{}\t{}\t{}\t{}\n",
            record.seq,
            record.recorded_at,
            record.cause,
            record.message.as_deref().unwrap_or("")
        ));
    }
    Ok(out)
}

/// What an inspection command finds at the memory root: a usable root, or the
/// fresh-machine condition reported as `no memories yet`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryRoot {
    /// The memory root exists; run the command against it.
    Present(PathBuf),
    /// No memory root: report `no memories yet`, exit zero, change nothing.
    Missing(PathBuf),
}

impl MemoryRoot {
    /// The root path, whether present or not.
    pub fn path(&self) -> &Path {
        match self {
            MemoryRoot::Present(path) | MemoryRoot::Missing(path) => path,
        }
    }
}

/// Resolve the memory root without ever creating it: `root::resolve` only
/// computes the path, and existence decides the fresh-machine condition.
pub fn resolve_root_with(cli_root: Option<&Path>) -> Result<MemoryRoot, String> {
    let root = root::resolve_with(cli_root)
        .map_err(|e| format!("Error: cannot locate the memory root: {e}"))?;
    Ok(inspect_root(&root))
}

fn inspect_root(root: &Path) -> MemoryRoot {
    if root.exists() {
        MemoryRoot::Present(root.to_path_buf())
    } else {
        MemoryRoot::Missing(root.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;

    #[test]
    fn fresh_machine_reports_missing_root_without_creating_anything() {
        let home = temp_dir("inspect-fresh");
        let root = root::root_in(&home);
        assert!(!root.exists(), "the test needs a machine with no memory");

        assert_eq!(inspect_root(&root), MemoryRoot::Missing(root.clone()));
        assert!(!root.exists(), "resolving must not create the root");
        assert!(
            !crate::versions::store_dir(&root).exists(),
            "resolving must not create the version store"
        );
    }

    #[test]
    fn existing_root_is_present() {
        let home = temp_dir("inspect-existing");
        let root = root::root_in(&home);
        std::fs::create_dir_all(&root).unwrap();

        assert_eq!(inspect_root(&root), MemoryRoot::Present(root));
    }

    #[test]
    fn list_names_nested_files_with_line_counts() {
        let root = root::root_in(&temp_dir("inspect-list"));
        std::fs::create_dir_all(root.join("projects/alpha")).unwrap();
        std::fs::write(root.join("MEMORY.md"), "one\ntwo\nthree\n").unwrap();
        std::fs::write(root.join("projects/alpha/notes.txt"), "x\n").unwrap();

        let out = list_output(&root).unwrap();
        assert!(out.contains("MEMORY.md\t3"), "{out}");
        assert!(out.contains("projects/\n"), "{out}");
        assert!(out.contains("projects/alpha/notes.txt\t1"), "{out}");
    }

    #[test]
    fn list_shows_available_version_ranges() {
        let home = temp_dir("inspect-list-versions");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/edited.md", "one\n"),
        )
        .unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/edited.md", "two\n"),
        )
        .unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/edited.md", "three\n"),
        )
        .unwrap();
        ops::run(&root, &memory_args("create", "/memories/once.md", "only\n")).unwrap();
        std::fs::write(root.join("by-hand.md"), "never recorded\n").unwrap();

        let out = list_output(&root).unwrap();
        assert!(out.contains("edited.md\t1\tv1..v3"), "{out}");
        assert!(out.contains("once.md\t1\tv1"), "{out}");
        assert!(
            out.contains("by-hand.md\t1\t-"),
            "unrecorded files show no versions: {out}"
        );
    }

    #[test]
    fn list_on_a_fresh_machine_prints_no_memories_yet_and_creates_nothing() {
        let root = root::root_in(&temp_dir("inspect-list-fresh"));
        assert!(!root.exists());

        let out = list_output(&root).unwrap();
        assert_eq!(out, "no memories yet\n");
        assert!(!root.exists(), "listing must not create the root");
        assert!(
            !crate::versions::store_dir(&root).exists(),
            "listing must not create the version store"
        );
    }

    fn show_args(file: &str, version: Option<u64>) -> cli::ShowArgs {
        cli::ShowArgs {
            file: file.to_string(),
            version,
            raw: false,
            render: false,
        }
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

    #[test]
    fn list_shows_descriptions() {
        let home = temp_dir("inspect-list-descriptions");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let mut described = memory_args("create", "/memories/described.md", "one\n");
        described.description = Some("What described.md is".to_string());
        ops::run(&root, &described).unwrap();
        ops::run(&root, &memory_args("create", "/memories/plain.md", "two\n")).unwrap();

        let out = list_output(&root).unwrap();
        assert!(
            out.contains("described.md\t1\tv1\tWhat described.md is"),
            "{out}"
        );
        let plain = out.lines().find(|line| line.contains("plain.md")).unwrap();
        assert_eq!(
            plain.matches('\t').count(),
            2,
            "an undescribed file shows no description column: {plain}"
        );
    }

    #[test]
    fn show_prints_live_and_recorded_content() {
        let home = temp_dir("inspect-show");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/notes.md", "first draft\n"),
        )
        .unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/notes.md", "second draft\n"),
        )
        .unwrap();

        let live = show_content(&root, &show_args("notes.md", None)).unwrap();
        assert_eq!(live, "second draft\n");
        let past = show_content(&root, &show_args("notes.md", Some(1))).unwrap();
        assert_eq!(past, "first draft\n", "version 1 is the recorded content");
    }

    #[test]
    fn show_unknown_version_names_the_available_range() {
        let home = temp_dir("inspect-show-range");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(&root, &memory_args("create", "/memories/notes.md", "one\n")).unwrap();

        let err = show_content(&root, &show_args("notes.md", Some(5))).unwrap_err();
        assert!(err.contains("no version 5"), "{err}");
        assert!(err.contains("1..=1"), "{err}");
        assert!(err.contains("notes.md"), "{err}");
    }

    #[test]
    fn show_missing_file_names_the_path() {
        let home = temp_dir("inspect-show-missing");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();

        let err = show_content(&root, &show_args("gone.md", None)).unwrap_err();
        assert!(err.contains("gone.md"), "{err}");
        let err = show_content(&root, &show_args("gone.md", Some(1))).unwrap_err();
        assert!(err.contains("gone.md"), "{err}");
    }

    #[test]
    fn show_gate_forces_raw_over_render_and_follows_stdout() {
        // `--raw` always forces raw, even with `--render` (design D2).
        assert!(force_raw(true, true, true));
        assert!(force_raw(true, false, false));
        // `--render` forces rendering, even into a pipe.
        assert!(!force_raw(false, true, false));
        // Default: follow stdout.
        assert!(force_raw(false, false, false), "piped stdout prints raw");
        assert!(!force_raw(false, false, true), "terminal stdout renders");
    }

    #[test]
    fn versions_lists_three_records_oldest_first() {
        let home = temp_dir("inspect-versions");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(&root, &memory_args("create", "/memories/notes.md", "one\n")).unwrap();
        ops::run(&root, &memory_args("create", "/memories/notes.md", "two\n")).unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/notes.md", "three\n"),
        )
        .unwrap();

        let out = versions_table(&root, "notes.md").unwrap();
        let v1 = out.find("v1").expect("v1 row");
        let v2 = out.find("v2").expect("v2 row");
        let v3 = out.find("v3").expect("v3 row");
        assert!(v1 < v2 && v2 < v3, "oldest first: {out}");
        // Version, UTC timestamp, cause, message per row.
        assert!(out.contains("v1\t") && out.contains("v3\t"), "{out}");
        let v1_row = &out[v1..v2];
        assert!(v1_row.contains("create"), "shows the cause: {v1_row}");
        assert!(
            v1_row[3..].starts_with("20") && v1_row.contains('T') && v1_row.contains('Z'),
            "shows a UTC timestamp: {v1_row}"
        );
    }

    #[test]
    fn versions_table_shows_each_change_message() {
        let home = temp_dir("inspect-versions-messages");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let mut first = memory_args("create", "/memories/notes.md", "one\n");
        first.message = Some("created notes".to_string());
        ops::run(&root, &first).unwrap();
        let mut second = memory_args("create", "/memories/notes.md", "two\n");
        second.message = Some("changed the value".to_string());
        ops::run(&root, &second).unwrap();

        let out = versions_table(&root, "notes.md").unwrap();
        assert!(out.contains("\tcreated notes"), "{out}");
        assert!(out.contains("\tchanged the value"), "{out}");
    }

    #[test]
    fn versions_table_shows_no_message_when_a_record_has_none() {
        let home = temp_dir("inspect-versions-no-message");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        std::fs::write(root.join("old.md"), "one\n").unwrap();
        let store = crate::versions::store_dir(&root);
        std::fs::create_dir_all(&store).unwrap();
        // A record written before messages existed.
        std::fs::write(
            store.join(format!("{}.jsonl", crate::versions::encode_key("old.md"))),
            concat!(
                r#"{"path":"old.md","seq":1,"content":"one\n","cause":"create","recorded_at":"2027-01-01T10:00:00Z"}"#,
                "\n",
            ),
        )
        .unwrap();

        let out = versions_table(&root, "old.md").unwrap();
        let line = out.lines().next().unwrap();
        let columns: Vec<&str> = line.split('\t').collect();
        assert_eq!(
            columns.len(),
            4,
            "version / timestamp / cause / message: {line}"
        );
        assert!(columns[3].is_empty(), "no message content: {line}");
    }

    #[test]
    fn versions_without_records_names_the_path() {
        let home = temp_dir("inspect-versions-empty");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        std::fs::write(root.join("by-hand.md"), "edited outside the tool\n").unwrap();

        let err = versions_table(&root, "by-hand.md").unwrap_err();
        assert!(err.contains("by-hand.md"), "names the path: {err}");
        assert!(err.contains("no version history"), "{err}");
    }

    const NOW: u64 = 1_800_000_000; // 2027-01-15T08:00:00Z, a fixed "now"

    #[test]
    fn timespan_grammar_is_table_driven() {
        use Timespan::*;
        // Duration suffixes.
        assert_eq!(parse_timespan("24h"), Ok(Window(24 * HOUR)));
        assert_eq!(parse_timespan("7d"), Ok(Window(7 * DAY)));
        assert_eq!(parse_timespan("2w"), Ok(Window(2 * WEEK)));
        assert_eq!(
            parse_timespan("3m"),
            Ok(Window(3 * MONTH)),
            "`m` is a rolling 30-day window"
        );
        // Absolute date and range.
        let first = days_from_civil(2026, 11, 1);
        let last = days_from_civil(2026, 10, 31);
        assert_eq!(parse_timespan("2026-11-01"), Ok(Since(first)));
        assert_eq!(
            parse_timespan("2026-10-01..2026-10-31"),
            Ok(Range {
                start: days_from_civil(2026, 10, 1),
                end: last
            })
        );
        assert_eq!(parse_timespan("all"), Ok(All));
    }

    #[test]
    fn invalid_timespans_name_the_value() {
        for spec in [
            "",
            "7",
            "7x",
            "x",
            "d7",
            "0d",
            "2026-13-01",
            "2026-00-05",
            "2026-2-3",
            "01-02-2026",
            "bogus",
        ] {
            let err = parse_timespan(spec).unwrap_err();
            assert!(
                err.contains(spec),
                "names the invalid value {spec:?}: {err}"
            );
        }
    }

    #[test]
    fn reversed_range_is_rejected() {
        let err = parse_timespan("2026-10-31..2026-10-01").unwrap_err();
        assert!(err.contains("after its end"), "{err}");
        assert!(err.contains("2026-10-31..2026-10-01"), "{err}");
    }

    #[test]
    fn cutoffs_are_half_open_timestamp_strings() {
        use Timespan::*;
        // A rolling window ends at now, starts window seconds before.
        let (start, end) = cutoffs(&Window(2 * DAY), NOW);
        assert_eq!(start, "2027-01-13T08:00:00Z");
        assert_eq!(
            end, "2027-01-15T08:00:01Z",
            "second resolution keeps the query second visible"
        );
        // The 30-day `m` semantics: 3m is exactly 90 days.
        let (start, _) = cutoffs(&Window(3 * MONTH), NOW);
        assert_eq!(start, "2026-10-17T08:00:00Z");
        // An absolute date starts at that day's 00:00:00Z.
        let (start, end) = cutoffs(&Since(days_from_civil(2026, 11, 1)), NOW);
        assert_eq!(start, "2026-11-01T00:00:00Z");
        assert_eq!(end, FAR_FUTURE_END);
        // A range includes its end day: cutoff_end is the day after.
        let (start, end) = cutoffs(
            &Range {
                start: days_from_civil(2026, 10, 1),
                end: days_from_civil(2026, 10, 31),
            },
            NOW,
        );
        assert_eq!(start, "2026-10-01T00:00:00Z");
        assert_eq!(end, "2026-11-01T00:00:00Z");
        // `all` spans everything.
        assert_eq!(cutoffs(&All, NOW).0, DAWN_START);
    }

    const DAWN_START: &str = "0000-01-01T00:00:00Z";
    const FAR_FUTURE_END: &str = "9999-12-31T23:59:59Z";

    #[test]
    fn changes_normalises_a_legacy_windows_path() {
        let home = temp_dir("inspect-changes-legacy");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let store = crate::versions::store_dir(&root);
        std::fs::create_dir_all(&store).unwrap();
        // The store file an earlier Windows build wrote for the same file.
        let record = serde_json::json!({
            "path": "projects\\alpha\\a.txt",
            "seq": 1,
            "content": "one\n",
            "cause": "create",
            "recorded_at": "2027-01-03T08:00:00Z",
        })
        .to_string();
        std::fs::write(
            store.join(format!(
                "{}.jsonl",
                crate::versions::encode_key("projects\\alpha\\a.txt")
            )),
            record + "\n",
        )
        .unwrap();

        let scanned = scan_changes(&root, Some(&Timespan::All)).unwrap();
        assert_eq!(scanned[0].path, "projects/alpha/a.txt");

        let out = changes_output(&root, Some(&Timespan::All)).unwrap();
        assert!(out.contains("projects/alpha/a.txt\tcreate\t+1 -0"), "{out}");
        assert!(!out.contains('\\'), "no backslash survives: {out}");
    }

    #[test]
    fn changes_orders_multi_file_records_newest_first() {
        let home = temp_dir("inspect-changes");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let store = crate::versions::store_dir(&root);
        std::fs::create_dir_all(&store).unwrap();
        // Store files written directly, with controlled timestamps: a.txt
        // edited on 01-05, b.txt created on 01-03, a.txt created on 01-01,
        // and two same-second records whose order is the path/seq tiebreak.
        let record = |path: &str, seq: u64, content: &str, cause: &str, at: &str| {
            serde_json::json!({
                "path": path, "seq": seq, "content": content,
                "cause": cause, "recorded_at": at,
            })
            .to_string()
        };
        std::fs::write(
            store.join(format!("{}.jsonl", crate::versions::encode_key("a.txt"))),
            format!(
                "{}\n{}\n",
                record("a.txt", 1, "a1\na2\na3\n", "create", "2027-01-01T10:00:00Z"),
                record(
                    "a.txt",
                    2,
                    "a1\na2\na3b\n",
                    "str_replace",
                    "2027-01-05T12:30:00Z"
                ),
            ),
        )
        .unwrap();
        std::fs::write(
            store.join(format!("{}.jsonl", crate::versions::encode_key("b.txt"))),
            record("b.txt", 1, "b1\n", "create", "2027-01-03T08:00:00Z") + "\n",
        )
        .unwrap();
        std::fs::write(
            store.join(format!("{}.jsonl", crate::versions::encode_key("c1.txt"))),
            record("c1.txt", 1, "same\n", "create", "2027-01-04T09:00:00Z") + "\n",
        )
        .unwrap();
        std::fs::write(
            store.join(format!("{}.jsonl", crate::versions::encode_key("c2.txt"))),
            record("c2.txt", 1, "same\n", "create", "2027-01-04T09:00:00Z") + "\n",
        )
        .unwrap();

        let out = changes_output(&root, Some(&Timespan::All)).unwrap();
        let a_edit = out
            .find("a.txt\tstr_replace\t+1 -1")
            .expect("a.txt edit row");
        let c1 = out.find("c1.txt\tcreate\t+1 -0").expect("c1 row");
        let c2 = out.find("c2.txt\tcreate\t+1 -0").expect("c2 row");
        let b = out.find("b.txt\tcreate\t+1 -0").expect("b.txt row");
        let a_create = out.find("a.txt\tcreate\t+3 -0").expect("a.txt create row");
        // Newest first, with same-second records stable on path then seq.
        let order = [a_edit, c1, c2, b, a_create];
        assert!(order.windows(2).all(|w| w[0] < w[1]), "ordered rows: {out}");
        // Date, time, path, cause, summary, message columns on every line.
        for line in out.lines() {
            let columns: Vec<&str> = line.split('\t').collect();
            assert_eq!(
                columns.len(),
                5,
                "date time / path / cause / summary / message: {line}"
            );
            assert!(columns[0].contains(' ') && columns[0].len() == 19, "{line}");
            assert!(
                columns[4].is_empty(),
                "these records carry no message: {line}"
            );
        }
    }

    #[test]
    fn changes_log_shows_each_change_message() {
        let home = temp_dir("inspect-changes-messages");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let mut created = memory_args("create", "/memories/notes.md", "one\n");
        created.message = Some("created notes".to_string());
        ops::run(&root, &created).unwrap();

        let out = changes_output(&root, Some(&Timespan::All)).unwrap();
        assert!(
            out.contains("notes.md\tcreate\t+1 -0\tcreated notes"),
            "{out}"
        );
    }

    #[test]
    fn changes_filters_by_the_timespan() {
        let home = temp_dir("inspect-changes-filter");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(&root, &memory_args("create", "/memories/old.txt", "old\n")).unwrap();
        // The record is seconds old; a zero-length window from the past shows nothing.
        let past = Timespan::Range {
            start: days_from_civil(2020, 1, 1),
            end: days_from_civil(2020, 1, 2),
        };
        let out = changes_output(&root, Some(&past)).unwrap();
        assert_eq!(out, "", "no change lines within the window");
    }

    #[test]
    fn changes_default_window_is_seven_days() {
        let home = temp_dir("inspect-changes-default");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/new.txt", "fresh\n"),
        )
        .unwrap();

        let default = changes_output(&root, None).unwrap();
        let explicit = changes_output(&root, Some(&Timespan::Window(7 * DAY))).unwrap();
        assert_eq!(default, explicit, "default timespan behaves like 7d");
        assert!(default.contains("new.txt\tcreate\t+1 -0"), "{default}");
    }

    #[test]
    fn changes_on_a_fresh_machine_is_empty_and_creates_nothing() {
        let root = root::root_in(&temp_dir("inspect-changes-fresh"));
        let out = changes_output(&root, None).unwrap();
        assert_eq!(out, "no memories yet\n");
        assert!(!root.exists(), "must not create the root");
        assert!(
            !crate::versions::store_dir(&root).exists(),
            "must not create the store"
        );
    }

    /// The inspection commands against the real layout (`HOME/.memorija`
    /// with the store beside the root), driven through `ops::run` for the
    /// mutating side, asserting the spec scenarios end to end.
    #[test]
    fn end_to_end_inspection_through_the_real_layout() {
        let home = temp_dir("inspect-e2e");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();

        // create + two edits through the tool: three recorded versions.
        ops::run(
            &root,
            &memory_args("create", "/memories/demo/notes.md", "first draft\n"),
        )
        .unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/demo/notes.md", "second draft\nmore\n"),
        )
        .unwrap();
        ops::run(
            &root,
            &memory_args(
                "create",
                "/memories/demo/notes.md",
                "second draft\nmore\nand more\n",
            ),
        )
        .unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/MEMORY.md", "index\n"),
        )
        .unwrap();

        // list: nested files with line counts and version ranges.
        let out = list_output(&root).unwrap();
        assert!(out.contains("MEMORY.md\t1\tv1"), "{out}");
        assert!(out.contains("demo/"), "{out}");
        assert!(out.contains("demo/notes.md\t3\tv1..v3"), "{out}");

        // show: the live file.
        let out = show_content(&root, &show_args("demo/notes.md", None)).unwrap();
        assert_eq!(out, "second draft\nmore\nand more\n");

        // show <file> <version>: the recorded content, not the live file.
        let out = show_content(&root, &show_args("demo/notes.md", Some(1))).unwrap();
        assert_eq!(out, "first draft\n");

        // versions: all three records, oldest first, with causes.
        let out = versions_table(&root, "demo/notes.md").unwrap();
        let v1 = out.find("v1").expect("v1");
        let v2 = out.find("v2").expect("v2");
        let v3 = out.find("v3").expect("v3");
        assert!(v1 < v2 && v2 < v3, "oldest first: {out}");
        assert!(out.contains("create"), "{out}");

        // changes: every record across files, newest first, with summaries.
        let out = changes_output(&root, Some(&Timespan::All)).unwrap();
        assert!(out.contains("demo/notes.md\tcreate\t+1 -0"), "{out}");
        assert!(out.contains("MEMORY.md\tcreate\t+1 -0"), "{out}");
        let notes_last = out.find("demo/notes.md\tcreate\t+2 -1").unwrap();
        let memory = out.find("MEMORY.md\tcreate\t+1 -0").unwrap();
        assert!(memory < notes_last, "newest first: {out}");

        // unknown version: non-zero error naming the range.
        let err = show_content(&root, &show_args("demo/notes.md", Some(9))).unwrap_err();
        assert!(err.contains("1..=3"), "{err}");
    }

    #[test]
    fn search_prints_ranked_files_with_excerpts() {
        let home = temp_dir("inspect-search");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/deploy.md", "how to deploy\n"),
        )
        .unwrap();
        crate::search::set_search_override(Box::new(|_root, query, _scope, _limit| {
            Ok(vec![crate::search::Hit {
                path: "deploy.md".to_string(),
                score: 0.8,
                start_line: 1,
                end_line: 1,
                excerpt: format!("how to {query}"),
                chunk: format!("how to {query}"),
            }])
        }));

        let out = search_output(&root, "deploy", "").unwrap();
        assert!(out.contains("deploy.md"), "{out}");
        assert!(out.contains("how to deploy"), "{out}");
    }

    #[test]
    fn scan_changes_and_store_latest_deduplicate_legacy_and_canonical_keys() {
        let home = temp_dir("inspect-dedup");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        let store = versions::store_dir(&root);
        std::fs::create_dir_all(&store).unwrap();

        let canonical = store.join("projects%2Fa.md.jsonl");
        let legacy = store.join("projects%5Ca.md.jsonl");
        let rec = serde_json::json!({
            "path": "projects/a.md",
            "seq": 1,
            "content": "hello\n",
            "cause": "create",
            "recorded_at": "2026-12-01T10:00:00Z",
            "description": "alpha"
        });
        let line = format!("{rec}\n");
        std::fs::write(&canonical, &line).unwrap();
        std::fs::write(&legacy, &line).unwrap();

        let changes = scan_changes(&root, Some(&Timespan::All)).unwrap();
        assert_eq!(changes.len(), 1, "canonical path emitted once: {changes:?}");
        let latest = store_latest(&root).unwrap();
        assert_eq!(
            latest.get("projects/a.md"),
            Some(&(1, Some("alpha".to_string())))
        );
    }

    #[test]
    fn parse_date_rejects_invalid_calendar_dates() {
        assert!(parse_timespan("2026-02-31").is_err());
        assert!(parse_timespan("2025-02-29").is_err());
        assert!(parse_timespan("2026-04-31").is_err());
        assert!(parse_timespan("2024-02-29").is_ok());
    }

    #[test]
    fn json_outputs_are_valid_json() {
        let home = temp_dir("inspect-json");
        let root = root::root_in(&home);
        root::ensure(&root).unwrap();
        ops::run(
            &root,
            &memory_args("create", "/memories/note.md", "hello world\n"),
        )
        .unwrap();

        let list_val: serde_json::Value = serde_json::from_str(&list_json(&root).unwrap()).unwrap();
        assert!(
            list_val
                .as_array()
                .unwrap()
                .iter()
                .any(|e| e["path"] == "note.md")
        );

        let ver_val: serde_json::Value =
            serde_json::from_str(&versions_json(&root, "note.md").unwrap()).unwrap();
        assert_eq!(ver_val[0]["version"], 1);

        let chg_val: serde_json::Value =
            serde_json::from_str(&changes_json(&root, Some(&Timespan::All)).unwrap()).unwrap();
        assert_eq!(chg_val[0]["path"], "note.md");

        crate::search::set_search_override(Box::new(|_root, _q, _s, _l| {
            Ok(vec![crate::search::Hit {
                path: "note.md".to_string(),
                score: 0.9,
                start_line: 1,
                end_line: 1,
                excerpt: "hello world".to_string(),
                chunk: "hello world".to_string(),
            }])
        }));
        let sch_val: serde_json::Value =
            serde_json::from_str(&search_json(&root, "hello", "").unwrap()).unwrap();
        assert_eq!(sch_val[0]["path"], "note.md");
    }
}
