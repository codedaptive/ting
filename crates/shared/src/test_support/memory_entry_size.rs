use super::memory_entry::MemoryEntry;
use crate::FileSourceError;

impl MemoryEntry {
    pub(super) fn size(&self) -> Result<u64, FileSourceError> {
        match self {
            Self::File(bytes) => u64::try_from(bytes.len()).map_err(|e| FileSourceError::Io(e.to_string())),
            _ => Ok(0),
        }
    }
}
