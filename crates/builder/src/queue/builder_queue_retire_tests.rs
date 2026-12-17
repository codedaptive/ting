// codechi:test zit
use queuekit::{ObservationStatus, QueueBackend};

use super::queue_test_support::open_queue;
use super::{BuilderQueueError, JobKind};

#[test]
fn finishes_a_claimed_row_once() {
    let (_dir, _clock, mut queue) = open_queue("retire");
    let id = queue.enqueue(JobKind::Seed, "/r", None, &[]).unwrap();
    queue.retire(&id, ObservationStatus::DoneWithConcerns).unwrap();
    assert!(queue.kit.backend().in_flight().unwrap().is_empty());
    assert_eq!(queue.kit.backend().completed(None).unwrap().len(), 1);
    let again = queue.retire(&id, ObservationStatus::Done);
    assert!(matches!(again, Err(BuilderQueueError::Kit(message)) if message.contains("JobNotFound")));
}
