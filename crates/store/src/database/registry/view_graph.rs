use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewGraph {
    pub identity: String,
    pub file: PathBuf,
    pub search_index_file: PathBuf,
}
