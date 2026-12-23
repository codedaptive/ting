// codechi:test zut
use super::WorkerJob;

pub(super) fn job() -> WorkerJob {
    WorkerJob::ColdBuild {
        id: "j".into(),
        root: "repo".into(),
        folder: Some("data".into()),
        db_path: "db".into(),
        busy_timeout_ms: 30000,
    }
}

#[test]
fn cold_build_line() {
    let line = r#"{"kind":"coldBuild","id":"j","root":"repo","folder":"data","dbPath":"db","busyTimeoutMs":30000}"#;
    assert_eq!(serde_json::to_string(&job()).unwrap(), line);
    assert_eq!(serde_json::from_str::<WorkerJob>(line).unwrap(), job());
    assert!(serde_json::from_str::<WorkerJob>(r#"{"kind":"unknown"}"#).is_err());
}
