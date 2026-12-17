#![cfg(unix)]
// codechi:test zit

use super::test_out::{local_session, SharedOut};
use super::{LinkStatus, ProxyLink};
use std::io::Read;
use std::os::unix::net::UnixStream;

#[test]
fn closes_the_server_connection_and_re_serves_nothing() {
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    let (ours, mut theirs) = UnixStream::pair().unwrap();
    link.attach(ours, false);
    link.close();
    let mut rest = Vec::new();
    theirs.read_to_end(&mut rest).unwrap();
    assert!(rest.is_empty());
    assert!(matches!(
        link.state.lock().unwrap().status,
        LinkStatus::Failed
    ));
    assert!(out.lines().is_empty());
}
