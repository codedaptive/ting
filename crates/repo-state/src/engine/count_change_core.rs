use std::collections::HashSet;
use std::path::Path;

use super::classify_discovered_path::classify_discovered_path;
use super::path_change::PathChange;
use super::whole_tree_candidates::whole_tree_candidates;
use super::PendingChangeCounts;
use ::source_files::ScanConfig;
use ::store::IndexRead;
use ::store::StoreError;
use ::store::SyncReads;

pub(super) enum CountPhase<'a> {
    Hashes,
    Discovery,
    Discovered,
    Candidate(&'a str),
    #[cfg(test)]
    Classified(&'a str, PendingChangeCounts),
}

pub(super) fn count_change_core<R: IndexRead + SyncReads + ?Sized, E: From<StoreError>>(
    root: &Path,
    reader: &R,
    scan: &ScanConfig,
    left_out: &HashSet<String>,
    mut checkpoint: impl FnMut(CountPhase<'_>) -> Result<(), E>,
) -> Result<PendingChangeCounts, E> {
    checkpoint(CountPhase::Hashes)?;
    let tracked = reader.file_hashes()?;
    checkpoint(CountPhase::Discovery)?;
    let (candidates, _) = whole_tree_candidates(root, tracked, scan);
    checkpoint(CountPhase::Discovered)?;
    let mut counts = PendingChangeCounts::default();
    for candidate in &candidates {
        if left_out.contains(&candidate.path) {
            continue;
        }
        checkpoint(CountPhase::Candidate(&candidate.path))?;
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
        #[cfg(test)]
        checkpoint(CountPhase::Classified(&candidate.path, counts))?;
    }
    Ok(counts)
}
