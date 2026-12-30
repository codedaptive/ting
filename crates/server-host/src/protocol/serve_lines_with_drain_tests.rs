use super::{serve_lines_with_drain, Session};
use ccsrv_daemon::Drain;
use server_core::protocol::ToolRegistry;
use std::io::{self, Write};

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
