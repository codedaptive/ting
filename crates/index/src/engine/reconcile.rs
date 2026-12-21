use std::path::Path;

use super::classify_path::classify_path;
use ::repo_state::engine::path_change::PathChange;
use ::repo_state::engine::sync_candidate::SyncCandidate;
use super::sync_plan::SyncPlan;
use crate::run_extraction_pool;

pub(super) fn reconcile(
    root: &Path,
    candidates: &[SyncCandidate],
    threads: usize,
    window: usize,
    stop: &dyn Fn() -> bool,
) -> SyncPlan {
    let mut plan = SyncPlan::default();
    let classify = |i: usize| {
        let c = &candidates[i];
        classify_path(root, &c.path, c.tracked_hash.as_deref(), c.tracked_stat, c.never_parsed, c.in_scope)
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
        !stop()
    });
    plan
}
