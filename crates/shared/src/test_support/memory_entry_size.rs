use super::memory_entry::MemoryEntry;
use crate::FileSourceError;

impl MemoryEntry {
    pub(super) fn size(&self) -> Result<u64, FileSourceError> {
        u64::try_from(match self {
            Self::File(bytes) => bytes.len(),
            Self::Link(target) => target.as_os_str().as_encoded_bytes().len(),
            _ => 0,
        })
        .map_err(|e| FileSourceError::Io(e.to_string()))
    }
}
