// codechi:test zit
use super::test_out::{local_session, SharedOut};
use super::ProxyLink;

#[test]
fn returns_while_the_link_is_free() {
    let link = ProxyLink::new(local_session(), Box::new(SharedOut::default()));
    link.heartbeat();
    link.heartbeat();
}
