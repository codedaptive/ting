use crate::done::lineage::storage::{StorageFile, StorageStep};

pub(crate) fn step(name: &str, files: Vec<StorageFile>, peak: Option<u64>) -> StorageStep {
    StorageStep { step: name.into(), files, pins: vec![], unread: vec![], peak }
}
