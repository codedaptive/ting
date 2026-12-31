// codechi:test zut
use super::ProxyLink;

#[test]
fn a_link_is_shared_by_the_client_loop_and_the_server_reader() {
    fn assert_shared<T: Send + Sync>() {}
    assert_shared::<ProxyLink>();
}
