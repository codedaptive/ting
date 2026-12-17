// codechi:test zut
use super::Accepting;

#[test]
fn the_accept_state_moves_to_the_accept_thread() {
    fn assert_send<T: Send>() {}
    assert_send::<Accepting>();
}
