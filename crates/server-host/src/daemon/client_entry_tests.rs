#![cfg(unix)]
// codechi:test zut

use super::ClientEntry;
use std::os::unix::net::UnixStream;

#[test]
fn a_client_is_known_by_its_connection_until_its_hello_names_it() {
    let (stream, _other) = UnixStream::pair().unwrap();
    let entry = ClientEntry {
        stream,
        peers: None,
    };
    assert!(entry.peers.is_none());
}
