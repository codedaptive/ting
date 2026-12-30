use std::path::PathBuf;
use super::StoreState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GraphRecord {
    pub graph_id: i64,
    pub identity: Option<String>,
    pub repository: String,
    pub commit: String,
    pub parent: Option<String>,
    pub scope_digest: String,
    pub file: PathBuf,
    pub search_index_file: PathBuf,
    pub search_generation: i64,
    pub superseded_search_index_files: Vec<PathBuf>,
    pub state: StoreState,
    pub branches: Vec<String>,
    pub last_used_at: Option<i64>,
    pub unreferenced_since: Option<i64>,
}
