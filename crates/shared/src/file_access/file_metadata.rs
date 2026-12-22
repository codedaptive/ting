use super::{EntryKind, FileIdentity};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileMetadata {
    pub kind: EntryKind,
    pub size: u64,
    pub modified_at: Option<i64>,
    pub identity: Option<FileIdentity>,
}
