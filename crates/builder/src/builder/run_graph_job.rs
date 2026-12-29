use std::path::Path;

use super::graph_prepared::GraphPrepared;
use super::job_deadline_at::job_deadline_at;
use super::job_outcome::JobOutcome;
use super::kind_name::kind_name;
use super::prepare_graph_job::prepare_graph_job;
use super::queue_branch_moves::queue_branch_moves;
use super::service_shared::ServiceShared;
use crate::{JobKind, QueuedJob};
use ::shared::git::default_vcs;
use ::watch_sync::WatchSyncError;

pub(super) fn run_graph_job(shared: &ServiceShared, job: &QueuedJob) -> JobOutcome {
    let Some(target) = &job.graph else {
        return Err(WatchSyncError::Failed(format!("the {} job {} names no graph", kind_name(job.kind), job.id)));
    };
    let Some(folder) = job.folder.as_deref().map(Path::new) else {
        return Ok(None);
    };
    let (depth, deadline_ms, cancel) = {
        let state = shared.lock();
        (
            state.queue.depth.clone(),
            job_deadline_at(&state.job_clocks, &job.id),
            state.cancellations.get(&job.id).cloned(),
        )
    };
    if depth(folder).is_some() {
        return Ok(None);
    }
    let prepared = prepare_graph_job(
        shared,
        &job.id,
        target,
        job.kind == JobKind::BuildRootGraph,
        cancel.as_deref(),
        deadline_ms,
        || depth(folder),
    )?;
    if matches!(prepared, Some(GraphPrepared::Published { .. } | GraphPrepared::KeptWithoutPointer { .. })) {
        queue_branch_moves(shared, folder, &default_vcs());
    }
    Ok(None)
}
