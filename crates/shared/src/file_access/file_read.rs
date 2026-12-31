use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRead {
    pub path: PathBuf,
    pub size: u64,
    pub modified_at: Option<i64>,
    pub bytes: Option<Vec<u8>>,
}
