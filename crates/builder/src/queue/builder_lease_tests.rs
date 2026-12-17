// codechi:test zut
use super::builder_lease::BuilderLease;

#[test]
fn the_lease_can_move_with_the_queue_to_its_worker() {
    fn assert_send<T: Send>() {}
    assert_send::<BuilderLease>();
}
