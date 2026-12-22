use super::memory_entry::MemoryEntry;
use crate::EntryKind;

impl MemoryEntry {
    pub(super) fn kind(&self) -> EntryKind {
        match self {
            Self::File(_) => EntryKind::File,
            Self::Dir => EntryKind::Directory,
            Self::Link(_) => EntryKind::Symlink,
            Self::Other => EntryKind::Other,
        }
    }
}
