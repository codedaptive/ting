// codechi:test zit
use super::queue_test_support::open_queue;
use super::{JobKind, QueueState, MAINTENANCE_ROOT};

#[test]
fn lists_the_running_job_and_the_waiting_ones_in_lease_order() {
    let (_dir, _clock, mut queue) = open_queue("state");
    assert_eq!(queue.state(), QueueState::default());
    let x = queue.enqueue(JobKind::ColdBuild, "/x", None, &[]).unwrap();
    queue.lease_next().unwrap();
    let y = queue.enqueue(JobKind::ColdBuild, "/y", None, &[]).unwrap();
    let z = queue.enqueue(JobKind::WatchSync, "/z", None, &["a.rs".to_string()]).unwrap();
    let w = queue.enqueue(JobKind::CatchUp, "/w", None, &[]).unwrap();
    let state = queue.state();
    assert_eq!(state.running.into_iter().map(|j| (j.id, j.kind)).collect::<Vec<_>>(), [(x, JobKind::ColdBuild)]);
    let waiting: Vec<String> = state.waiting.into_iter().map(|j| j.id).collect();
    assert_eq!(waiting, [y, z, w]);
}

#[test]
fn lists_waiting_jobs_in_queue_order_with_maintenance_last() {
    let (_dir, _clock, mut queue) = open_queue("state-maintenance");
    let m1 = queue.enqueue(JobKind::MaintainCleanUp, MAINTENANCE_ROOT, None, &[]).unwrap();
    let cold = queue.enqueue(JobKind::ColdBuild, "/c", None, &[]).unwrap();
    let m2 = queue.enqueue(JobKind::MaintainTruncateWal, "/held", None, &[]).unwrap();
    let sync = queue.enqueue(JobKind::Sync, "/s", None, &[]).unwrap();
    let waiting: Vec<String> = queue.state().waiting.into_iter().map(|j| j.id).collect();
    assert_eq!(waiting, [cold, sync, m1, m2]);
}
