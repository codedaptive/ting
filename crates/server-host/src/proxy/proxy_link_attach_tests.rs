// codechi:test zit
#![cfg(unix)]

use super::test_out::{local_session, SharedOut};
use super::ProxyLink;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;

#[test]
fn a_closed_proxy_attaches_nothing() {
    let link = ProxyLink::new(local_session(), Box::new(SharedOut::default()));
    link.close();
    let (ours, theirs) = UnixStream::pair().unwrap();
    link.attach(ours, false);
    let mut rest = String::new();
    BufReader::new(theirs).read_line(&mut rest).unwrap();
    assert_eq!(rest, "");
    assert!(link.is_closed());
}
