// codechi:test zut
use super::WindowRecord;
use serde_json::json;

#[test]
fn record_uses_camel_case_and_omits_absent_error() {
    let record = WindowRecord { started_at: 10, finished_at: 20, steps: vec![], error: None };
    let value = serde_json::to_value(&record).unwrap();
    assert_eq!(value, json!({"startedAt": 10, "finishedAt": 20, "steps": []}));
    let decoded: WindowRecord = serde_json::from_value(value).unwrap();
    assert_eq!(decoded.started_at, 10);
    assert_eq!(decoded.finished_at, 20);
    assert!(decoded.error.is_none());
}

#[test]
fn error_is_serialized_when_present() {
    let record = WindowRecord { started_at: 10, finished_at: 20, steps: vec![], error: Some("failure".into()) };
    assert_eq!(serde_json::to_value(record).unwrap()["error"], "failure");
}
