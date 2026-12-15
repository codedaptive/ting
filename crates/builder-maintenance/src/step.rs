use crate::gone::remove_gone_step;
use builder_holds::{kind_name, HoldKey, JobOutcome, ServiceShared};
use builder_protocol::StepOutcome;
use builder_queue::{JobKind, QueuedJob};
use std::path::Path;
use std::sync::Arc;
use store_wal::TruncateOutcome;
use watch_sync_errors::WatchSyncError;

/// Runs a step without the service lock, except for queue cleanup, reading a truncate's hold, remove-gone's reads
/// and releases of the holds, and recording its per-job outcome.
/// Failure and unavailability also become job failures, so the job log records their reasons.
pub fn maintenance_job(shared: &Arc<ServiceShared>, job: &QueuedJob) -> JobOutcome {
    let outcome = match job.kind {
        JobKind::MaintainCleanUp => match shared.lock().queue.clean_up() {
            Ok(removed) => StepOutcome::Done(format!("removed {removed} finished rows")),
            Err(error) => StepOutcome::Failed(error.to_string()),
        },
        JobKind::MaintainTruncateWal => truncate_wal_step(shared, &job.root, job.folder.as_deref()),
        JobKind::MaintainRemoveGone => remove_gone_step(shared),
        JobKind::MaintainPins => StepOutcome::NotAvailable(
            "the builder has no pinned-root catch-up step (fork 4fdda779 pinned-open.ts reads listRegisteredProjects \
             with PROJECT_FLAG_PINNED); once ported, a pinned root's catch-up is an ordinary sync job"
                .into(),
        ),
        _ => StepOutcome::Failed(format!("{} is not a maintenance job", kind_name(job.kind))),
    };
    shared.lock().maintenance.insert(job.id.clone(), outcome.clone());
    match outcome {
        StepOutcome::Done(_) => Ok(None),
        StepOutcome::Failed(message) => Err(WatchSyncError::Failed(message)),
        StepOutcome::NotAvailable(reason) => Err(WatchSyncError::Failed(format!("not available: {reason}"))),
    }
}

/// Runs `Store::truncate_wal` on the store of the root's hold in `folder` (its index there) when that hold is not
/// released and owned by this process, after releasing the service lock. Any other root is a `Failed` step naming it. Store's public API only (never
/// PersistenceKit directly).
pub(crate) fn truncate_wal_step(shared: &ServiceShared, root: &str, folder: Option<&str>) -> StepOutcome {
    let store = {
        let state = shared.lock();
        state
            .holds
            .get(&HoldKey::of(Path::new(root), folder))
            .filter(|hold| !hold.closed && hold.owner)
            .and_then(|hold| hold.store.clone())
    };
    match store {
        Some(store) => step_outcome_of(store.truncate_wal()),
        None => StepOutcome::Failed(format!("{root} is not held for writing by the index builder")),
    }
}

/// Follows the fork's reading of a TRUNCATE checkpoint (codegraph-ours 4fdda779, `src/db/wal-valve.ts:276-277` and
/// `runWalHeal` at `src/db/index.ts:804-806`): a result row means the checkpoint ran, even when busy, and is logged;
/// no result means it did not run, is not logged, and the next pass retries. So `Refused` is a `Failed` step, which
/// the window records and moves past (server spec item 18), and the next window retries it.
pub(crate) fn step_outcome_of(outcome: TruncateOutcome) -> StepOutcome {
    match outcome {
        TruncateOutcome::Checkpointed => StepOutcome::Done("TRUNCATE checkpoint ran".into()),
        TruncateOutcome::Refused => {
            StepOutcome::Failed("the store refused the TRUNCATE checkpoint; the next window retries".into())
        }
    }
}
