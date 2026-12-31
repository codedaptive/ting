// codechi:test zit
use queuekit::{ObservationStatus, QueueBackend};

use super::queue_test_support::open_queue;
use super::{BuilderQueueError, JobKind};

#[test]
fn retirement_continues_after_a_missing_joined_row() {
    let (_dir, _, mut queue) = open_queue("retire-joined");
    let id = queue.enqueue(JobKind::WatchSync, "/r", None, &["a.rs".into()]).unwrap();
    queue.enqueue(JobKind::WatchSync, "/r", None, &["b.rs".into()]).unwrap();
    queue.joined.get_mut(&id).unwrap().insert(0, "missing".into());
    let result = queue.retire(&id, ObservationStatus::Blocked);
    assert!(matches!(result, Err(BuilderQueueError::Kit(message)) if message.contains("JobNotFound")));
    assert!(queue.kit.backend().in_flight().unwrap().is_empty());
    assert_eq!(queue.kit.backend().completed(None).unwrap().len(), 2);
}

#[test]
fn finishes_a_claimed_row_once() {
    let (_dir, _clock, mut queue) = open_queue("retire");
    let id = queue.enqueue(JobKind::ColdBuild, "/r", None, &[]).unwrap();
    queue.retire(&id, ObservationStatus::DoneWithConcerns).unwrap();
    assert!(queue.kit.backend().in_flight().unwrap().is_empty());
    assert_eq!(queue.kit.backend().completed(None).unwrap().len(), 1);
    let again = queue.retire(&id, ObservationStatus::Done);
    assert!(matches!(again, Err(BuilderQueueError::Kit(message)) if message.contains("JobNotFound")));
}
