use super::control_request_with_progress::reply_with_progress;
use ::builder::BuildProgress;
use ::index::IndexPhase;
use serde_json::{json, Value};
use std::io::{self, Write};
use std::sync::mpsc;
use std::time::Duration;

fn report(phase: IndexPhase, current: usize, total: usize, current_file: Option<&str>) -> BuildProgress {
    BuildProgress { phase, current, total, current_file: current_file.map(str::to_string) }
}

#[test]
fn zut_reply_with_progress_hands_over_each_progress_report_in_order_and_returns_the_reply() {
    let scanning = r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"scanning","current":1,"total":0,"currentFile":"a.py"}}}}"#;
    let parsing = r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"parsing","current":2,"total":5}}}}"#;
    let other_kind = r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"done"}}}"#;
    let unreadable = r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"waiting","current":1,"total":0}}}}"#;
    let other_method = r#"{"jsonrpc":"2.0","method":"ccting/other","params":{"event":{"kind":"progress","progress":{"phase":"linking","current":1,"total":1}}}}"#;
    let other_id = r#"{"jsonrpc":"2.0","id":"sync","result":{}}"#;
    let reply = r#"{"jsonrpc":"2.0","id":"init","result":{"routed":true}}"#;
    let reply_value = json!({"jsonrpc":"2.0","id":"init","result":{"routed":true}});
    let both = vec![
        report(IndexPhase::Scanning, 1, 0, Some("a.py")),
        report(IndexPhase::Parsing, 2, 5, None),
    ];
    let rows: [(&str, String, Option<Value>, Vec<BuildProgress>); 4] = [
        ("two reports then the reply", format!("{scanning}\n{parsing}\n{reply}\n"), Some(reply_value.clone()), both.clone()),
        (
            "other events, unreadable reports, other methods and ids skipped",
            format!("{other_kind}\n{scanning}\n{unreadable}\n{other_method}\n{other_id}\n{parsing}\n{reply}\n"),
            Some(reply_value),
            both,
        ),
        ("connection ends before the reply", format!("{scanning}\n{other_id}\n"), None, vec![report(IndexPhase::Scanning, 1, 0, Some("a.py"))]),
        ("not JSON before the reply", format!("not json\n{reply}\n"), None, vec![]),
    ];
    let request = json!({"jsonrpc":"2.0","id":"init","method":"ccting/indexWrite","params":{"op":"init"}});
    for (name, input, expected, expected_reports) in rows {
        let mut reports = Vec::new();
        let mut output = Vec::new();
        let (send, lines) = mpsc::channel();
        for line in input.lines() {
            send.send(line.to_owned()).unwrap();
        }
        drop(send);
        let answer = reply_with_progress(lines, &mut output, &request, "init", &mut |p| reports.push(p), Duration::from_secs(10));
        let expected = expected.ok_or_else(|| "the Ting server closed the connection before answering".to_owned());
        assert_eq!(answer, expected, "{name}");
        assert_eq!(reports, expected_reports, "{name}");
        let sent: Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(sent, json!({"jsonrpc":"2.0","id":"init","method":"ccting/indexWrite","params":{"op":"init"}}), "{name}");
    }
}

struct Server {
    send: mpsc::Sender<String>,
    pending: Vec<u8>,
    messages: Vec<Value>,
    responds: bool,
}

impl Write for Server {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.pending.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let message: Value = serde_json::from_slice(&self.pending).unwrap();
        self.pending.clear();
        if self.responds && message["method"] == "ping" {
            self.send.send(json!({"jsonrpc":"2.0", "id":message["id"], "result":{}}).to_string()).unwrap();
            if message["id"] == "ccting-ping-2" {
                self.send.send(r#"{"jsonrpc":"2.0","id":"init","result":{"done":true}}"#.into()).unwrap();
            }
        }
        self.messages.push(message);
        Ok(())
    }
}

mod integration {
    use super::*;

    #[test]
    fn zut_reply_with_progress_waits_only_while_the_server_answers() {
        let request = json!({"jsonrpc":"2.0","id":"init","method":"ccting/indexWrite"});
        let rows = [
            (true, Ok(json!({"jsonrpc":"2.0","id":"init","result":{"done":true}}))),
            (false, Err("the Ting server stopped answering pings for 5ms".to_owned())),
        ];
        for (responds, expected) in rows {
            let (send, lines) = mpsc::channel();
            let mut server = Server { send, pending: Vec::new(), messages: Vec::new(), responds };
            let result = reply_with_progress(lines, &mut server, &request, "init", &mut |_| {}, Duration::from_millis(5));
            assert_eq!(result, expected, "responds={responds}");
            assert_eq!(server.messages[1], json!({"jsonrpc":"2.0","id":"ccting-ping-1","method":"ping"}));
            if responds {
                assert_eq!(server.messages[2], json!({"jsonrpc":"2.0","id":"ccting-ping-2","method":"ping"}));
            } else {
                assert_eq!(server.messages.len(), 2);
            }
        }
    }
}
