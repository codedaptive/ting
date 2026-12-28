use super::status_part::StatusPart;
use ::repo_state::{PendingChangeCounts, WorktreeIndexMismatch};
use ::server_core::projects::StatusLineageRead;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct StatusFacts {
    pub not_read_in_time: Vec<StatusPart>,
    pub lineage: Option<StatusLineageRead>,
    pub project_path: PathBuf,
    pub index_path: PathBuf,
    pub files: usize,
    pub nodes: usize,
    pub edges: usize,
    pub pending_refs: usize,
    pub db_bytes: u64,
    pub wal_bytes: u64,
    pub wal_heal_threshold: u64,
    pub last_indexed_ms: Option<i64>,
    pub nodes_by_kind: Vec<(String, usize)>,
    pub files_by_language: Vec<(String, usize)>,
    pub parsed_by_language: Vec<(String, usize)>,
    pub changes: PendingChangeCounts,
    pub search_sidecar_present: bool,
    pub rebuild_in_progress: bool,
    pub mismatch: Option<WorktreeIndexMismatch>,
    pub current_extraction_version: u32,
    pub version: String,
    pub built_with_version: Option<String>,
    pub built_with_extraction_version: Option<i64>,
    pub store_format: Option<i32>,
    pub reindex_recommended: bool,
    pub frameworks_changed: Option<::index::FrameworkChanges>,
    pub index_state: Option<::index::IndexState>,
    pub health: ::shared::IndexHealth,
    pub waiting_references: usize,
    pub layer_states: Vec<::store::LayerState>,
}
