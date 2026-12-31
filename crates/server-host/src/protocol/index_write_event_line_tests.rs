// codechi:test zut
use super::index_write_event_line::index_write_event_line;
use ::builder::BuildProgress;
use serde_json::Value;

#[test]
fn a_report_is_the_index_write_event_notification_line() {
    let rows = [
        (
            "scanning with a file",
            r#"{"phase":"scanning","current":1,"total":0,"currentFile":"a.py"}"#,
            r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"scanning","current":1,"total":0,"currentFile":"a.py"}}}}"#,
        ),
        (
            "parsing without a file",
            r#"{"phase":"parsing","current":3,"total":9}"#,
            r#"{"jsonrpc":"2.0","method":"ccting/indexWriteEvent","params":{"event":{"kind":"progress","progress":{"phase":"parsing","current":3,"total":9}}}}"#,
        ),
    ];
    for (case, report, expected) in rows {
        let report: BuildProgress = serde_json::from_str(report).unwrap();
        let line = index_write_event_line(&report);
        assert!(!line.contains('\n'), "{case}");
        let line: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(line, serde_json::from_str::<Value>(expected).unwrap(), "{case}");
    }
}
