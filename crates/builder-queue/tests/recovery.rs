mod support;

use builder_queue::{test_support::row, BuilderQueue, BuilderQueueError, JobKind, QueuedJob};
use queuekit::{wall_now_secs, DrainLease, QueueBackend, HLC};
use shared::test_support::TempDir;
use support::{open_queue, TestClock};
use watch_sync_errors::WatchSyncError;

#[test]
fn claims_rows_in_stamp_order_coalescing_syncs_and_finishing_unreadable_rows() {
    let (_dir, _, mut queue) = open_queue("intake");
    let stamped = |id: &str, kind, root: &str, physical_time| {
        let job = QueuedJob {
            id: id.into(),
            kind,
            root: root.into(),
            folder: None,
            paths: vec![],
            also_roots: vec![],
            attempt: 0,
            not_before_ms: 0,
        };
        row(&job, HLC { physical_time, logical_count: 0, node_id: 1 })
    };
    let backend = queue.backend();
    backend.write(&stamped("b", JobKind::Sync, "/r", 20)).unwrap();
    backend.write(&stamped("a", JobKind::ColdBuild, "/c", 10)).unwrap();
    backend.write(&stamped("dup", JobKind::Sync, "/r", 30)).unwrap();
    let mut junk = stamped("junk", JobKind::Sync, "/j", 40);
    junk.payload = b"{}".to_vec();
    backend.write(&junk).unwrap();

    let (waiting, last_stamp) = queue.claim_rows();
    let ids: Vec<_> = waiting.iter().map(|job| job.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"], "stamp order; the second sync of /r joined the first");
    assert_eq!(last_stamp, (40, 0), "later writes are stamped after what was read");
    let finished: Vec<_> = queue.backend().completed(None).unwrap().into_iter().map(|job| job.id.0).collect();
    assert_eq!(finished, ["dup", "junk"]);
    assert_eq!(queue.backend().pending_count().unwrap(), 0);
}

#[test]
fn a_written_retry_survives_a_failed_claim_and_retires_the_failed_job() {
    let (_dir, clock, mut queue) = open_queue("fail-retry-claim");
    let catch_up = queue.enqueue(JobKind::CatchUp, "/p", None, &[]).unwrap();
    assert_eq!(queue.lease().unwrap().id, catch_up);
    queue.fail_submit_at = Some(queue.submits + 1);
    let retry = queue.fail(&catch_up, &WatchSyncError::LockUnavailable("busy".into())).unwrap().unwrap();
    assert_ne!(retry, catch_up);
    assert!(queue.state().waiting.is_empty(), "the retry has not been claimed");
    let completed: Vec<_> = queue.backend().completed(None).unwrap().into_iter().map(|job| job.id.0).collect();
    assert_eq!(completed, [catch_up], "the failed job's row is finished");
    clock.set(2_000);
    assert_eq!(queue.lease().unwrap().id, retry);
}

#[test]
fn lease_claims_a_written_job_after_its_initial_claim_failed() {
    let (_dir, _, mut queue) = open_queue("lease-unclaimed");
    queue.fail_submit_at = Some(queue.submits + 1);
    assert_eq!(
        queue.enqueue(JobKind::Open, "/unclaimed", None, &[]),
        Err(BuilderQueueError::Kit("injected submit failure".into()))
    );
    let leased = queue.lease().unwrap();
    assert_eq!((leased.kind, leased.root.as_str()), (JobKind::Open, "/unclaimed"));
}

#[test]
fn a_dead_builders_lease_is_taken_once_its_heartbeat_is_older_than_the_3_s_ttl() {
    let dir = TempDir::new("queue-open-stale-lease");
    let foreign = DrainLease::with_ttl(&dir, "ccting-builder", "dead-builder".into(), 15.0);
    assert!(foreign.try_acquire(wall_now_secs() - 3.5));
    let opened = BuilderQueue::open(&dir, TestClock::at(1_000));
    assert!(opened.is_ok(), "a 3.5 s old heartbeat is past the 3 s TTL: {:?}", opened.err());
}
