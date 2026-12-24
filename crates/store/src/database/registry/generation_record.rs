use std::path::PathBuf;
use super::StoreState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerationRecord {
    pub generation: u64,
    pub file: PathBuf,
    pub search_index_file: PathBuf,
    pub state: StoreState,
    pub pins: Vec<String>,
}
