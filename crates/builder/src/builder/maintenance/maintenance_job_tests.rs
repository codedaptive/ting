// codechi:test rit
use std::sync::Arc;

use super::super::builder_test_support::idle_shared;
use super::super::service_shared::ServiceShared;
use super::maintenance_job::maintenance_job;
use super::StepOutcome;
use crate::JobKind;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;
use crate::MAINTENANCE_ROOT;

fn job(id: &str, kind: JobKind, root: &str) -> QueuedJob {
    QueuedJob { id: id.into(), kind, root: root.into(), folder: None, paths: vec![], also_roots: vec![], attempt: 0, not_before_ms: 0 }
}

/// The outcome the job recorded under its id.
fn recorded_outcome(shared: &ServiceShared, id: &str) -> StepOutcome {
    shared.lock().maintenance.get(id).cloned().expect("the job recorded its outcome by its id")
}

/// The reason of a `NotAvailable` outcome, after checking the job answered it as `not available: <reason>`.
fn not_available(shared: &Arc<ServiceShared>, job: &QueuedJob) -> String {
    let outcome = maintenance_job(shared, job);
    let StepOutcome::NotAvailable(reason) = recorded_outcome(shared, &job.id) else {
        panic!("{:?} should be not available", job.kind);
    };
    assert_eq!(outcome, Err(WatchSyncError::Failed(format!("not available: {reason}"))));
    reason
}

#[test]
fn clean_up_runs_the_queue_seam_and_is_done_with_its_count() {
    let (shared, _) = idle_shared("maintenance-clean-up");
    let outcome = maintenance_job(&shared, &job("m1", JobKind::MaintainCleanUp, MAINTENANCE_ROOT));
    assert_eq!(outcome, Ok(None));
    assert_eq!(recorded_outcome(&shared, "m1"), StepOutcome::Done("removed 0 finished rows".into()));
    assert_eq!(shared.lock().queue.clean_ups, 1, "the queue's clean-up seam ran once");
}

#[test]
fn remove_gone_is_done_with_its_counts() {
    let (shared, _) = idle_shared("maintenance-remove-gone");
    let outcome = maintenance_job(&shared, &job("m3", JobKind::MaintainRemoveGone, MAINTENANCE_ROOT));
    assert_eq!(outcome, Ok(None));
    assert_eq!(
        recorded_outcome(&shared, "m3"),
        StepOutcome::Done("tore down 0 gone roots, released 0 vanished held roots".into())
    );
}

#[test]
fn pins_are_not_available_until_the_pinned_root_step_is_ported() {
    let (shared, _) = idle_shared("maintenance-pins");
    let reason = not_available(&shared, &job("m4", JobKind::MaintainPins, MAINTENANCE_ROOT));
    assert!(
        reason.contains("pinned-root catch-up") && reason.contains("pinned-open.ts") && !reason.contains("registry"),
        "{reason}"
    );
}

mod integration {
    use super::*;

    #[test]
    fn an_unheld_roots_truncate_records_and_answers_its_failure() {
        let (shared, _) = idle_shared("maintenance-truncate");
        let outcome = maintenance_job(&shared, &job("m2", JobKind::MaintainTruncateWal, "/x/r"));
        assert_eq!(
            recorded_outcome(&shared, "m2"),
            StepOutcome::Failed("/x/r is not held for writing by the index builder".into())
        );
        assert_eq!(outcome, Err(WatchSyncError::Failed("/x/r is not held for writing by the index builder".into())));
    }
}
