//! `reconcile`: classify every sync candidate on the extraction pool, pre-filtering by stat.

use std::path::Path;

use crate::classify_path::classify_path;
use ::repo_state_candidates::path_change::PathChange;
use ::repo_state_candidates::sync_candidate::SyncCandidate;
use crate::sync_plan::SyncPlan;
use index_workers::run_extraction_pool;

/// Runs `classify_path` for each of `candidates` on `threads` threads (`window` ahead of the gathering, as for
/// extraction) and gathers the verdicts into a plan, in candidate order. Regular files whose recorded size and
/// nonzero mtime match skip reading unless their grammar failed to load; other files' reads and hashes are spread
/// like extraction. Grammar-load failures are retried even with matching content; otherwise matching hashes under
/// a new stat count as unchanged and are also listed for a stat-only refresh.
pub fn reconcile(
    sources: &(dyn source_api::SourceRead + Sync),
    root: &Path,
    candidates: &[SyncCandidate],
    threads: usize,
    window: usize,
) -> SyncPlan {
    let mut plan = SyncPlan::default();
    let classify = |i: usize| {
        let c = &candidates[i];
        classify_path(sources, root, &c.path, c.tracked_hash.as_deref(), c.tracked_stat, c.never_parsed, c.in_scope)
    };
    run_extraction_pool(candidates.len(), threads, window, classify, |i, change| {
        let path = candidates[i].path.clone();
        match change {
            PathChange::Added => plan.added.push(path),
            PathChange::Modified => plan.modified.push(path),
            PathChange::Removed => plan.removed.push(path),
            PathChange::Unchanged => plan.unchanged += 1,
            PathChange::Restat(stat) => {
                plan.restat.push((path, stat));
                plan.unchanged += 1;
            }
            PathChange::Absent => {}
            PathChange::Unreadable(err) => plan.unreadable.push((path, err)),
        }
        true
    });
    plan
}
