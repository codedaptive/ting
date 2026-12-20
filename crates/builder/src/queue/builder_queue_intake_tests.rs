// codechi:test zit
use queuekit::{QueueBackend, HLC};

use super::kit_job::kit_job;
use super::queue_test_support::{job, open_queue};
use super::{BuilderQueue, JobKind};

#[test]
fn intake_after_restart_keeps_the_asked_job_ahead_until_it_starts() {
    let (dir, clock, mut queue) = open_queue("intake-asked");
    let older = queue.enqueue(JobKind::Sync, "/older", None, &[]).unwrap();
    let newer = queue.enqueue(JobKind::Sync, "/newer", None, &[]).unwrap();
    queue.ask("/newer", None);
    queue.stop_asking("/newer", None);
    drop(queue);

    let mut reopened = BuilderQueue::open(&dir, clock.clone()).unwrap();
    assert_eq!(reopened.lease_next().unwrap().id, newer);
    drop(reopened);

    let mut reclaimed = BuilderQueue::open(&dir, clock).unwrap();
    assert_eq!(reclaimed.lease_next().unwrap().id, older);
}

#[test]
fn claims_rows_in_stamp_order_coalescing_syncs_and_finishing_unreadable_rows() {
    let (_dir, _clock, mut queue) = open_queue("intake");
    let stamp = |n| HLC { physical_time: n, logical_count: 0, node_id: 1 };
    let backend = queue.kit.backend();
    backend.write(&kit_job(&job("b", JobKind::Sync, "/r"), stamp(20)).unwrap()).unwrap();
    backend.write(&kit_job(&job("a", JobKind::ColdBuild, "/c"), stamp(10)).unwrap()).unwrap();
    backend.write(&kit_job(&job("dup", JobKind::Sync, "/r"), stamp(30)).unwrap()).unwrap();
    let mut junk = kit_job(&job("junk", JobKind::Sync, "/j"), stamp(40)).unwrap();
    junk.payload = b"{}".to_vec();
    backend.write(&junk).unwrap();

    queue.intake().unwrap();

    let ids: Vec<&str> = queue.waiting.iter().map(|job| job.id.as_str()).collect();
    assert_eq!(ids, ["a", "b"], "stamp order; the second sync of /r joined the first");
    let finished: Vec<String> = queue.kit.backend().completed(None).unwrap().into_iter().map(|j| j.id.0).collect();
    assert_eq!(finished, ["dup", "junk"]);
    assert_eq!(queue.last_stamp, (40, 0), "later writes are stamped after what was read");
    assert_eq!(queue.kit.backend().pending_count().unwrap(), 0);
}
