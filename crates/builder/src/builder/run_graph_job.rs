use super::job_deadline_at::job_deadline_at;
use super::job_outcome::JobOutcome;
use super::kind_name::kind_name;
use super::prepare_graph_job::prepare_graph_job;
use super::service_shared::ServiceShared;
use crate::{JobKind, QueuedJob};
use ::watch_sync::WatchSyncError;

pub(super) fn run_graph_job(shared: &ServiceShared, job: &QueuedJob) -> JobOutcome {
    let Some(target) = &job.graph else {
        return Err(WatchSyncError::Failed(format!("the {} job {} names no graph", kind_name(job.kind), job.id)));
    };
    let deadline_ms = job_deadline_at(&shared.lock().job_clocks, &job.id);
    let cancel = shared.lock().cancellations.get(&job.id).cloned();
    let root_from_nothing = job.kind == JobKind::BuildRootGraph;
    prepare_graph_job(shared, &job.id, target, root_from_nothing, cancel.as_deref(), deadline_ms).map(|_| None)
}
