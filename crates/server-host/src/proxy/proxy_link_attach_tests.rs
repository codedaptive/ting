#![cfg(unix)]
// codechi:test zit

use super::test_out::{local_session, SharedOut};
use super::ProxyLink;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;

#[test]
fn sends_what_waited_relays_replies_and_drops_the_initialize_reply() {
    let out = SharedOut::default();
    let link = ProxyLink::new(local_session(), Box::new(out.clone()));
    link.state.lock().unwrap().init_id = Some(json!(0));
    link.route(json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call"}).to_string());
    let (ours, theirs) = UnixStream::pair().unwrap();
    link.attach(ours, false);
    let mut reader = BufReader::new(theirs.try_clone().unwrap());
    let mut sent = String::new();
    reader.read_line(&mut sent).unwrap();
    assert!(sent.contains("\"id\":4"), "{sent}");
    let mut server = theirs;
    writeln!(
        server,
        "{}",
        json!({"jsonrpc": "2.0", "id": 0, "result": {}})
    )
    .unwrap();
    writeln!(
        server,
        "{}",
        json!({"jsonrpc": "2.0", "id": 4, "result": {"ok": true}})
    )
    .unwrap();
    let got = out.wait_lines(1);
    assert_eq!(
        got,
        ["{\"jsonrpc\":\"2.0\",\"id\":4,\"result\":{\"ok\":true}}"]
    );
    assert!(link.state.lock().unwrap().inflight.is_empty());
    link.close();
}

#[test]
fn a_server_attached_mid_session_is_first_sent_the_clients_initialize() {
    let link = ProxyLink::new(local_session(), Box::new(SharedOut::default()));
    let init = json!({"jsonrpc": "2.0", "id": 0, "method": "initialize"}).to_string();
    link.state.lock().unwrap().init_line = Some(init.clone());
    let (ours, theirs) = UnixStream::pair().unwrap();
    link.attach(ours, true);
    let mut first = String::new();
    BufReader::new(theirs).read_line(&mut first).unwrap();
    assert_eq!(first.trim_end(), init);
}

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
