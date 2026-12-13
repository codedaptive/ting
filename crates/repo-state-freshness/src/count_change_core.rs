//! The single read-only, tracked-first full-content count used by inline and bounded status probes.

use std::path::Path;

use super::classify_discovered_path::classify_discovered_path;
use super::path_change::PathChange;
use super::whole_tree_candidates::whole_tree_candidates;
use super::PendingChangeCounts;
use ::source_files::ScanConfig;
use ::store::IndexRead;
use ::store::StoreError;
use ::store::SyncReads;

/// Check before loading tracked hashes, after that load, after whole-tree discovery and before each candidate.
/// Discovery and candidate reads have no internal checkpoints. The caller chooses whether a checkpoint can cancel
/// the count; cancellation returns an error, never partial counts.
pub(super) fn count_change_core<R: IndexRead + SyncReads + ?Sized, E: From<StoreError>>(
    root: &Path,
    reader: &R,
    scan: &ScanConfig,
    mut checkpoint: impl FnMut() -> Result<(), E>,
) -> Result<PendingChangeCounts, E> {
    checkpoint()?;
    let tracked = reader.file_hashes()?;
    checkpoint()?;
    let (candidates, _) = whole_tree_candidates(root, tracked, scan);
    checkpoint()?;
    let mut counts = PendingChangeCounts::default();
    for candidate in &candidates {
        checkpoint()?;
        match classify_discovered_path(
            root,
            &candidate.path,
            candidate.tracked_hash.as_deref(),
            candidate.in_scope,
        ) {
            PathChange::Added => counts.added += 1,
            PathChange::Modified => counts.modified += 1,
            PathChange::Removed => counts.removed += 1,
            PathChange::Unchanged | PathChange::Restat(_) | PathChange::Absent | PathChange::Unreadable(_) => {}
        }
    }
    Ok(counts)
}
