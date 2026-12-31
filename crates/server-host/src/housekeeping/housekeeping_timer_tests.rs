// codechi:test zut
use super::HousekeepingTimer;

#[test]
fn zut_a_timer_is_shareable_with_the_thread_that_stops_it() {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<HousekeepingTimer>();
}
