use ::tool_support::project::StatusLineage;

use super::change_counts::ChangeCounts;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatusFacts {
    pub files: usize,
    pub nodes: usize,
    pub edges: usize,
    pub db_bytes: u64,
    pub last_indexed_ms: Option<i64>,
    pub changes: Option<ChangeCounts>,
    pub search_sidecar: bool,
    pub pending_references: usize,
    pub nodes_by_kind: Vec<(String, usize)>,
    pub files_by_language: Vec<(String, usize)>,
    pub running_version: String,
    pub running_extraction_version: u32,
    pub parsed_by_language: Vec<(String, usize)>,
    pub built_with_version: Option<String>,
    pub built_with_extraction_version: Option<i64>,
    pub reindex_recommended: bool,
    pub lineage: Option<StatusLineage>,
}
