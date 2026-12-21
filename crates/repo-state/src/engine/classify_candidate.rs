use std::collections::HashMap;
use std::path::Path;

use super::content_memo::ContentMemo;
use super::disk_content_hash::DiskContent;
use super::path_change::PathChange;
use super::sync_candidate::SyncCandidate;
use ::source_files::SourceStat;

pub(super) fn classify_candidate(
    root: &Path,
    candidate: &SyncCandidate,
    stamps: &HashMap<String, (SourceStat, i64)>,
    memo: Option<&ContentMemo>,
) -> (PathChange, Option<DiskContent>) {
    DiskContent::classify(
        root,
        &candidate.path,
        candidate.tracked_hash.as_deref(),
        stamps.get(&candidate.path).copied(),
        candidate.in_scope,
        memo,
    )
}
