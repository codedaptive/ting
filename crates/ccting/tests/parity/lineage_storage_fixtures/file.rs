use crate::done::lineage::storage::{StorageFile, StorageKind};

pub(crate) fn file(area: &str, name: &str, bytes: Option<u64>, kind: StorageKind) -> StorageFile {
    StorageFile { area: area.into(), name: name.into(), bytes, kind }
}
