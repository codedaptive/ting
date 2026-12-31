// codechi:test zut
use super::Engine;

#[test]
fn an_engine_is_shareable_between_session_threads() {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<Engine>();
}
