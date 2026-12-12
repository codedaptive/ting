// codechi:test rit
use super::queue_test_support::open_queue;
use super::JobKind;
use ::watch_sync::WatchSyncError;

#[test]
fn says_when_the_earliest_waiting_job_is_ready() {
    let (_dir, _clock, mut queue) = open_queue("ready-at");
    assert_eq!(queue.ready_at(), None, "nothing waits");
    let catch_up = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    assert_eq!(queue.ready_at(), Some(0), "ready now");
    queue.lease(crate::Runner::Second).unwrap();
    queue.fail(&catch_up, &WatchSyncError::LockUnavailable("held".into())).unwrap();
    assert_eq!(queue.ready_at(), Some(2_000), "a retry 1 s after 1000 ms");
    queue.enqueue(JobKind::ColdBuild, "/c", None, &[]).unwrap();
    assert_eq!(queue.ready_at(), Some(0));
}
