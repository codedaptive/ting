// codechi:test zut
use super::Daemon;

#[test]
fn a_running_server_is_shareable_with_the_thread_that_stops_it() {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<Daemon>();
}
