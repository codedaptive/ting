use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRequest {
    pub path: PathBuf,
    pub size: Option<u64>,
}
