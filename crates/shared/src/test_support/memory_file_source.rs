use std::collections::BTreeMap;
use std::path::PathBuf;

use super::memory_entry::MemoryEntry;
use crate::FileIdentity;

pub struct MemoryFileSource {
    pub(super) root: PathBuf,
    pub(super) entries: BTreeMap<PathBuf, MemoryEntry>,
    pub(super) modified_at: Option<i64>,
    pub(super) identities: BTreeMap<PathBuf, FileIdentity>,
}
