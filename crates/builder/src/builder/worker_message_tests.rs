// codechi:test zut
use super::worker_outcome_tests::failed;
use super::{BuildProgress, WorkerMessage};
use ::index::IndexPhase;

#[test]
fn message_lines() {
    let progress = BuildProgress { phase: IndexPhase::Parsing, current: 1, total: 2, current_file: None };
    let rows = [
        (WorkerMessage::Progress { progress }, r#"{"type":"progress","progress":{"phase":"parsing","current":1,"total":2}}"#),
        (WorkerMessage::Reserve { estimate: 9, available: 7 }, r#"{"type":"reserve","estimate":9,"available":7}"#),
        (WorkerMessage::Release, r#"{"type":"release"}"#),
        (WorkerMessage::Done { outcome: failed() }, r#"{"type":"done","outcome":{"type":"failed","message":"busy","warnings":["retry"]}}"#),
    ];
    for (message, line) in rows {
        assert_eq!(serde_json::to_string(&message).unwrap(), line);
        assert_eq!(serde_json::from_str::<WorkerMessage>(line).unwrap(), message);
    }
    assert!(serde_json::from_str::<WorkerMessage>(r#"{"type":"unknown"}"#).is_err());
}
