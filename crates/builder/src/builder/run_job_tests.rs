// codechi:test rit
use super::builder_test_support::{idle_shared, repo};
use super::run_job::run_job;
use super::StepOutcome;
use crate::JobKind;
use crate::QueuedJob;
use ::watch_sync::WatchSyncError;

#[test]
fn the_kinds_of_later_features_are_not_available_yet() {
    let (shared, _) = idle_shared("run-job-later");
    for (kind, name) in [
        (JobKind::Recover, "recover"),
        (JobKind::Teardown, "teardown"),
        (JobKind::Housekeeping, "housekeeping"),
    ] {
        let job = QueuedJob { id: "x".into(), kind, root: "/r".into(), folder: None, paths: vec![], also_roots: vec![], attempt: 0, not_before_ms: 0 };
        assert_eq!(
            run_job(&shared, &job),
            Err(WatchSyncError::Failed(format!("{name} jobs are not available yet")))
        );
    }
}

#[test]
fn a_sync_of_a_root_not_held_is_refused_and_an_open_of_one_does_nothing() {
    let (shared, _) = idle_shared("run-job-unheld");
    let dir = repo("run-job-unheld-root");
    let root = dir.to_string_lossy().into_owned();
    let job = |kind| QueuedJob { id: "x".into(), kind, root: root.clone(), folder: None, paths: vec![], also_roots: vec![], attempt: 0, not_before_ms: 0 };
    assert_eq!(
        run_job(&shared, &job(JobKind::Sync)),
        Err(WatchSyncError::Failed(format!("{root} was released by the index builder")))
    );
    assert_eq!(run_job(&shared, &job(JobKind::Open)), Ok(None));
    assert!(shared.lock().holds.is_empty());
}

#[test]
fn the_maintenance_kinds_run_as_maintenance_jobs_and_record_their_step_by_id() {
    let (shared, _) = idle_shared("run-job-maintenance");
    for (id, kind) in [
        ("m1", JobKind::MaintainCleanUp),
        ("m2", JobKind::MaintainTruncateWal),
        ("m3", JobKind::MaintainRemoveGone),
        ("m4", JobKind::MaintainPins),
    ] {
        let job = QueuedJob { id: id.into(), kind, root: "(maintenance)".into(), folder: None, paths: vec![], also_roots: vec![], attempt: 0, not_before_ms: 0 };
        let outcome = run_job(&shared, &job);
        if let Err(error) = &outcome {
            assert!(!error.message().ends_with("jobs are not available yet"), "{kind:?}: {error:?}");
        }
        assert!(shared.lock().maintenance.contains_key(id), "{kind:?} recorded its step");
    }
    assert_eq!(shared.lock().maintenance["m1"], StepOutcome::Done("removed 0 finished rows".into()));
}

mod integration {
    use super::*;

    #[test]
    fn zit_seed_job_without_source_fails_with_the_missing_source_error() {
        let (shared, _) = idle_shared("run-job-seed-no-source");
        let job = QueuedJob { id: "x".into(), kind: JobKind::Seed, root: "/r".into(), folder: None, paths: vec![], also_roots: vec![], attempt: 0, not_before_ms: 0 };
        assert_eq!(run_job(&shared, &job), Err(WatchSyncError::Failed("a seed job names no source".into())));
    }
}
