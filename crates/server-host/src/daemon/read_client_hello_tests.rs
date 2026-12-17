#![cfg(unix)]
// codechi:test zut

use super::read_client_hello;
use std::io::{BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

fn pair() -> (UnixStream, BufReader<UnixStream>) {
    let (client, server) = UnixStream::pair().unwrap();
    (client, BufReader::new(server))
}

#[test]
fn a_hello_is_consumed_and_what_follows_it_stays_for_the_session() {
    let (mut client, mut reader) = pair();
    client
        .write_all(b"{\"ccting_client\":1,\"pid\":3}\n{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .unwrap();
    let (peers, back) = read_client_hello(&mut reader, Duration::from_secs(3));
    assert_eq!(peers.unwrap().pid, 3);
    assert!(back.is_empty());
    let mut rest = String::new();
    drop(client);
    reader.read_to_string(&mut rest).unwrap();
    assert_eq!(rest, "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n");
}

#[test]
fn a_first_line_that_is_not_a_hello_is_handed_back_whole() {
    let (mut client, mut reader) = pair();
    client
        .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
        .unwrap();
    let (peers, back) = read_client_hello(&mut reader, Duration::from_secs(3));
    assert_eq!(peers, None);
    assert_eq!(
        back,
        b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n"
    );
}

#[test]
fn a_silent_client_times_out_with_its_partial_bytes_kept() {
    let (mut client, mut reader) = pair();
    client.write_all(b"{\"jsonrpc\"").unwrap();
    let (peers, back) = read_client_hello(&mut reader, Duration::from_millis(50));
    assert_eq!(peers, None);
    assert_eq!(back, b"{\"jsonrpc\"");
    drop(client);
    let (peers, back) = read_client_hello(&mut reader, Duration::from_millis(50));
    assert_eq!((peers, back), (None, Vec::new()));
}
