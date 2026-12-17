// codechi:test zit
use super::builder_test_support::idle_shared;
use super::clean_up_queue::clean_up_queue;

#[test]
fn clean_up_queue_returns_zero_and_invokes_the_queue_seam_once() {
    let (shared, _recorded) = idle_shared("clean-up-queue");
    assert_eq!(shared.lock().queue.clean_ups, 0);

    assert_eq!(clean_up_queue(&shared).unwrap(), 0);

    assert_eq!(shared.lock().queue.clean_ups, 1);
}
