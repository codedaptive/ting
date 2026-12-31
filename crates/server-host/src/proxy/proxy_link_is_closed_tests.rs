// codechi:test zit
use super::test_out::{local_session, SharedOut};
use super::ProxyLink;

#[test]
fn closed_once_the_client_has_gone() {
    let link = ProxyLink::new(local_session(), Box::new(SharedOut::default()));
    assert!(!link.is_closed());
    link.close();
    assert!(link.is_closed());
}
