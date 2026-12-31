use super::{sync_plan::SyncPlan, sync_run::SyncRun};
use crate::{elapsed_ms, new_index_result, SyncResult};

pub(super) fn new_sync_result(
    run: &SyncRun,
    files_checked: usize,
    changed: usize,
    plan: SyncPlan,
) -> (SyncResult, Vec<String>) {
    let result = SyncResult {
        success: false,
        cancelled: false,
        files_checked,
        added: plan.added,
        modified: plan.modified,
        removed: Vec::new(),
        unchanged: plan.unchanged,
        failed: plan
            .unreadable
            .iter()
            .map(|(path, _)| path.clone())
            .collect(),
        not_read: Vec::new(),
        nodes_removed: 0,
        edges_reattached: 0,
        references_resurrected: 0,
        extraction: new_index_result(changed, elapsed_ms(run.started.elapsed())),
        warnings: plan
            .unreadable
            .iter()
            .map(|(path, err)| format!("could not read {path}: {err}"))
            .collect(),
    };
    (result, plan.removed)
}
