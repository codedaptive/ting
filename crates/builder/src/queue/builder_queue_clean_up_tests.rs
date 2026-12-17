// codechi:test zit
use queuekit::{QueueBackend, HLC};

use super::builder_stream::builder_stream;
use super::kit_job::kit_job;
use super::queue_test_support::{job, open_queue};
use super::{BuilderQueue, JobKind, QueueState};

/// The done ids, the claimed (cur) ids, the count of unclaimed (new) rows, and the queue's own state.
fn snapshot(queue: &BuilderQueue) -> (Vec<String>, Vec<String>, usize, QueueState) {
    let backend = queue.kit.backend();
    let done = backend.completed(None).unwrap().into_iter().map(|j| j.id.0).collect();
    let cur = backend.in_flight().unwrap().into_iter().map(|j| j.id.0).collect();
    let new = backend.pending_count_for_stream(&builder_stream()).unwrap();
    (done, cur, new, queue.state())
}

#[test]
fn clean_up_removes_nothing_and_leaves_new_cur_and_done_rows_as_they_were() {
    let (_dir, _clock, mut queue) = open_queue("clean-up");
    let a = queue.enqueue(JobKind::Sync, "/a", None, &[]).unwrap();
    queue.enqueue(JobKind::Sync, "/b", None, &[]).unwrap();
    queue.enqueue(JobKind::ColdBuild, "/c", None, &[]).unwrap();
    assert_eq!(queue.lease().unwrap().id, a);
    queue.complete(&a).unwrap();
    queue.lease().unwrap();
    let stamp = HLC { physical_time: 9_000, logical_count: 0, node_id: 1 };
    queue.kit.backend().write(&kit_job(&job("unclaimed", JobKind::Sync, "/n"), stamp).unwrap()).unwrap();
    let before = snapshot(&queue);
    assert_eq!(before.0, [a.clone()], "one done row");
    assert_eq!(before.1.len(), 2, "the running and the waiting job are claimed");
    assert_eq!(before.2, 1, "one row not claimed yet");
    assert!(before.3.running.is_some());

    assert_eq!(queue.clean_up(), Ok(0));

    assert_eq!(snapshot(&queue), before, "the stub touches no row");
}

#[test]
fn each_clean_up_call_is_counted() {
    let (_dir, _clock, mut queue) = open_queue("clean-up-count");
    assert_eq!(queue.clean_ups, 0);
    assert_eq!(queue.clean_up(), Ok(0));
    assert_eq!(queue.clean_ups, 1);
    assert_eq!(queue.clean_up(), Ok(0));
    assert_eq!(queue.clean_ups, 2);
}
