use std::path::PathBuf;

use super::{memory_entry::MemoryEntry, MemoryFileSource};
use crate::{FileMetadata, FileSourceError};

impl MemoryFileSource {
    pub(super) fn entry_metadata(&self, (resolved, entry): (PathBuf, &MemoryEntry)) -> Result<FileMetadata, FileSourceError> {
        if matches!(entry, MemoryEntry::Other) {
            return Err(FileSourceError::NotAFile);
        }
        Ok(FileMetadata {
            kind: entry.kind(),
            size: entry.size()?,
            identity: self.identities.get(&resolved).copied(),
            modified_at: self.modified_at,
        })
    }
}
