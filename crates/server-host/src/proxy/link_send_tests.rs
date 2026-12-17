#![cfg(unix)]
// codechi:test zit

use super::{link_send, LinkState, LinkStatus};
use serde_json::json;
use std::os::unix::net::UnixStream;
use std::sync::mpsc::channel;

#[test]
fn queues_the_line_and_remembers_requests_but_not_initialize_or_notifications() {
    let (ours, _theirs) = UnixStream::pair().unwrap();
    let (to_server, queued) = channel();
    let mut state = LinkState {
        init_line: None,
        offline: std::sync::mpsc::channel().0,
        why: String::new(),
        closed: false,
        status: LinkStatus::Ready(ours, to_server),
        pending: vec![],
        init_id: None,
        inflight: vec![],
    };
    for message in [
        json!({"jsonrpc": "2.0", "id": 0, "method": "initialize"}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 5, "method": "tools/call"}),
    ] {
        link_send(&mut state, message.to_string());
    }
    assert_eq!(state.inflight.len(), 1);
    assert_eq!(state.inflight[0].0, json!(5));
    let sent: Vec<String> = queued.try_iter().collect();
    assert_eq!(sent.len(), 3);
    assert!(sent[0].contains("initialize"), "{sent:?}");
}
