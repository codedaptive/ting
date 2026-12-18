// codechi:test zit
use crate::LayeredStore;

#[test]
fn layered_store_is_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<LayeredStore>();
}
