// codechi:test zit
use super::queue_test_support::open_queue;
use super::JobKind;
use queuekit::QueueBackend;

#[test]
fn cancellation_retires_only_the_selected_row() {
    let (_dir, _clock, mut queue) = open_queue("cancel-waiting");
    let id = queue.enqueue(JobKind::Seed, "/a", None, &[]).unwrap();
    let other = queue.enqueue(JobKind::Sync, "/a", Some("other"), &[]).unwrap();
    queue.cancel_waiting(&id).unwrap();
    assert_eq!(queue.kit.backend().completed(None).unwrap()[0].id.0, id);
    assert_eq!(queue.lease_next().unwrap().id, other);
}
