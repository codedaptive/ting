use crate::done::lineage::storage::{StorageFile, StorageKind, StorageStep};
use crate::done::lineage::LineageRun;

pub(crate) fn run(name: &str, facts: &[(&str, &str)]) -> LineageRun {
    LineageRun {
        name: name.into(),
        facts: facts.iter().map(|&(key, value)| (key.into(), value.into())).collect(),
        steps: vec![],
        guidance: vec![],
        ninth: vec![],
        parent_moves: vec![],
    }
}

pub(crate) fn file(area: &str, name: &str, bytes: Option<u64>, kind: StorageKind) -> StorageFile {
    StorageFile { area: area.into(), name: name.into(), bytes, kind }
}

pub(crate) fn step(name: &str, files: Vec<StorageFile>, peak: Option<u64>) -> StorageStep {
    StorageStep { step: name.into(), files, pins: vec![], unread: vec![], peak }
}
