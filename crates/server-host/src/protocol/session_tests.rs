// codechi:test rit
use super::Session;
use ::server_core::protocol::ToolRegistry;

#[test]
fn a_session_is_sendable_to_the_thread_that_serves_it() {
    fn assert_send<T: Send>(_: &T) {}
    let session = Session::new(None, &[], ToolRegistry::new());
    assert_send(&session);
}
