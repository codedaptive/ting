#![cfg(unix)]
// codechi:test zut

use super::read_server_hello;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

#[test]
fn reads_the_hello_line_and_leaves_what_follows() {
    let (mut server, mut client) = UnixStream::pair().unwrap();
    server
        .write_all(b"{\"ccting\":\"1.0\",\"pid\":4,\"socketPath\":\"/s\",\"protocol\":1}\nnext")
        .unwrap();
    drop(server);
    let hello = read_server_hello(&mut client, Duration::from_secs(3)).unwrap();
    assert_eq!((hello.ccting.as_str(), hello.pid), ("1.0", 4));
    let mut rest = String::new();
    client.read_to_string(&mut rest).unwrap();
    assert_eq!(rest, "next");
}

#[test]
fn silence_a_close_or_a_line_that_is_no_hello_is_none() {
    let (_server, mut client) = UnixStream::pair().unwrap();
    assert!(read_server_hello(&mut client, Duration::from_millis(30)).is_none());
    let (mut server, mut client) = UnixStream::pair().unwrap();
    server.write_all(b"{\"pid\":4}\n").unwrap();
    assert!(read_server_hello(&mut client, Duration::from_secs(3)).is_none());
    let (server, mut client) = UnixStream::pair().unwrap();
    drop(server);
    assert!(read_server_hello(&mut client, Duration::from_secs(3)).is_none());
}
