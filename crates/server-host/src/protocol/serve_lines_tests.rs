// codechi:test rit
use super::serve_lines;
use super::session_index_write_tests::{builder_session, ProgressBuilder, PROGRESS_LINES};
use super::Session;
use serde_json::{json, Value};
use server_core::anchor::RepoAnchor;
use server_core::protocol::{Tool, ToolCall, ToolRegistry, ToolResult};
use std::io::{Cursor, Write};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, ThreadId};
use std::time::Duration;

struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::new(
            std::io::ErrorKind::BrokenPipe,
            "closed",
        ))
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn answers_each_request_by_id_and_ends_at_eof() {
    let session = Session::new(None, &[], ToolRegistry::new());
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\n{\"jsonrpc\":\"2.0\",\"method\":\"initialized\"}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"prompts/list\"}";
    let mut out = Vec::new();
    serve_lines(&session, Cursor::new(input), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(text.ends_with('\n'));
    let mut ids: Vec<u64> = lines
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).unwrap()["id"].as_u64().unwrap())
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, [1, 2]);
}

#[test]
fn initialize_is_answered_first() {
    let session = Session::new(None, &[], ToolRegistry::new());
    let input = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}
{"jsonrpc":"2.0","id":2,"method":"ping"}"#;
    let mut out = Recorded::default();
    serve_lines(&session, Cursor::new(input), &mut out).unwrap();
    assert_eq!(out.lines.len(), 2);
    assert_eq!(out.lines[0].1["id"], 1);
    assert_eq!(out.lines[1].1["id"], 2);
}

#[derive(Default)]
struct Recorded {
    bytes: Vec<u8>,
    lines: Vec<(ThreadId, Value)>,
    flushed: Option<mpsc::Sender<()>>,
}

impl Write for Recorded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.bytes.write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        assert_eq!(self.bytes.last(), Some(&b'\n'));
        let line = serde_json::from_slice(&self.bytes).unwrap();
        self.lines.push((thread::current().id(), line));
        self.bytes.clear();
        if let Some(signal) = self.flushed.take() {
            signal.send(()).unwrap();
        }
        Ok(())
    }
}

enum Probe {
    Gate(Mutex<mpsc::Receiver<()>>),
    Open(mpsc::Sender<()>),
}

impl Tool for Probe {
    fn name(&self) -> &str {
        match self {
            Self::Gate(_) => "gate",
            Self::Open(_) => "open",
        }
    }

    fn definition(&self) -> Value {
        json!({"name":self.name(), "inputSchema":{"type":"object"}})
    }

    fn call(&self, _: &ToolCall) -> Result<ToolResult, String> {
        let text = match self {
            Self::Open(signal) => {
                signal.send(()).unwrap();
                "opening"
            }
            Self::Gate(signals) => {
                let signals = signals.lock().unwrap();
                if (0..2).all(|_| signals.recv_timeout(Duration::from_secs(30)).is_ok()) {
                    "opened"
                } else {
                    "timed out"
                }
            }
        };
        Ok(ToolResult::text(text.to_owned()))
    }
}

#[test]
fn a_write_error_is_returned() {
    let session = Session::new(None, &[], ToolRegistry::new());
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
    assert!(serve_lines(&session, Cursor::new(input), Closed).is_err());
}

#[test]
fn a_line_that_is_not_utf8_gets_a_parse_error_and_the_session_goes_on() {
    let session = Session::new(None, &[], ToolRegistry::new());
    let mut input = b"{\"jsonrpc\":\"2.0\",\"id\":1,\xff}\r\n".to_vec();
    input.extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"ping\"}\r\n");
    let mut out = Vec::new();
    serve_lines(&session, Cursor::new(input), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let replies: Vec<Value> = text
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(replies.len(), 2, "{text}");
    assert_eq!(replies[0]["error"]["code"], Value::from(-32700));
    assert_eq!(replies[1]["id"], Value::from(2));
}

mod integration {
    use super::*;

    #[test]
    fn zit_later_call_opens_gate_and_replies_first() {
        let (signal, signals) = mpsc::channel();
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(Probe::Gate(Mutex::new(signals))));
        registry.register(Box::new(Probe::Open(signal.clone())));
        let anchor = RepoAnchor {
            root: "/r".into(),
            launch_dir: "/r".into(),
            common_dir: None,
        };
        let session = Session::new(Some(anchor), &[], registry);
        let input = r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"gate","arguments":{"projectPath":"/r"}}}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"open","arguments":{"projectPath":"/r"}}}"#;
        let mut out = Recorded {
            flushed: Some(signal),
            ..Recorded::default()
        };
        serve_lines(&session, Cursor::new(input), &mut out).unwrap();
        assert_eq!(out.lines.len(), 2);
        assert_eq!(out.lines[0].1["id"], 2);
        assert_eq!(out.lines[1].1["id"], 1);
        assert_eq!(out.lines[1].1["result"]["content"][0]["text"], "opened");
    }

    #[test]
    fn zit_each_worker_flushes_its_progress_before_its_own_reply() {
        let session = builder_session(Arc::new(ProgressBuilder));
        let input = r#"{"jsonrpc":"2.0","id":1,"method":"ccting/indexWrite","params":{"root":"/r","op":"init"}}
{"jsonrpc":"2.0","id":2,"method":"ccting/indexWrite","params":{"root":"/r","op":"init"}}"#;
        let mut out = Recorded::default();
        serve_lines(&session, Cursor::new(input), &mut out).unwrap();
        let events: Vec<Value> = PROGRESS_LINES
            .iter()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(out.lines.len(), 2 * (events.len() + 1));
        for id in [1, 2] {
            let (worker, reply) = out.lines.iter().find(|(_, line)| line["id"] == id).unwrap();
            let mut lines = out.lines.iter().filter(|(thread, _)| thread == worker);
            for event in &events {
                assert_eq!(&lines.next().unwrap().1, event);
            }
            assert_eq!(&lines.next().unwrap().1, reply);
            assert!(lines.next().is_none());
        }
    }

    #[test]
    fn zit_each_event_line_is_written_before_the_reply_in_order() {
        let session = builder_session(Arc::new(ProgressBuilder));
        let input = r#"{"jsonrpc":"2.0","id":7,"method":"ccting/indexWrite","params":{"root":"/r","op":"init"}}"#;
        let mut out = Vec::new();
        serve_lines(&session, Cursor::new(input), &mut out).unwrap();
        let lines: Vec<Value> = String::from_utf8(out).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect();
        let reply = serde_json::json!({"jsonrpc":"2.0","id":7,"result":{"routed":true,"result":{"outcome":"alreadyInitialized","root":"/r"}}});
        let mut expected: Vec<Value> = PROGRESS_LINES.iter().map(|l| serde_json::from_str(l).unwrap()).collect();
        expected.push(reply);
        assert_eq!(lines, expected);
    }
}
