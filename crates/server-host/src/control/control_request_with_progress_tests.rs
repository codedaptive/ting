// codechi:test rit
use super::control_request_with_progress::reply_with_progress;
use ::builder::BuildProgress;
use ::index::IndexPhase;
use serde_json::{json, Value};
use std::io::Cursor;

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
        let answer = reply_with_progress(Cursor::new(input.into_bytes()), &mut output, &request, "init", &mut |p| reports.push(p));
        assert_eq!(answer, expected, "{name}");
        assert_eq!(reports, expected_reports, "{name}");
        let sent: Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(sent, json!({"jsonrpc":"2.0","id":"init","method":"ccting/indexWrite","params":{"op":"init"}}), "{name}");
    }
}
