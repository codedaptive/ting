// codechi:test zut
use super::daemon_housekeeping::DaemonHousekeeping;

#[test]
fn zut_the_housekeeping_is_shareable_with_the_thread_that_stops_the_server() {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<DaemonHousekeeping>();
}
