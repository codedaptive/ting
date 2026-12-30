use super::{serve_lines_with_drain, Session};
use ccsrv_daemon::Drain;
use serde_json::{json, Value};
use server_core::protocol::ToolRegistry;
use std::io::{self, Write};
use std::time::Duration;

#[derive(Default)]
struct Reply {
    drain: Drain,
    bytes: Vec<u8>,
    at_flush: Vec<usize>,
}

impl Write for Reply {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        assert_eq!(self.drain.in_flight(), 1);
        self.bytes.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.at_flush.push(self.drain.in_flight());
        Ok(())
    }
}

#[test]
fn worker_keeps_request_in_flight_through_the_final_reply_flush() {
    let session = Session::new(None, &[], ToolRegistry::new());
    let input = br#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#;
    let mut reply = Reply::default();
    let drain = reply.drain.clone();
    serve_lines_with_drain(&session, &input[..], &mut reply, drain.clone()).unwrap();
    assert_eq!(reply.at_flush, [1]);
    assert_eq!(reply.bytes.last(), Some(&b'\n'));
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&reply.bytes).unwrap()["id"], 7);
    assert_eq!(drain.in_flight(), 0);
}

#[test]
fn stopped_drain_refuses_a_late_request_by_id_and_says_nothing_to_a_late_notification() {
    let rows = [
        (r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#, Some(json!(7))),
        (r#"{"jsonrpc":"2.0","id":"late","method":"tools/list"}"#, Some(json!("late"))),
        (r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#, None),
    ];
    for (line, id) in rows {
        let session = Session::new(None, &[], ToolRegistry::new());
        let drain = Drain::default();
        drain.stop(Duration::ZERO, Duration::ZERO);
        let mut output = Vec::new();
        serve_lines_with_drain(&session, format!("{line}\n").as_bytes(), &mut output, drain).unwrap();
        let answered: Vec<_> = String::from_utf8(output)
            .unwrap()
            .lines()
            .map(|reply| serde_json::from_str::<Value>(reply).unwrap())
            .map(|reply| (reply["jsonrpc"].clone(), reply["id"].clone(), reply["error"]["code"].clone()))
            .collect();
        let expected: Vec<_> = id.into_iter().map(|id| (json!("2.0"), id, json!(-32000))).collect();
        assert_eq!(answered, expected, "{line}");
    }
}
