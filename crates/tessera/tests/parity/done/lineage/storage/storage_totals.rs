use super::{StorageKind, StorageStep};

pub fn storage_totals(step: &StorageStep) -> [u64; 4] {
    let mut totals = [0; 4];
    for file in &step.files {
        let slot = match file.kind {
            StorageKind::Graph => 0,
            StorageKind::Generation => 1,
            StorageKind::Search => 2,
            StorageKind::Other => 3,
        };
        totals[slot] += file.bytes.unwrap_or_default();
    }
    totals
}
