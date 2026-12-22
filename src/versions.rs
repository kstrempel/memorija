//! The version record store (spec: `memory-versions`).
//!
//! Every mutation of a memory file appends one immutable record
//! `{ path, seq, content, cause, recorded_at, description?, message? }`, keyed
//! per path with a 1-based sequence number. `description` is the file's
//! description in effect at that version, absent for a file that has none;
//! `message` is what that change did, absent for a record written before
//! messages existed and never inherited from the previous version. Records are plain
//! data — each stored record maps
//! 1:1 to a future database row — and live in a store directory beside the
//! memory root (`~/.memorija/versions`), never inside the visible memory tree.
//!
//! On-disk layout (design open question, resolved for this first cut): one
//! JSON Lines file per recorded path, one record per line. Appending writes a
//! single line to the end; no record is ever rewritten or removed.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// One immutable version of one memory file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Record {
    /// Path of the memory file, relative to the memory root.
    pub path: String,
    /// Per-path 1-based sequence number.
    pub seq: u64,
    /// The file's full content after this change.
    pub content: String,
    /// The command that produced this version (`create`, `str_replace`,
    /// `insert`, `describe`, or `restore`).
    pub cause: String,
    /// UTC timestamp of the change (`YYYY-MM-DDTHH:MM:SSZ`).
    pub recorded_at: String,
    /// The file's description in effect as of this version, when it has one.
    /// Absent in records written before descriptions existed, and omitted from
    /// a record for a file that has no description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// What this change did, a single line, when the command supplied one.
    /// Absent in records written before messages existed. A message is
    /// per-change: it is never inherited from the previous version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// The version store directory for a memory root: a `versions` directory
/// beside the root (`~/.memorija/memories` → `~/.memorija/versions`).
pub fn store_dir(root: &Path) -> PathBuf {
    match root.parent() {
        Some(parent) => parent.join("versions"),
        // A root without a parent cannot have a sibling store.
        None => root.join(".versions"),
    }
}

/// An exclusive advisory lock over one version store, held for the duration of
/// a mutation. Dropping it releases the lock.
pub struct StoreLock {
    _file: std::fs::File,
}

/// Take the store's exclusive advisory lock, blocking until it is free, and
/// create the store directory first so the lock file's parent exists. The lock
/// file is named `.lock`, so the store scans — which read only `*.jsonl` — do
/// not see it.
pub fn lock(store: &Path) -> Result<StoreLock, String> {
    std::fs::create_dir_all(store).map_err(|e| {
        format!(
            "Error: cannot create the version store {}: {e}",
            store.display()
        )
    })?;
    let path = store.join(".lock");
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|e| {
            format!(
                "Error: cannot open the version store lock {}: {e}",
                path.display()
            )
        })?;
    file.lock().map_err(|e| {
        format!(
            "Error: cannot lock the version store {}: {e}",
            store.display()
        )
    })?;
    Ok(StoreLock { _file: file })
}

/// A record that has been appended but not committed. Dropping it without
/// [`PendingRecord::commit`] truncates the store file back to the length it had
/// before the append, so a change that does not land leaves no record.
pub struct PendingRecord {
    file: PathBuf,
    len_before: u64,
    record: Record,
    committed: bool,
}

impl PendingRecord {
    /// Keep the record: the change it describes has landed.
    pub fn commit(mut self) -> Record {
        self.committed = true;
        self.record.clone()
    }
}

impl Drop for PendingRecord {
    fn drop(&mut self) {
        if !self.committed
            && let Ok(file) = std::fs::OpenOptions::new().write(true).open(&self.file)
        {
            let _ = file.set_len(self.len_before);
        }
    }
}

/// Append one record for `rel_path` with the next per-path sequence number and
/// return a guard that keeps it. `description` is the description in effect for
/// this version, or `None` for a file that has none; `message` is what the
/// change did, or `None` for a command that supplies none (`describe`). The
/// guard must be [`PendingRecord::commit`]ed once the change has landed; the
/// caller holds the store [`lock`] around the append and that landing.
pub fn append_pending(
    store: &Path,
    rel_path: &str,
    content: &str,
    cause: &str,
    description: Option<&str>,
    message: Option<&str>,
) -> Result<PendingRecord, String> {
    let file = record_file(store, rel_path)?;
    let len_before = std::fs::metadata(&file).map(|meta| meta.len()).unwrap_or(0);
    let seq = latest_seq(&file)? + 1;
    let record = Record {
        path: rel_path.to_string(),
        seq,
        content: content.to_string(),
        cause: cause.to_string(),
        recorded_at: now_utc(),
        description: description.map(str::to_string),
        message: message.map(str::to_string),
    };
    std::fs::create_dir_all(store).map_err(|e| {
        format!(
            "Error: cannot create the version store {}: {e}",
            store.display()
        )
    })?;
    let mut out = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&file)
        .map_err(|e| {
            format!(
                "Error: cannot write the version store {}: {e}",
                file.display()
            )
        })?;
    serde_json::to_writer(&mut out, &record)
        .map_err(|e| format!("Error: cannot serialize the version record: {e}"))?;
    out.write_all(b"\n")
        .and_then(|_| out.flush())
        .map_err(|e| {
            format!(
                "Error: cannot write the version store {}: {e}",
                file.display()
            )
        })?;
    Ok(PendingRecord {
        file,
        len_before,
        record,
        committed: false,
    })
}

/// All records for `rel_path`, oldest first; empty when the path has none.
pub fn read(store: &Path, rel_path: &str) -> Result<Vec<Record>, String> {
    let file = record_file(store, rel_path)?;
    let raw = match std::fs::read_to_string(&file) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => {
            return Err(format!(
                "Error: cannot read the version store {}: {e}",
                file.display()
            ));
        }
    };
    raw.lines()
        .enumerate()
        .map(|(index, line)| {
            serde_json::from_str(line).map_err(|e| {
                format!(
                    "Error: corrupt version record (line {}) in {}: {e}",
                    index + 1,
                    file.display()
                )
            })
        })
        .collect()
}

/// The store file holding `rel_path`'s records: the relative path,
/// percent-encoded onto a single file name.
fn record_file(store: &Path, rel_path: &str) -> Result<PathBuf, String> {
    if rel_path.is_empty() {
        return Err("Error: the memory root itself has no version records".to_string());
    }
    let canonical = store.join(format!("{}.jsonl", encode_key(rel_path)));
    if canonical.exists() {
        return Ok(canonical);
    }
    // A store written before paths were canonical spells `/` as `\`. Reading
    // and appending through that file keeps one history for the path instead of
    // starting a second one at seq 1. The fallback is a lookup only, so a
    // canonical file always wins and a Unix name that really contains a
    // backslash keeps its own store file.
    if rel_path.contains('/') {
        let legacy = store.join(format!(
            "{}.jsonl",
            encode_key(&rel_path.replace('/', "\\"))
        ));
        if legacy.exists() {
            return Ok(legacy);
        }
    }
    Ok(canonical)
}

/// Encode a relative path into one file-name component: `/` becomes `%2F`
/// and every byte outside `[A-Za-z0-9._-]` becomes `%XX`, so the mapping is
/// collision-free.
pub(crate) fn encode_key(rel_path: &str) -> String {
    let mut out = String::with_capacity(rel_path.len());
    for byte in rel_path.bytes() {
        match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'.' | b'_' | b'-' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// The inverse of [`encode_key`]: decode a percent-encoded store file name
/// (without its `.jsonl` suffix) back to the recorded relative path.
pub fn decode_key(encoded: &str) -> String {
    let bytes = encoded.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let Ok(byte) = std::str::from_utf8(&bytes[index + 1..index + 3])
                .map_err(|_| ())
                .and_then(|hex| u8::from_str_radix(hex, 16).map_err(|_| ()))
        {
            out.push(byte);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    canonical_path(&String::from_utf8_lossy(&out))
}

/// A recorded path's canonical spelling: `/` between segments on every
/// platform.
///
/// A store file written by an earlier Windows build decodes to a path with `\`
/// separators. Every surface that prints or keys a recorded path reads through
/// this, so one file's history is not split by the spelling a build chose.
pub(crate) fn canonical_path(path: &str) -> String {
    path.replace('\\', "/")
}

/// The description of a path's latest record, or `None` when the path has no
/// records or its latest record carries no description.
pub fn latest_description(store: &Path, rel_path: &str) -> Result<Option<String>, String> {
    Ok(latest_meta(store, rel_path)?.and_then(|(_, description)| description))
}

/// The `(seq, description)` of a path's latest record, or `None` when the
/// path has no records. Reads only the final record from the store file.
pub fn latest_meta(store: &Path, rel_path: &str) -> Result<Option<(u64, Option<String>)>, String> {
    let file = record_file(store, rel_path)?;
    Ok(read_last_record(&file)?.map(|record| (record.seq, record.description)))
}

/// The sequence number of a store file's last record, or 0 when it is new.
fn latest_seq(file: &Path) -> Result<u64, String> {
    Ok(read_last_record(file)?
        .map(|record| record.seq)
        .unwrap_or(0))
}

/// Read and parse only the final non-empty line of a JSONL store file by
/// seeking from the end, avoiding full-history reads when only the latest
/// record is needed.
fn read_last_record(file: &Path) -> Result<Option<Record>, String> {
    use std::io::{Read, Seek, SeekFrom};

    let mut handle = match std::fs::File::open(file) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(format!(
                "Error: cannot read the version store {}: {e}",
                file.display()
            ));
        }
    };
    let len = handle
        .metadata()
        .map_err(|e| format!("Error: cannot inspect {}: {e}", file.display()))?
        .len();
    if len == 0 {
        return Ok(None);
    }

    const CHUNK: u64 = 8192;
    let mut end = len;
    let mut tail = Vec::new();
    let mut buf = [0u8; CHUNK as usize];

    // Walk backwards until we have the final non-empty line bounded by a
    // preceding newline or the start of the file.
    while end > 0 {
        let start = end.saturating_sub(CHUNK);
        let to_read = (end - start) as usize;
        handle
            .seek(SeekFrom::Start(start))
            .and_then(|_| handle.read_exact(&mut buf[..to_read]))
            .map_err(|e| {
                format!(
                    "Error: cannot read the version store {}: {e}",
                    file.display()
                )
            })?;

        let mut combined = Vec::with_capacity(to_read + tail.len());
        combined.extend_from_slice(&buf[..to_read]);
        combined.extend_from_slice(&tail);
        tail = combined;

        // Trim trailing newlines/CRs only if we haven't found non-whitespace yet.
        while tail.last().is_some_and(|&b| b == b'\n' || b == b'\r') {
            tail.pop();
        }
        if tail.is_empty() {
            end = start;
            continue;
        }
        if let Some(pos) = tail.iter().rposition(|&b| b == b'\n') {
            let line_bytes = &tail[pos + 1..];
            let line = std::str::from_utf8(line_bytes)
                .map_err(|e| format!("Error: corrupt version record in {}: {e}", file.display()))?;
            return serde_json::from_str::<Record>(line)
                .map(Some)
                .map_err(|e| format!("Error: corrupt version record in {}: {e}", file.display()));
        }
        end = start;
    }

    if tail.is_empty() {
        return Ok(None);
    }
    let line = std::str::from_utf8(&tail)
        .map_err(|e| format!("Error: corrupt version record in {}: {e}", file.display()))?;
    serde_json::from_str::<Record>(line)
        .map(Some)
        .map_err(|e| format!("Error: corrupt version record in {}: {e}", file.display()))
}

/// Seconds since the Unix epoch.
pub(crate) fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// A seconds-since-the-epoch instant as `YYYY-MM-DDTHH:MM:SSZ`.
pub(crate) fn format_utc(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        (rem % 3_600) / 60,
        rem % 60
    )
}

/// The current time as `YYYY-MM-DDTHH:MM:SSZ`.
fn now_utc() -> String {
    format_utc(now_secs())
}

/// Days since the Unix epoch to `(year, month, day)` in the proleptic
/// Gregorian calendar (Hinnant's `civil_from_days`).
pub(crate) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32; // [1, 12]
    let year = if month <= 2 { y + 1 } else { y };
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;

    fn setup(label: &str) -> PathBuf {
        temp_dir(label)
    }

    /// `append_pending` for tests that do not care about a message — the common
    /// case, matching records written before messages existed. Message-specific
    /// tests call `super::append_pending` directly.
    fn append(
        store: &Path,
        rel_path: &str,
        content: &str,
        cause: &str,
        description: Option<&str>,
    ) -> Result<Record, String> {
        super::append_pending(store, rel_path, content, cause, description, None)
            .map(|pending| pending.commit())
    }

    #[test]
    fn store_sits_beside_the_memory_root() {
        assert_eq!(
            store_dir(Path::new("/home/tester/.memorija/memories")),
            PathBuf::from("/home/tester/.memorija/versions")
        );
    }

    #[test]
    fn append_then_read_round_trips_the_record() {
        let store = setup("versions-roundtrip");
        let record = append(&store, "notes.txt", "one\n", "create", None).unwrap();

        assert_eq!(record.path, "notes.txt");
        assert_eq!(record.seq, 1);
        assert_eq!(record.content, "one\n");
        assert_eq!(record.cause, "create");
        assert!(record.recorded_at.ends_with('Z'), "{record:?}");
        assert_eq!(record.recorded_at.len(), 20, "YYYY-MM-DDTHH:MM:SSZ form");

        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records, vec![record]);
    }

    #[test]
    fn description_round_trips_and_defaults_to_absent() {
        let store = setup("versions-description");
        let with = append(
            &store,
            "notes.txt",
            "one\n",
            "create",
            Some("What this file is"),
        )
        .unwrap();
        assert_eq!(with.description.as_deref(), Some("What this file is"));
        let without = append(&store, "notes.txt", "two\n", "str_replace", None).unwrap();
        assert_eq!(
            without.description, None,
            "an omitted description is absent"
        );

        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records[0].description.as_deref(), Some("What this file is"));
        assert_eq!(records[1].description, None);
    }

    #[test]
    fn message_round_trips_and_defaults_to_absent() {
        let store = setup("versions-message");
        let with = super::append_pending(
            &store,
            "notes.txt",
            "one\n",
            "create",
            None,
            Some("first change"),
        )
        .unwrap()
        .commit();
        assert_eq!(with.message.as_deref(), Some("first change"));
        let without =
            super::append_pending(&store, "notes.txt", "two\n", "str_replace", None, None)
                .unwrap()
                .commit();
        assert_eq!(without.message, None, "an omitted message is absent");

        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records[0].message.as_deref(), Some("first change"));
        assert_eq!(records[1].message, None);
    }

    #[test]
    fn a_message_is_not_inherited_from_the_previous_version() {
        let store = setup("versions-message-not-inherited");
        super::append_pending(
            &store,
            "notes.txt",
            "one\n",
            "create",
            None,
            Some("created"),
        )
        .unwrap()
        .commit();
        super::append_pending(
            &store,
            "notes.txt",
            "two\n",
            "str_replace",
            None,
            Some("edited"),
        )
        .unwrap()
        .commit();

        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records[0].message.as_deref(), Some("created"));
        assert_eq!(
            records[1].message.as_deref(),
            Some("edited"),
            "the edit's message stands alone, not inherited"
        );
    }

    #[test]
    fn a_record_written_before_messages_reads_as_no_message() {
        let store = setup("versions-legacy-no-message");
        std::fs::write(
            store.join(format!("{}.jsonl", encode_key("old.txt"))),
            concat!(
                r#"{"path":"old.txt","seq":1,"content":"one\n","cause":"create","recorded_at":"2027-01-01T10:00:00Z","description":"what it is"}"#,
                "\n",
            ),
        )
        .unwrap();

        let records = read(&store, "old.txt").unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].message, None, "the field defaults to absent");
        assert_eq!(records[0].content, "one\n");
        assert_eq!(records[0].description.as_deref(), Some("what it is"));
    }

    #[test]
    fn a_record_written_before_descriptions_reads_as_no_description() {
        let store = setup("versions-legacy-no-description");
        std::fs::write(
            store.join(format!("{}.jsonl", encode_key("old.txt"))),
            concat!(
                r#"{"path":"old.txt","seq":1,"content":"one\n","cause":"create","recorded_at":"2027-01-01T10:00:00Z"}"#,
                "\n",
            ),
        )
        .unwrap();

        let records = read(&store, "old.txt").unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].description, None, "the field defaults to absent");
        assert_eq!(records[0].content, "one\n");
    }

    #[test]
    fn a_describe_record_reports_its_cause_and_keeps_the_content() {
        let store = setup("versions-describe-cause");
        append(&store, "notes.txt", "one\n", "create", None).unwrap();
        append(
            &store,
            "notes.txt",
            "one\n",
            "describe",
            Some("Now described"),
        )
        .unwrap();

        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records[1].cause, "describe");
        assert_eq!(records[1].description.as_deref(), Some("Now described"));
        assert_eq!(
            records[1].content, records[0].content,
            "a describe records the current content unchanged"
        );
    }

    #[test]
    fn sequences_are_per_path_and_one_based() {
        let store = setup("versions-sequences");
        append(&store, "a.txt", "a1\n", "create", None).unwrap();
        append(&store, "b.txt", "b1\n", "create", None).unwrap();
        let second = append(&store, "a.txt", "a2\n", "str_replace", None).unwrap();

        assert_eq!(second.seq, 2, "sequencing is per path, not global");
        let a = read(&store, "a.txt").unwrap();
        assert_eq!(a.iter().map(|r| r.seq).collect::<Vec<_>>(), [1, 2]);
        let b = read(&store, "b.txt").unwrap();
        assert_eq!(b.iter().map(|r| r.seq).collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn earlier_records_are_immutable_after_later_appends() {
        let store = setup("versions-immutable");
        let first = append(&store, "notes.txt", "one\n", "create", None).unwrap();
        let second = append(&store, "notes.txt", "two\n", "str_replace", None).unwrap();
        let third = append(&store, "notes.txt", "three\n", "insert", None).unwrap();

        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records.len(), 3);
        assert_eq!(&records[0], &first, "first record unchanged");
        assert_eq!(&records[1], &second, "second record unchanged");
        assert_eq!(&records[2], &third);
        assert_ne!(records[0].content, records[2].content);
        assert_eq!(records[0].recorded_at, first.recorded_at);
    }

    #[test]
    fn read_of_unrecorded_path_is_empty() {
        let store = setup("versions-unrecorded");
        append(&store, "a.txt", "a1\n", "create", None).unwrap();

        assert!(read(&store, "b.txt").unwrap().is_empty());
        assert!(read(&store, "nested/b.txt").unwrap().is_empty());
    }

    #[test]
    fn nested_paths_map_to_distinct_files() {
        let store = setup("versions-nested");
        append(&store, "a/b.txt", "nested\n", "create", None).unwrap();
        append(&store, "a%2Fb.txt", "tricky\n", "create", None).unwrap();

        let nested = read(&store, "a/b.txt").unwrap();
        assert_eq!(nested[0].content, "nested\n");
        let tricky = read(&store, "a%2Fb.txt").unwrap();
        assert_eq!(tricky[0].content, "tricky\n");
    }

    #[test]
    fn decode_key_reverses_the_slash_escape() {
        assert_eq!(decode_key("a%2Fb.txt"), "a/b.txt");
        assert_eq!(
            decode_key("a%252Fb.txt"),
            "a%2Fb.txt",
            "a literal %2F in a path is double-escaped"
        );
        assert_eq!(
            decode_key("plain.txt"),
            "plain.txt",
            "unencoded names pass through"
        );
        assert_eq!(decode_key("a%20b.md"), "a b.md", "spaces are decoded");
        assert_eq!(
            decode_key("%C3%BCnicode.md"),
            "ünicode.md",
            "multi-byte UTF-8 reassembles"
        );
        assert_eq!(
            decode_key("broken%ZZ"),
            "broken%ZZ",
            "invalid escapes pass through"
        );
    }

    #[test]
    fn decode_key_normalises_a_legacy_windows_separator() {
        assert_eq!(decode_key("a%5Cb.txt"), "a/b.txt");
        assert_eq!(
            decode_key(&encode_key("projects\\alpha\\notes.txt")),
            "projects/alpha/notes.txt",
            "a store file an earlier Windows build wrote names one path"
        );
    }

    #[test]
    fn a_legacy_windows_store_keeps_its_history() {
        let store = setup("versions-legacy-windows");
        // The file an earlier Windows build wrote for `a/b.txt`.
        std::fs::write(
            store.join(format!("{}.jsonl", encode_key("a\\b.txt"))),
            concat!(
                r#"{"path":"a\\b.txt","seq":1,"content":"one\n","cause":"create","recorded_at":"2027-01-01T10:00:00Z"}"#,
                "\n",
                r#"{"path":"a\\b.txt","seq":2,"content":"two\n","cause":"str_replace","recorded_at":"2027-01-02T10:00:00Z"}"#,
                "\n",
            ),
        )
        .unwrap();

        let records = read(&store, "a/b.txt").unwrap();
        assert_eq!(
            records.iter().map(|r| r.seq).collect::<Vec<_>>(),
            [1, 2],
            "the canonical path reads the legacy file"
        );
        assert_eq!(records[1].content, "two\n");

        let third = append(&store, "a/b.txt", "three\n", "insert", None).unwrap();
        assert_eq!(third.seq, 3, "the legacy sequence continues");
        assert!(
            !store
                .join(format!("{}.jsonl", encode_key("a/b.txt")))
                .exists(),
            "no second history file starts beside the legacy one"
        );
        let all = read(&store, "a/b.txt").unwrap();
        assert_eq!(all.iter().map(|r| r.seq).collect::<Vec<_>>(), [1, 2, 3]);
    }

    #[test]
    fn a_canonical_store_file_wins_over_a_legacy_one() {
        let store = setup("versions-canonical-wins");
        append(&store, "a/b.txt", "canonical\n", "create", None).unwrap();
        std::fs::write(
            store.join(format!("{}.jsonl", encode_key("a\\b.txt"))),
            concat!(
                r#"{"path":"a\\b.txt","seq":9,"content":"legacy\n","cause":"create","recorded_at":"2027-01-01T10:00:00Z"}"#,
                "\n",
            ),
        )
        .unwrap();

        let records = read(&store, "a/b.txt").unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].content, "canonical\n");
    }

    #[test]
    fn decode_key_round_trips_every_encoded_path() {
        for path in [
            "notes.txt",
            "a/b.txt",
            "a%2Fb.txt",
            "projects/alpha 2026/ünï code.md",
            "sp ace.txt",
            "…ellipsis",
        ] {
            assert_eq!(
                decode_key(&encode_key(path)),
                path,
                "round trip of {path:?}"
            );
        }
    }

    #[test]
    fn store_lock_serializes_two_acquirers() {
        use std::sync::mpsc;
        use std::time::Duration;

        let store = setup("versions-lock");
        let held = lock(&store).unwrap();
        let second_store = store.clone();
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let _second = lock(&second_store).unwrap();
            tx.send(()).unwrap();
        });

        assert!(
            rx.recv_timeout(Duration::from_millis(200)).is_err(),
            "the second lock is held while the first is"
        );
        drop(held);
        rx.recv_timeout(Duration::from_secs(5))
            .expect("the second lock proceeds once the first is released");
        handle.join().unwrap();
    }

    #[test]
    fn the_lock_file_is_not_a_store_record() {
        let store = setup("versions-lock-file");
        let _held = lock(&store).unwrap();
        let path = store.join(".lock");
        assert!(path.is_file(), "the lock file exists");
        assert_ne!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("jsonl"),
            "the store scans skip it because it is not a *.jsonl file"
        );
    }

    #[test]
    fn a_dropped_pending_record_is_rolled_back() {
        let store = setup("versions-pending-rollback");
        append(&store, "notes.txt", "one\n", "create", None).unwrap();

        {
            let _pending = append_pending(
                &store,
                "notes.txt",
                "two\n",
                "str_replace",
                None,
                Some("edit"),
            )
            .unwrap();
            // Dropped without commit.
        }

        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records.len(), 1, "the uncommitted record is removed");
        assert_eq!(records[0].content, "one\n");
    }

    #[test]
    fn a_committed_pending_record_is_kept() {
        let store = setup("versions-pending-commit");
        append(&store, "notes.txt", "one\n", "create", None).unwrap();

        let record = append_pending(
            &store,
            "notes.txt",
            "two\n",
            "str_replace",
            None,
            Some("edit"),
        )
        .unwrap()
        .commit();

        assert_eq!(record.seq, 2);
        let records = read(&store, "notes.txt").unwrap();
        assert_eq!(records.len(), 2);
        assert_eq!(records[1].content, "two\n");
    }

    #[test]
    fn latest_meta_reads_final_record_including_large_histories() {
        let store = setup("versions-tail-read");
        // Write >16 KiB across multiple versions so tail-reading spans chunks.
        let big = "x".repeat(10_000);
        append(&store, "big.md", &big, "create", Some("first")).unwrap();
        append(&store, "big.md", "updated\n", "str_replace", Some("second")).unwrap();

        let (seq, desc) = latest_meta(&store, "big.md").unwrap().unwrap();
        assert_eq!(seq, 2);
        assert_eq!(desc.as_deref(), Some("second"));
        assert_eq!(
            latest_description(&store, "big.md").unwrap().as_deref(),
            Some("second")
        );
        assert_eq!(latest_meta(&store, "missing.md").unwrap(), None);
    }
}
