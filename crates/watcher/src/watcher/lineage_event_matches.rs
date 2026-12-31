use std::path::{Path, PathBuf};

pub(super) fn lineage_event_matches(targets: &[PathBuf], event: &Path) -> bool {
    targets.iter().any(|target| event.starts_with(target))
}
