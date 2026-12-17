//! The single read-only, tracked-first full-content count used by inline and bounded status probes.

use std::path::Path;

use super::classify_discovered_path::classify_discovered_path;
use super::path_change::PathChange;
use super::whole_tree_candidates::whole_tree_candidates;
use super::PendingChangeCounts;
use ::shared_model::ScanConfig;
use ::graph_api::IndexRead;
use ::store_kit::StoreError;
use ::graph_api::SyncReads;

pub(super) enum CountPhase<'a> {
    Hashes,
    Discovery,
    Discovered,
    Candidate(&'a str),
    #[cfg(any(debug_assertions, feature = "test-support"))]
    Classified(&'a str, PendingChangeCounts),
}

/// Check before loading tracked hashes, after that load, after whole-tree discovery and before each candidate.
/// Discovery and candidate reads have no internal checkpoints. The caller chooses whether a checkpoint can cancel
/// the count; cancellation returns an error, never partial counts. Tests also observe each applied classification.
pub(super) fn count_change_core<R: IndexRead + SyncReads + ?Sized, E: From<StoreError>>(
    sources: &dyn source_api::SourceAccess,
    root: &Path,
    reader: &R,
    scan: &ScanConfig,
    mut checkpoint: impl FnMut(CountPhase<'_>) -> Result<(), E>,
) -> Result<PendingChangeCounts, E> {
    checkpoint(CountPhase::Hashes)?;
    let tracked = reader.file_hashes().map_err(StoreError::from)?;
    checkpoint(CountPhase::Discovery)?;
    let (candidates, _) = whole_tree_candidates(sources, root, tracked, scan);
    checkpoint(CountPhase::Discovered)?;
    let mut counts = PendingChangeCounts::default();
    for candidate in &candidates {
        checkpoint(CountPhase::Candidate(&candidate.path))?;
        match classify_discovered_path(
            sources,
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
        #[cfg(any(debug_assertions, feature = "test-support"))]
        checkpoint(CountPhase::Classified(&candidate.path, counts))?;
    }
    Ok(counts)
}
