// codechi:test zit
use super::builder_test_support::idle_shared;
use super::cancel_index_jobs::cancel_index_jobs;
use super::hold_key::HoldKey;
use crate::JobKind;

#[test]
fn replacement_spares_the_base_and_other_folders() {
    let (shared, _record) = idle_shared("replace-index-jobs");
    let mut state = shared.lock();
    let key = HoldKey { root: "/layer".into(), folder: None };
    let base = state.queue.enqueue(JobKind::Sync, "/base", None, &[]).unwrap();
    let other = state.queue.enqueue(JobKind::Sync, "/layer", Some("other"), &[]).unwrap();
    for kind in [JobKind::Seed, JobKind::CatchUp, JobKind::Sync, JobKind::WatchSync, JobKind::MaintainTruncateWal] {
        state.queue.enqueue(kind, "/layer", None, &[]).unwrap();
    }
    assert!(cancel_index_jobs(&mut state, &key).is_empty());
    let ids: Vec<_> = state.queue.state().waiting.into_iter().map(|job| job.id).collect();
    assert_eq!(ids, [base, other]);
}
