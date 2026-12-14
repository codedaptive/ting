//! `StatusFacts`: what `status` reports.

use repo_state_freshness::PendingChangeCounts;

/// The status measurements read from one project (`read_status_facts`). `render_status` combines these with
/// a separately supplied worktree mismatch without reading the store or disk.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatusFacts {
    /// File records.
    pub files: usize,
    /// Nodes.
    pub nodes: usize,
    /// Edges.
    pub edges: usize,
    /// The database file's size in bytes.
    pub db_bytes: u64,
    /// The latest `indexed_at` of any file, in milliseconds since the epoch; `None` when no file is indexed.
    pub last_indexed_ms: Option<i64>,
    /// The working tree's changes since the index; `None` when the measurement is unavailable or fails.
    pub changes: Option<PendingChangeCounts>,
    /// Whether the project has a search sidecar to search with.
    pub search_sidecar: bool,
    /// References still pending resolution (an interrupted index run left them).
    pub pending_references: usize,
    /// Nodes per kind, the kinds that have any, by kind name.
    pub nodes_by_kind: Vec<(String, usize)>,
    /// Files per language, the languages that have any, by language name.
    pub files_by_language: Vec<(String, usize)>,
    /// The running binary's package version.
    pub running_version: String,
    /// The extraction version the running binary indexes with.
    pub running_extraction_version: u32,
    /// Files with symbols per language, by language name, for the languages expected to yield symbols.
    pub parsed_by_language: Vec<(String, usize)>,
    /// The index's `indexed_with_version` stamp as stored; `None` when the index carries none.
    pub built_with_version: Option<String>,
    /// The index's `indexed_with_extraction_version` stamp, read as the fork's `parseInt` reads it.
    pub built_with_extraction_version: Option<i64>,
    /// The fork's `isIndexStale`: an index exists and its extraction stamp is absent or older than this build's.
    pub reindex_recommended: bool,
}
