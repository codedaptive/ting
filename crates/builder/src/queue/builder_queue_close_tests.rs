// codechi:test zit
use super::queue_test_support::open_queue;
use super::{BuilderQueue, BuilderQueueError, JobKind};

#[test]
fn closed_queue_neither_leases_nor_reports_ready_but_reopen_recovers_waiting_job() {
    let (dir, clock, mut queue) = open_queue("close-lease");
    let job = queue.enqueue(JobKind::Sync, "/waiting", None, &[]).unwrap();
    queue.close();
    let ready = queue.ready_at();
    let leased = queue.lease(crate::Runner::Second);
    drop(queue);
    let mut reopened = BuilderQueue::open(&dir, clock).unwrap();
    let recovered = reopened.lease(crate::Runner::Second);
    assert_eq!(leased, None, "a closed queue must not lease waiting work");
    assert_eq!(ready, None, "a closed queue must not report waiting work ready");
    assert_eq!(recovered.map(|entry| entry.id), Some(job), "closing keeps the row for a later builder");
}

#[test]
fn closing_twice_preserves_waiting_jobs_and_refuses_coalescing() {
    let (dir, clock, mut queue) = open_queue("close-waiting");
    queue.enqueue(JobKind::Sync, "/waiting", None, &[]).unwrap();
    let before = queue.state();
    queue.close();
    queue.close();
    assert_eq!(queue.enqueue(JobKind::Sync, "/waiting", None, &[]), Err(BuilderQueueError::Stopping));
    assert_eq!(queue.state(), before);
    drop(queue);
    let mut reopened = BuilderQueue::open(&dir, clock).unwrap();
    assert_eq!(reopened.state(), before);
    assert!(reopened.enqueue(JobKind::ColdBuild, "/next", None, &[]).is_ok());
}
