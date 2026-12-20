// codechi:test rit
use super::queue_test_support::job;
use super::retry_after::retry_after;
use super::{JobKind, MAINTENANCE_ROOT};
use ::watch_sync::WatchSyncError;

fn locked() -> WatchSyncError {
    WatchSyncError::LockUnavailable("held".into())
}

#[test]
fn any_other_failure_or_kind_is_final() {
    let failed = WatchSyncError::Failed("corrupt".into());
    assert_eq!(retry_after(&job("c", JobKind::CatchUp, "/r"), &failed), None);
    for kind in [JobKind::Sync, JobKind::WatchSync, JobKind::ColdBuild, JobKind::Seed, JobKind::Open, JobKind::Recover] {
        assert_eq!(retry_after(&job("j", kind, "/r"), &locked()), None, "{kind:?}");
    }
}

#[test]
fn a_failed_maintenance_job_is_never_retried() {
    let failed = WatchSyncError::Failed("not available".into());
    for kind in [
        JobKind::MaintainCleanUp,
        JobKind::MaintainTruncateWal,
        JobKind::MaintainRemoveGone,
        JobKind::MaintainPins,
    ] {
        let maintenance = job("m", kind, MAINTENANCE_ROOT);
        assert_eq!(retry_after(&maintenance, &locked()), None, "{kind:?} contended");
        assert_eq!(retry_after(&maintenance, &failed), None, "{kind:?} failed");
    }
}
