//! `StatusFacts`: what `status` reports about an initialized project.

use repo_state_freshness::PendingChangeCounts;
use graph_data::WorktreeIndexMismatch;
use std::path::PathBuf;

/// The facts `status` prints: `StatusCliCommand` assembles them, `read_status_facts` fills the graph statistics and
/// `with_index_facts` folds in the index's own status facts (build stamps, state, re-index advice, health), and
/// `layer_states` holds the index state the read saw.
/// Reading the store's public reads is calling the owner, not copying tool-status, whose facts are MCP-shaped, use the bounded count and have no WAL or threshold.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatusFacts {
    /// The resolved project path, printed as given (not canonicalised).
    pub project_path: PathBuf,
    /// The project's data directory (`store_location::index_dir`).
    pub index_path: PathBuf,
    pub files: usize,
    pub nodes: usize,
    pub edges: usize,
    /// References an interrupted resolution pass left pending.
    pub pending_refs: usize,
    /// The database file's size on disk.
    pub db_bytes: u64,
    /// The WAL's size as the store reports it.
    pub wal_bytes: u64,
    /// The store's WAL heal threshold; a WAL over both it and the database is a killed session's leftover.
    pub wal_heal_threshold: u64,
    /// When the index was last written, in milliseconds since the epoch.
    pub last_indexed_ms: Option<i64>,
    /// Node counts by kind, in name order.
    pub nodes_by_kind: Vec<(String, usize)>,
    /// File counts by language, in name order.
    pub files_by_language: Vec<(String, usize)>,
    /// Files that yielded a symbol, per language expected to yield symbols, in the store's language-name order.
    pub parsed_by_language: Vec<(String, usize)>,
    /// Files added, modified and removed since the index.
    pub changes: PendingChangeCounts,
    /// Whether a readable search sidecar is there.
    pub search_sidecar: bool,
    /// Whether another process is rebuilding the index.
    pub rebuild_in_progress: bool,
    /// The other worktree whose index this one resolved to, if any.
    pub mismatch: Option<WorktreeIndexMismatch>,
    /// The extraction version this build writes.
    pub current_extraction_version: u32,
    /// The running build's version.
    pub version: String,
    /// The version of the build that wrote the index, as stamped.
    pub built_with_version: Option<String>,
    /// The extraction version the index was written with, as stamped.
    pub built_with_extraction_version: Option<i64>,
    /// Whether a full re-index is advised: the index is stale or its frameworks changed.
    pub reindex_recommended: bool,
    /// Frameworks found or lost since the last full index; `None` when none changed.
    pub frameworks_changed: Option<::index_status::FrameworkChanges>,
    /// How the last full index run ended; `None` when no known marker is stored.
    pub index_state: Option<::index_status::IndexState>,
    /// Files stored without their symbols, needing a re-index or carrying a parse error.
    pub health: ::shared_model::IndexHealth,
    /// The state of each layer the facts were read from, top layer first (SPEC-ting-server rule 53).
    pub layer_states: Vec<::graph_data::LayerState>,
}
