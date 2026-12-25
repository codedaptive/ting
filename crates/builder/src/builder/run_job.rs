use std::sync::Arc;

use super::cold_build_job::cold_build_job;
use super::job_deadline_at::job_deadline_at;
use super::job_outcome::JobOutcome;
use super::kind_name::kind_name;
use super::maintenance::maintenance_job;
use super::open_job::open_job;
use super::run_graph_job::run_graph_job;
use super::seed_job::seed_job;
use super::service_shared::ServiceShared;
use super::sync_job::sync_job;
use crate::JobKind;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

pub(super) fn run_job(shared: &Arc<ServiceShared>, job: &QueuedJob) -> JobOutcome {
    match job.kind {
        JobKind::Open => {
            let deadline_ms = job_deadline_at(&shared.lock().job_clocks, &job.id);
            let flag = shared.lock().cancellations.get(&job.id).cloned();
            open_job(shared, &job.id, &job.root, job.folder.as_deref(), flag.as_deref(), deadline_ms).map(|()| None)
        }
        JobKind::ColdBuild => cold_build_job(shared, &job.id, &job.root, job.folder.as_deref()).map(|()| None),
        JobKind::Seed => seed_job(shared, job).map(|()| None),
        JobKind::Sync | JobKind::CatchUp | JobKind::WatchSync => sync_job(shared, job).map(Some),
        JobKind::MaintainCleanUp
        | JobKind::MaintainTruncateWal
        | JobKind::MaintainRemoveGone
        | JobKind::MaintainPins => maintenance_job(shared, job),
        JobKind::PrepareGraph | JobKind::BuildRootGraph => run_graph_job(shared, job),
        JobKind::Recover | JobKind::Teardown | JobKind::Housekeeping => {
            Err(WatchSyncError::Failed(format!("{} jobs are not available yet", kind_name(job.kind))))
        }
    }
}
