//! Semantic search over memory files (spec: `memory-search`).
//!
//! The index is derived and rebuildable: the memory files and their version
//! records remain the source of truth, and the index can be deleted and
//! rebuilt at any time. Embeddings are produced locally by a bundled model,
//! whose weights are cached beside the memory root.
//!
//! On-disk layout, beside the memory root (`~/.memorija/memories` →
//! `~/.memorija/index`): one JSON Lines file, `index.jsonl`, whose first line
//! is the index metadata (model identity, dimension, chunking parameters) and
//! whose remaining lines are one record per chunk. A refresh writes the whole
//! file to a temporary name and renames it into place, so a reader never sees
//! a partial index and concurrent refreshes cannot corrupt it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use fastembed::{EmbeddingModel, TextEmbedding, TextInitOptions};
use serde::{Deserialize, Serialize};

/// The embedding model every surface uses.
pub const MODEL: EmbeddingModel = EmbeddingModel::BGESmallENV15;

/// The model's identity, recorded in the index so a change forces a rebuild.
pub const MODEL_ID: &str = "bge-small-en-v1.5";

/// The model's embedding dimension.
pub const DIM: usize = 384;

/// Maximum characters packed into one chunk. The model's input limit is 512
/// tokens; at roughly four characters per token this stays under it.
pub const CHUNK_CHARS: usize = 1600;

/// Lines of overlap between consecutive chunks of one section.
pub const CHUNK_OVERLAP_LINES: usize = 2;

/// Default number of files a search returns.
pub const DEFAULT_LIMIT: usize = 8;

/// Texts embedded in one ONNX session run. fastembed's default (256) runs the
/// whole input as a single batch; with this ONNX Runtime and model each text in
/// a batch costs on the order of a gigabyte, so one file's chunks (or the whole
/// corpus) exhaust memory. One text at a time bounds the peak - and measured
/// here it is also the fastest, so a larger batch buys nothing.
pub const EMBED_BATCH: usize = 1;

/// The similarity below which a file is not reported, so a query that matches
/// nothing returns an empty list rather than the least-bad file. A tunable
/// floor, not a relevance guarantee.
const MIN_SCORE: f32 = 0.1;

/// Characters of a matching chunk shown as a result's excerpt.
const EXCERPT_CHARS: usize = 320;

/// A per-process counter for unique temporary index file names, so two
/// refreshes in one process never share a temporary file.
static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// The derived index directory for a memory root: an `index` directory beside
/// the root (`~/.memorija/memories` → `~/.memorija/index`).
pub fn index_dir(root: &Path) -> PathBuf {
    beside(root, "index")
}

/// The model-weight cache directory: `~/.memorija/models` when a home
/// directory is set, falling back to `models` beside `root`.
pub fn models_dir(root: &Path) -> PathBuf {
    crate::root::default_models_dir().unwrap_or_else(|| beside(root, "models"))
}

fn beside(root: &Path, name: &str) -> PathBuf {
    match root.parent() {
        Some(parent) => parent.join(name),
        None => root.join(format!(".{name}")),
    }
}

/// Text embedding behind a trait, so the index, chunking and ranking logic can
/// be exercised without loading the real model.
pub trait Embedder {
    /// The embedding dimension this embedder produces.
    fn dim(&self) -> usize;
    /// Embed each text, one vector per input, in order.
    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, String>;
}

/// The real embedder: `fastembed`'s `bge-small-en-v1.5` on ONNX Runtime.
pub struct FastEmbedder {
    model: TextEmbedding,
}

impl FastEmbedder {
    /// Load the model, downloading its weights into `cache_dir` on first use
    /// and reusing them afterwards.
    pub fn load(cache_dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(cache_dir).map_err(|e| {
            format!(
                "Error: cannot create the model cache {}: {e}",
                cache_dir.display()
            )
        })?;
        let model = TextEmbedding::try_new(
            TextInitOptions::new(MODEL)
                .with_cache_dir(cache_dir.to_path_buf())
                .with_show_download_progress(true),
        )
        .map_err(|e| format!("Error: cannot load the embedding model: {e}"))?;
        Ok(Self { model })
    }
}

impl Embedder for FastEmbedder {
    fn dim(&self) -> usize {
        DIM
    }

    fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, String> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        self.model
            .embed(texts, Some(EMBED_BATCH))
            .map_err(|e| format!("Error: cannot embed: {e}"))
    }
}

/// A process-wide cache of the loaded model, so a long-lived server loads its
/// weights once. The model is identical for every root, so a single cell
/// suffices; tests use an injected [`Embedder`] and never touch it.
static MODEL_CACHE: OnceLock<Mutex<Option<FastEmbedder>>> = OnceLock::new();

/// The process-wide model, loaded from `cache_dir` on first use.
fn global_embedder(cache_dir: &Path) -> Result<&'static Mutex<Option<FastEmbedder>>, String> {
    let cell = MODEL_CACHE.get_or_init(|| Mutex::new(None));
    if cell.lock().map_err(|_| poisoned())?.is_none() {
        let loaded = FastEmbedder::load(cache_dir)?;
        *cell.lock().map_err(|_| poisoned())? = Some(loaded);
    }
    Ok(cell)
}

fn poisoned() -> String {
    "Error: the embedding model lock was poisoned".to_string()
}

/// One chunk of a memory file: its text and the 1-based line range it spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chunk {
    pub start_line: usize,
    pub end_line: usize,
    pub text: String,
}

/// Split a file's content into chunks no longer than `max_chars`, preferring
/// to break at markdown headings and always at line boundaries, with
/// `overlap_lines` lines shared between consecutive chunks of one section.
pub fn chunk(content: &str, max_chars: usize, overlap_lines: usize) -> Vec<Chunk> {
    let lines: Vec<&str> = content.lines().collect();
    if lines.is_empty() {
        return Vec::new();
    }
    // Section boundaries: the first line and every heading line.
    let mut starts = vec![0usize];
    for (index, line) in lines.iter().enumerate() {
        if index > 0 && is_heading(line) {
            starts.push(index);
        }
    }
    starts.push(lines.len());

    let mut chunks = Vec::new();
    for window in starts.windows(2) {
        pack_section(
            &lines,
            window[0],
            window[1],
            max_chars,
            overlap_lines,
            &mut chunks,
        );
    }
    chunks
}

/// A markdown heading line (`#` through `######` followed by a space).
fn is_heading(line: &str) -> bool {
    let hashes = line.chars().take_while(|c| *c == '#').count();
    (1..=6).contains(&hashes) && line[hashes..].starts_with(' ')
}

/// Pack the lines `[start, end)` into chunks of at most `max_chars`, overlapping
/// consecutive chunks by `overlap_lines` lines.
fn pack_section(
    lines: &[&str],
    start: usize,
    end: usize,
    max_chars: usize,
    overlap_lines: usize,
    out: &mut Vec<Chunk>,
) {
    let max_chars = max_chars.max(1);
    let mut chunk_start = start;
    let mut index = start;
    let mut used = 0usize;
    while index < end {
        let line_len = lines[index].chars().count() + 1;
        if used > 0 && used + line_len > max_chars {
            push_chunk(lines, chunk_start, index, out);
            let next = (index - overlap_lines).max(chunk_start + 1);
            chunk_start = next;
            index = next;
            used = 0;
            continue;
        }
        if used == 0 && line_len > max_chars {
            push_split_line(lines[index], index + 1, max_chars, out);
            chunk_start = index + 1;
            index += 1;
            continue;
        }
        used += line_len;
        index += 1;
    }
    if chunk_start < end {
        push_chunk(lines, chunk_start, end, out);
    }
}

/// Split a single line exceeding `max_chars` into bounded chunks, preferring
/// whitespace boundaries when available.
fn push_split_line(line: &str, line_number: usize, max_chars: usize, out: &mut Vec<Chunk>) {
    let mut rest = line;
    while !rest.is_empty() {
        let char_count = rest.chars().count();
        if char_count <= max_chars {
            out.push(Chunk {
                start_line: line_number,
                end_line: line_number,
                text: rest.to_string(),
            });
            break;
        }
        let hard_end = rest
            .char_indices()
            .nth(max_chars)
            .map(|(byte_idx, _)| byte_idx)
            .unwrap_or(rest.len());
        let split_at = rest[..hard_end]
            .rfind(char::is_whitespace)
            .filter(|&pos| pos > 0)
            .unwrap_or(hard_end);
        let piece = rest[..split_at].trim_end();
        if !piece.is_empty() {
            out.push(Chunk {
                start_line: line_number,
                end_line: line_number,
                text: piece.to_string(),
            });
        }
        rest = rest[split_at..].trim_start();
    }
}

fn push_chunk(lines: &[&str], start: usize, end: usize, out: &mut Vec<Chunk>) {
    let text = lines[start..end].join("\n");
    out.push(Chunk {
        start_line: start + 1,
        end_line: end,
        text,
    });
}

/// The index metadata: what produced the vectors. A mismatch with the running
/// code forces a rebuild.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Meta {
    model: String,
    dim: usize,
    chunk_chars: usize,
    overlap_lines: usize,
}

/// One indexed chunk: the file it belongs to, the file's state when it was
/// indexed (`seq` from the version store, `mtime` from the filesystem), its
/// position, and its vector.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct ChunkRecord {
    path: String,
    seq: u64,
    mtime: u64,
    chunk: usize,
    start_line: usize,
    end_line: usize,
    vector: Vec<f32>,
}

/// A line of the index file: the metadata line or a chunk record.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
enum IndexLine {
    Meta(Meta),
    Chunk(ChunkRecord),
}

/// The index in memory: its metadata and its chunk records.
#[derive(Debug, Clone)]
struct Index {
    meta: Meta,
    records: Vec<ChunkRecord>,
}

/// One search result: a memory file, its best-matching score, the line range of
/// the matching chunk, the full text of that chunk, and a short excerpt of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub path: String,
    pub score: f32,
    pub start_line: usize,
    pub end_line: usize,
    /// The full text of the matching chunk.
    pub chunk: String,
    /// The first [`EXCERPT_CHARS`] characters of `chunk`.
    pub excerpt: String,
}

/// A memory file to index: its canonical key, content, version sequence and
/// modification time.
struct FileEntry {
    key: String,
    content: String,
    seq: u64,
    mtime: u64,
}

/// Search the memory files for `query`, refreshing the derived index first.
/// `scope` limits results to files at or under that path (`""` or `/memories`
/// for the whole root). Results are ranked and deduped to one entry per file.
pub fn search(
    root: &Path,
    embedder: &mut dyn Embedder,
    query: &str,
    scope: &str,
    limit: usize,
) -> Result<Vec<Hit>, String> {
    let index = refresh(root, embedder)?;
    rank(root, &index, embedder, query, scope, limit)
}

/// Search using the process-wide model loaded from `models_dir(root)`. The
/// entry point the surfaces call; tests use [`search`] with a fake embedder.
pub fn search_with_model(
    root: &Path,
    query: &str,
    scope: &str,
    limit: usize,
) -> Result<Vec<Hit>, String> {
    #[cfg(test)]
    if let Some(result) =
        SEARCH_OVERRIDE.with(|cell| cell.borrow().as_ref().map(|f| f(root, query, scope, limit)))
    {
        return result;
    }
    let cell = global_embedder(&models_dir(root))?;
    let mut guard = cell.lock().map_err(|_| poisoned())?;
    let embedder = guard.as_mut().ok_or_else(poisoned)?;
    search(root, embedder, query, scope, limit)
}

#[cfg(test)]
type SearchOverride = Box<dyn Fn(&Path, &str, &str, usize) -> Result<Vec<Hit>, String>>;

#[cfg(test)]
thread_local! {
    /// A test-only replacement for [`search_with_model`], so the surface tests
    /// (the MCP command, the CLI, the web endpoint) run without loading the
    /// real model. Set with [`set_search_override`].
    static SEARCH_OVERRIDE: std::cell::RefCell<Option<SearchOverride>> =
        const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
pub(crate) fn set_search_override(f: SearchOverride) {
    SEARCH_OVERRIDE.with(|cell| *cell.borrow_mut() = Some(f));
}

/// Rebuild or incrementally refresh the index from the current files, reusing
/// records for files whose version sequence and modification time are unchanged.
fn refresh(root: &Path, embedder: &mut dyn Embedder) -> Result<Index, String> {
    let meta = Meta {
        model: MODEL_ID.to_string(),
        dim: embedder.dim(),
        chunk_chars: CHUNK_CHARS,
        overlap_lines: CHUNK_OVERLAP_LINES,
    };
    let dir = index_dir(root);
    let (had_valid_index, mut reusable) = match read_index(&dir) {
        Some((existing, records)) if existing == meta => (true, group_by_path(records)),
        _ => (false, HashMap::new()),
    };
    let mut dirty = !had_valid_index;

    let mut records = Vec::new();
    for file in memory_files(root)? {
        if let Some((seq, mtime, chunks)) = reusable.remove(&file.key)
            && seq == file.seq
            && mtime == file.mtime
        {
            records.extend(chunks);
            continue;
        }
        dirty = true;
        let chunks = chunk(&file.content, meta.chunk_chars, meta.overlap_lines);
        if chunks.is_empty() {
            continue;
        }
        let texts: Vec<String> = chunks.iter().map(|c| c.text.clone()).collect();
        let vectors = embedder.embed(&texts)?;
        if vectors.len() != chunks.len() {
            return Err(
                "Error: the embedding model returned the wrong number of vectors".to_string(),
            );
        }
        for (index, (chunk, vector)) in chunks.into_iter().zip(vectors).enumerate() {
            records.push(ChunkRecord {
                path: file.key.clone(),
                seq: file.seq,
                mtime: file.mtime,
                chunk: index,
                start_line: chunk.start_line,
                end_line: chunk.end_line,
                vector,
            });
        }
    }
    if !reusable.is_empty() {
        dirty = true;
    }

    if dirty {
        write_index(&dir, &meta, &records)?;
    }
    Ok(Index { meta, records })
}

/// Group chunk records by path, keeping the file's state for reuse checks.
fn group_by_path(records: Vec<ChunkRecord>) -> HashMap<String, (u64, u64, Vec<ChunkRecord>)> {
    let mut out: HashMap<String, (u64, u64, Vec<ChunkRecord>)> = HashMap::new();
    for record in records {
        let entry = out
            .entry(record.path.clone())
            .or_insert_with(|| (record.seq, record.mtime, Vec::new()));
        entry.2.push(record);
    }
    out
}

/// Every memory file under `root`, with its content, version sequence and
/// modification time. Symbolic links are skipped, so the index never reaches
/// outside the memory root.
fn memory_files(root: &Path) -> Result<Vec<FileEntry>, String> {
    let key_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let store = crate::versions::store_dir(root);
    let mut out = Vec::new();
    collect_files(&key_root, &key_root, &store, &mut out)?;
    out.sort_by(|a, b| a.key.cmp(&b.key));
    Ok(out)
}

fn collect_files(
    dir: &Path,
    key_root: &Path,
    store: &Path,
    out: &mut Vec<FileEntry>,
) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("Error: cannot read directory {}: {e}", dir.display()))?;
    for entry in entries {
        let entry =
            entry.map_err(|e| format!("Error: cannot read directory {}: {e}", dir.display()))?;
        let path = entry.path();
        let meta = std::fs::symlink_metadata(&path)
            .map_err(|e| format!("Error: cannot inspect {}: {e}", path.display()))?;
        if meta.file_type().is_symlink() {
            continue;
        }
        if meta.is_dir() {
            collect_files(&path, key_root, store, out)?;
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        let key = path
            .strip_prefix(key_root)
            .map(crate::paths::key_string)
            .unwrap_or_else(|_| crate::paths::key_string(&path));
        let seq = crate::versions::latest_meta(store, &key)?
            .map(|(seq, _)| seq)
            .unwrap_or(0);
        let mtime = mtime_millis(&meta);
        out.push(FileEntry {
            key,
            content,
            seq,
            mtime,
        });
    }
    Ok(())
}

/// A file's modification time in milliseconds since the Unix epoch, or 0 when
/// the platform cannot report it.
fn mtime_millis(meta: &std::fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

/// Read the index, or `None` when it is missing, unreadable, or corrupt — all
/// of which mean "rebuild", since the index is a derived cache.
fn read_index(dir: &Path) -> Option<(Meta, Vec<ChunkRecord>)> {
    let raw = std::fs::read_to_string(dir.join("index.jsonl")).ok()?;
    let mut meta = None;
    let mut records = Vec::new();
    for line in raw.lines() {
        if line.trim().is_empty() {
            continue;
        }
        match serde_json::from_str::<IndexLine>(line) {
            Ok(IndexLine::Meta(parsed)) => meta = Some(parsed),
            Ok(IndexLine::Chunk(record)) => records.push(record),
            Err(_) => return None,
        }
    }
    Some((meta?, records))
}

/// Write the whole index to a temporary file and rename it into place, so a
/// concurrent reader sees either the previous index or the new one, never a
/// partial one.
fn write_index(dir: &Path, meta: &Meta, records: &[ChunkRecord]) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Error: cannot create the index {}: {e}", dir.display()))?;
    let mut body = String::new();
    body.push_str(
        &serde_json::to_string(&IndexLine::Meta(meta.clone()))
            .map_err(|e| format!("Error: cannot serialize the index: {e}"))?,
    );
    body.push('\n');
    for record in records {
        body.push_str(
            &serde_json::to_string(&IndexLine::Chunk(record.clone()))
                .map_err(|e| format!("Error: cannot serialize the index: {e}"))?,
        );
        body.push('\n');
    }
    let target = dir.join("index.jsonl");
    let temp = dir.join(format!(
        "index.jsonl.tmp.{}.{}",
        std::process::id(),
        NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&temp, body)
        .map_err(|e| format!("Error: cannot write the index {}: {e}", temp.display()))?;
    std::fs::rename(&temp, &target)
        .map_err(|e| format!("Error: cannot replace the index {}: {e}", target.display()))?;
    Ok(())
}

/// Rank the indexed files against `query`, keeping one entry per file (its
/// best chunk) and scoping to `scope`.
fn rank(
    root: &Path,
    index: &Index,
    embedder: &mut dyn Embedder,
    query: &str,
    scope: &str,
    limit: usize,
) -> Result<Vec<Hit>, String> {
    let query = query.trim();
    if query.is_empty() || index.records.is_empty() {
        return Ok(Vec::new());
    }
    let query_vector = embedder
        .embed(&[query.to_string()])?
        .into_iter()
        .next()
        .ok_or_else(|| "Error: the embedding model returned no vector".to_string())?;
    if query_vector.len() != index.meta.dim {
        return Err(format!(
            "Error: the query embedding has {} dimensions but the index has {}",
            query_vector.len(),
            index.meta.dim
        ));
    }
    let scope = normalize_scope(scope);

    let mut best: HashMap<&str, (f32, &ChunkRecord)> = HashMap::new();
    for record in &index.records {
        if !in_scope(&record.path, &scope) {
            continue;
        }
        let score = cosine(&query_vector, &record.vector);
        match best.get(record.path.as_str()) {
            Some((current, _)) if *current >= score => {}
            _ => {
                best.insert(&record.path, (score, record));
            }
        }
    }

    let mut ranked: Vec<(f32, &ChunkRecord)> = best
        .into_values()
        .filter(|(score, _)| *score >= MIN_SCORE)
        .collect();
    ranked.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.path.cmp(&b.1.path))
    });
    ranked.truncate(limit);
    let hits: Vec<Hit> = ranked
        .into_iter()
        .map(|(score, record)| {
            let chunk = chunk_of(root, record);
            Hit {
                path: record.path.clone(),
                score,
                start_line: record.start_line,
                end_line: record.end_line,
                excerpt: truncate_chars(&chunk, EXCERPT_CHARS),
                chunk,
            }
        })
        .collect();
    Ok(hits)
}

/// A scope path as a canonical key (`/memories/projects/` → `projects`).
fn normalize_scope(scope: &str) -> String {
    let trimmed = scope.trim();
    let without_prefix = trimmed.strip_prefix("/memories").unwrap_or(trimmed);
    without_prefix.trim_matches('/').to_string()
}

/// Whether a file key is at or under the scope (an empty scope matches all).
fn in_scope(path: &str, scope: &str) -> bool {
    if scope.is_empty() {
        return true;
    }
    path == scope || path.starts_with(&format!("{scope}/"))
}

/// The matching chunk's text for a hit: its lines, read from the file (the index
/// holds vectors, not text). The hit's excerpt is this text shortened.
fn chunk_of(root: &Path, record: &ChunkRecord) -> String {
    let path = record
        .path
        .split('/')
        .fold(root.to_path_buf(), |base, segment| base.join(segment));
    let Ok(content) = std::fs::read_to_string(&path) else {
        return String::new();
    };
    let lines: Vec<&str> = content.lines().collect();
    let start = record.start_line.saturating_sub(1).min(lines.len());
    let end = record.end_line.min(lines.len()).max(start);
    lines[start..end].join("\n")
}

/// Cosine similarity of two vectors, or 0 when either has no magnitude.
fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = 0f32;
    let mut na = 0f32;
    let mut nb = 0f32;
    for (x, y) in a.iter().zip(b) {
        dot += x * y;
        na += x * x;
        nb += y * y;
    }
    if na == 0.0 || nb == 0.0 {
        return 0.0;
    }
    dot / (na.sqrt() * nb.sqrt())
}

/// The first `max` characters of `text`, with an ellipsis when it was cut.
fn truncate_chars(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::temp_dir;
    use std::fs;

    /// A deterministic embedder: a normalized bag of lowercased words hashed
    /// into `dim` bins, so texts sharing words score higher. Counts how many
    /// texts it was asked to embed.
    struct FakeEmbedder {
        dim: usize,
        embedded: usize,
    }

    impl FakeEmbedder {
        fn new(dim: usize) -> Self {
            Self { dim, embedded: 0 }
        }
    }

    impl Embedder for FakeEmbedder {
        fn dim(&self) -> usize {
            self.dim
        }

        fn embed(&mut self, texts: &[String]) -> Result<Vec<Vec<f32>>, String> {
            self.embedded += texts.len();
            Ok(texts.iter().map(|text| bag(text, self.dim)).collect())
        }
    }

    fn bag(text: &str, dim: usize) -> Vec<f32> {
        let mut vector = vec![0f32; dim];
        for word in text.to_lowercase().split_whitespace() {
            let mut hash = 1469598103934665603u64;
            for byte in word.bytes() {
                hash ^= byte as u64;
                hash = hash.wrapping_mul(1099511628211);
            }
            vector[(hash % dim as u64) as usize] += 1.0;
        }
        let norm: f32 = vector.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for x in &mut vector {
                *x /= norm;
            }
        }
        vector
    }

    fn setup(label: &str) -> PathBuf {
        let root = temp_dir(label).join("memories");
        fs::create_dir_all(&root).unwrap();
        root
    }

    fn write(root: &Path, rel: &str, content: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }

    // --- 2.2: chunking ---

    #[test]
    fn short_file_is_one_chunk() {
        let chunks = chunk(
            "a short note\nwith two lines\n",
            CHUNK_CHARS,
            CHUNK_OVERLAP_LINES,
        );
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].start_line, 1);
        assert_eq!(chunks[0].end_line, 2);
    }

    #[test]
    fn long_file_is_many_chunks_with_true_line_ranges() {
        let content = (1..=400)
            .map(|i| format!("line {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let chunks = chunk(&content, 200, CHUNK_OVERLAP_LINES);
        assert!(chunks.len() > 1, "a long file splits: {}", chunks.len());
        assert_eq!(chunks[0].start_line, 1);
        assert_eq!(chunks.last().unwrap().end_line, 400);
        // Ranges are ascending and within the file.
        for pair in chunks.windows(2) {
            assert!(pair[1].start_line <= pair[0].end_line + 1);
            assert!(pair[1].start_line > pair[0].start_line);
        }
    }

    #[test]
    fn headings_start_new_chunks() {
        let content = "# One\nalpha\n\n# Two\nbeta\n";
        let chunks = chunk(content, CHUNK_CHARS, CHUNK_OVERLAP_LINES);
        assert_eq!(chunks.len(), 2);
        assert!(chunks[0].text.starts_with("# One"));
        assert!(chunks[1].text.starts_with("# Two"));
    }

    // --- 2.3: index format ---

    #[test]
    fn index_round_trips_through_a_write_and_read() {
        let dir = temp_dir("index-roundtrip");
        let meta = Meta {
            model: MODEL_ID.to_string(),
            dim: 64,
            chunk_chars: CHUNK_CHARS,
            overlap_lines: CHUNK_OVERLAP_LINES,
        };
        let records = vec![ChunkRecord {
            path: "notes.txt".to_string(),
            seq: 3,
            mtime: 42,
            chunk: 0,
            start_line: 1,
            end_line: 2,
            vector: vec![0.5, 0.5],
        }];
        write_index(&dir, &meta, &records).unwrap();

        let (read_meta, read_records) = read_index(&dir).expect("index present");
        assert_eq!(read_meta, meta);
        assert_eq!(read_records, records);
    }

    #[test]
    fn a_missing_index_reads_as_none() {
        let dir = temp_dir("index-missing");
        assert!(read_index(&dir).is_none());
    }

    #[test]
    fn a_corrupt_index_reads_as_none() {
        let dir = temp_dir("index-corrupt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("index.jsonl"), "not json\n").unwrap();
        assert!(read_index(&dir).is_none(), "a corrupt cache means rebuild");
    }

    // --- 2.4: rebuild on mismatch ---

    #[test]
    fn a_changed_model_or_chunking_rebuilds() {
        let root = setup("rebuild-mismatch");
        write(&root, "notes.txt", "deployment notes\n");
        let mut embedder = FakeEmbedder::new(256);

        refresh(&root, &mut embedder).unwrap();
        let after_first = embedder.embedded;
        assert!(after_first > 0);

        // A matching meta reuses everything: no new embedding.
        refresh(&root, &mut embedder).unwrap();
        assert_eq!(
            embedder.embedded, after_first,
            "unchanged corpus is not re-embedded"
        );

        // A different dimension (a changed model) forces a rebuild.
        let mut other = FakeEmbedder::new(32);
        refresh(&root, &mut other).unwrap();
        assert!(other.embedded > 0, "a changed model rebuilds the index");
    }

    // --- 2.5: lazy incremental refresh ---

    #[test]
    fn only_changed_files_are_re_embedded() {
        let root = setup("incremental");
        write(&root, "a.txt", "alpha content\n");
        write(&root, "b.txt", "beta content\n");
        let mut embedder = FakeEmbedder::new(256);
        refresh(&root, &mut embedder).unwrap();
        let after_first = embedder.embedded;
        assert!(after_first >= 2);

        // Touch only a.txt with a clearly later mtime.
        std::thread::sleep(std::time::Duration::from_millis(5));
        write(&root, "a.txt", "alpha content changed\n");
        refresh(&root, &mut embedder).unwrap();
        assert!(
            embedder.embedded > after_first,
            "the changed file is re-embedded"
        );
        assert_eq!(
            embedder.embedded - after_first,
            1,
            "only the changed file's chunk is embedded"
        );
    }

    #[test]
    fn a_deleted_file_drops_out_of_the_index() {
        let root = setup("delete-drop");
        write(&root, "a.txt", "alpha\n");
        write(&root, "b.txt", "beta\n");
        let mut embedder = FakeEmbedder::new(256);
        let index = refresh(&root, &mut embedder).unwrap();
        assert_eq!(index.records.len(), 2);

        fs::remove_file(root.join("b.txt")).unwrap();
        let index = refresh(&root, &mut embedder).unwrap();
        assert_eq!(index.records.len(), 1);
        assert_eq!(index.records[0].path, "a.txt");
    }

    #[test]
    fn the_index_lives_outside_the_memory_root() {
        let root = setup("index-outside");
        write(&root, "notes.txt", "hello\n");
        let mut embedder = FakeEmbedder::new(256);
        refresh(&root, &mut embedder).unwrap();

        assert!(index_dir(&root).join("index.jsonl").exists());
        assert!(
            !root.join("index").exists(),
            "nothing derived lands inside the memory tree"
        );
    }

    #[test]
    fn building_the_index_leaves_memory_and_versions_untouched() {
        let root = setup("index-readonly");
        write(&root, "notes.txt", "deploy notes\n");
        let store = crate::versions::store_dir(&root);
        let before_root = dir_snapshot(&root);
        let before_store = dir_snapshot(&store);

        let mut embedder = FakeEmbedder::new(256);
        search(&root, &mut embedder, "deploy", "", DEFAULT_LIMIT).unwrap();

        assert_eq!(dir_snapshot(&root), before_root, "memory files unchanged");
        assert_eq!(
            dir_snapshot(&store),
            before_store,
            "version store unchanged"
        );
        assert!(
            index_dir(&root).join("index.jsonl").exists(),
            "the index was built"
        );
    }

    /// Every file under `dir`, as sorted `relative path -> contents` pairs.
    fn dir_snapshot(dir: &Path) -> Vec<(String, String)> {
        fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, String)>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, base, out);
                } else if let Ok(rel) = path.strip_prefix(base) {
                    let content = fs::read_to_string(&path).unwrap_or_default();
                    out.push((rel.to_string_lossy().to_string(), content));
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    // --- 2.6: atomic replacement ---

    #[test]
    fn concurrent_refreshes_leave_a_valid_index() {
        let root = setup("concurrent");
        write(&root, "a.txt", "alpha one two three\n");
        write(&root, "b.txt", "beta four five six\n");
        let root_a = root.clone();
        let root_b = root.clone();
        let a = std::thread::spawn(move || {
            let mut embedder = FakeEmbedder::new(256);
            refresh(&root_a, &mut embedder).map(|_| ())
        });
        let b = std::thread::spawn(move || {
            let mut embedder = FakeEmbedder::new(256);
            refresh(&root_b, &mut embedder).map(|_| ())
        });
        a.join().unwrap().unwrap();
        b.join().unwrap().unwrap();

        // The index is complete and queryable.
        let mut embedder = FakeEmbedder::new(256);
        let hits = search(&root, &mut embedder, "alpha", "", DEFAULT_LIMIT).unwrap();
        assert_eq!(hits[0].path, "a.txt");
    }

    #[test]
    fn writing_replaces_the_index_without_leaving_partial_files() {
        let root = setup("atomic");
        write(&root, "a.txt", "alpha\n");
        let mut embedder = FakeEmbedder::new(256);
        refresh(&root, &mut embedder).unwrap();
        refresh(&root, &mut embedder).unwrap();
        let leftovers: Vec<_> = fs::read_dir(index_dir(&root))
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp."))
            .collect();
        assert!(leftovers.is_empty(), "no temp files remain");
    }

    // --- 2.7: ranking, dedupe, scope, empty ---

    #[test]
    fn search_ranks_by_meaning() {
        let root = setup("rank");
        write(
            &root,
            "deploy.md",
            "how to deploy the service to production\n",
        );
        write(&root, "pizza.md", "the best pizza dough recipe\n");
        let mut embedder = FakeEmbedder::new(256);
        let hits = search(
            &root,
            &mut embedder,
            "deploy production service",
            "",
            DEFAULT_LIMIT,
        )
        .unwrap();
        assert_eq!(hits[0].path, "deploy.md");
    }

    #[test]
    fn results_dedupe_to_one_entry_per_file() {
        let root = setup("dedupe");
        let content = (1..=400)
            .map(|i| format!("deploy step {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        write(&root, "deploy.md", &content);
        let mut embedder = FakeEmbedder::new(256);
        let hits = search(&root, &mut embedder, "deploy step", "", DEFAULT_LIMIT).unwrap();
        assert_eq!(
            hits.len(),
            1,
            "several matching chunks collapse to one file"
        );
        assert!(!hits[0].excerpt.is_empty());
    }

    #[test]
    fn scope_limits_results_to_a_directory() {
        let root = setup("scope");
        write(&root, "projects/alpha/notes.md", "alpha deploy notes\n");
        write(&root, "projects/beta/notes.md", "beta deploy notes\n");
        let mut embedder = FakeEmbedder::new(256);
        let hits = search(
            &root,
            &mut embedder,
            "deploy notes",
            "/memories/projects/alpha",
            DEFAULT_LIMIT,
        )
        .unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, "projects/alpha/notes.md");
    }

    #[test]
    fn a_query_matching_nothing_returns_an_empty_list() {
        let root = setup("empty");
        write(&root, "notes.md", "alpha beta gamma\n");
        let mut embedder = FakeEmbedder::new(256);
        let hits = search(&root, &mut embedder, "zzzz yyyy xxxx", "", DEFAULT_LIMIT).unwrap();
        assert!(hits.is_empty());
    }

    #[test]
    fn a_hit_carries_an_excerpt_from_the_file() {
        let root = setup("excerpt");
        write(
            &root,
            "notes.md",
            "first line\nsecret deployment knowledge\nlast line\n",
        );
        let mut embedder = FakeEmbedder::new(256);
        let hits = search(
            &root,
            &mut embedder,
            "deployment knowledge",
            "",
            DEFAULT_LIMIT,
        )
        .unwrap();
        assert!(
            hits[0].excerpt.contains("deployment"),
            "{}",
            hits[0].excerpt
        );
    }

    #[test]
    fn a_hit_carries_the_full_chunk_and_a_short_excerpt() {
        let root = setup("chunk-and-excerpt");
        // Longer than EXCERPT_CHARS, so the excerpt is a shortened chunk.
        let content = "deploy ".repeat(200);
        write(&root, "notes.md", &content);
        let mut embedder = FakeEmbedder::new(256);
        let hits = search(&root, &mut embedder, "deploy", "", DEFAULT_LIMIT).unwrap();
        assert!(
            hits[0].chunk.chars().count() > EXCERPT_CHARS,
            "the chunk is the full matching text: {}",
            hits[0].chunk.len()
        );
        assert_eq!(
            hits[0].excerpt,
            truncate_chars(&hits[0].chunk, EXCERPT_CHARS),
            "the excerpt is the chunk shortened"
        );
        assert!(
            hits[0]
                .chunk
                .starts_with(hits[0].excerpt.trim_end_matches('…')),
            "the excerpt is a prefix of the chunk"
        );
    }

    #[test]
    fn a_symbolic_link_is_not_indexed() {
        let root = setup("symlink-index");
        let outside = temp_dir("symlink-index-outside");
        fs::write(outside.join("secret.txt"), "secret deploy content\n").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, root.join("leak")).unwrap();
        let mut embedder = FakeEmbedder::new(256);
        let index = refresh(&root, &mut embedder).unwrap();
        assert!(
            index.records.is_empty(),
            "the escaping symlink is not followed"
        );
    }

    /// The real model, so it is ignored by default: run with
    /// `cargo test -- --ignored` where the weights can be downloaded.
    #[test]
    #[ignore = "downloads the embedding model; run explicitly"]
    fn the_model_downloads_once_then_loads_offline_from_cache() {
        let cache = temp_dir("model-cache");
        let mut first = FastEmbedder::load(&cache).unwrap();
        assert_eq!(first.dim(), DIM);
        let vectors = first.embed(&["hello world".to_string()]).unwrap();
        assert_eq!(vectors[0].len(), DIM);
        let after_first = cache_listing(&cache);
        assert!(
            !after_first.is_empty(),
            "the first load downloads the weights"
        );

        // The second load must come from the cache: with the hub forced
        // offline it still succeeds, and it adds no new files.
        // SAFETY: this single ignored test runs alone.
        unsafe { std::env::set_var("HF_HUB_OFFLINE", "1") };
        let reloaded = FastEmbedder::load(&cache);
        unsafe { std::env::remove_var("HF_HUB_OFFLINE") };
        let mut second = reloaded.expect("the second load uses the cached weights");
        second.embed(&["hello world".to_string()]).unwrap();
        assert_eq!(cache_listing(&cache), after_first, "no re-download");
    }

    /// Every file under `dir`, as sorted relative paths.
    fn cache_listing(dir: &Path) -> Vec<String> {
        fn walk(dir: &Path, base: &Path, out: &mut Vec<String>) {
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries.filter_map(Result::ok) {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, base, out);
                } else if let Ok(rel) = path.strip_prefix(base) {
                    out.push(rel.to_string_lossy().to_string());
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    #[test]
    fn oversized_single_line_is_split_into_bounded_chunks() {
        let line = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda";
        let chunks = chunk(line, 20, CHUNK_OVERLAP_LINES);
        assert!(chunks.len() > 1, "oversized single line should split");
        for c in &chunks {
            assert_eq!(c.start_line, 1);
            assert_eq!(c.end_line, 1);
            assert!(c.text.chars().count() <= 20, "chunk too long: {}", c.text);
        }
        let rejoined = chunks
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(rejoined, line);

        // Multi-byte UTF-8 without spaces splits cleanly on char boundaries.
        let utf8 = "äöü".repeat(10);
        let utf8_chunks = chunk(&utf8, 7, 0);
        assert!(utf8_chunks.len() > 1);
        assert!(utf8_chunks.iter().all(|c| c.text.chars().count() <= 7));
    }

    #[test]
    fn repeat_search_without_changes_does_not_rewrite_index() {
        let root = setup("search-noop-refresh");
        write(&root, "note.md", "deployment checklist\n");
        let mut embedder = FakeEmbedder::new(64);
        search(&root, &mut embedder, "deploy", "", 5).unwrap();
        let index_path = index_dir(&root).join("index.jsonl");
        let mtime_before = fs::metadata(&index_path).unwrap().modified().unwrap();

        std::thread::sleep(std::time::Duration::from_millis(20));
        search(&root, &mut embedder, "deploy", "", 5).unwrap();
        let mtime_after = fs::metadata(&index_path).unwrap().modified().unwrap();
        assert_eq!(
            mtime_before, mtime_after,
            "unchanged index is not rewritten"
        );
    }

    #[test]
    fn rank_truncates_to_limit_with_many_matching_files() {
        let root = setup("search-limit");
        for i in 0..12 {
            write(&root, &format!("doc-{i:02}.md"), "rust memory search\n");
        }
        let mut embedder = FakeEmbedder::new(64);
        let hits = search(&root, &mut embedder, "rust memory", "", 3).unwrap();
        assert_eq!(hits.len(), 3);
        assert!(hits.iter().all(|h| !h.chunk.is_empty()));
    }
}
