// codechi:test rit
use super::serve_lines;
use super::session_index_write_tests::{builder_session, ProgressBuilder, PROGRESS_LINES};
use super::Session;
use std::sync::Arc;
use ::server_core::protocol::ToolRegistry;
use serde_json::Value;
use std::io::{Cursor, Write};

/// A writer whose every write fails, standing for a closed stdout.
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
fn answers_each_request_line_in_order_and_ends_at_eof() {
    let session = Session::new(None, &[], ToolRegistry::new());
    let input = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n\n{\"jsonrpc\":\"2.0\",\"method\":\"initialized\"}\n{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"prompts/list\"}";
    let mut out = Vec::new();
    serve_lines(&session, Cursor::new(input), &mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    assert!(text.ends_with('\n'));
    let ids: Vec<Value> = lines
        .iter()
        .map(|l| serde_json::from_str::<Value>(l).unwrap()["id"].clone())
        .collect();
    assert_eq!(ids, vec![Value::from(1), Value::from(2)]);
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
