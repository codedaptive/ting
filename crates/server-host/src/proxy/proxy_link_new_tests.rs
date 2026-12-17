// codechi:test zit
use super::test_out::{local_session, SharedOut};
use super::{LinkStatus, ProxyLink};

#[test]
fn a_new_link_is_connecting_with_nothing_waiting() {
    let link = ProxyLink::new(local_session(), Box::new(SharedOut::default()));
    let state = link.state.lock().unwrap();
    assert!(matches!(state.status, LinkStatus::Connecting));
    assert!(state.pending.is_empty() && state.inflight.is_empty() && state.init_id.is_none());
}
