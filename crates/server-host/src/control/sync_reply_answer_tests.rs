// codechi:test zut
use super::sync_reply_answer::sync_reply_answer;
use super::{ControlFailure, WriteAnswer};
use ::builder::{BuildAnswer, SyncAnswer};
use ::server_core::protocol::QueuedPlace;
use serde_json::json;

const SYNC: &str = r#"{"success":true,"cancelled":false,"filesChecked":4,"added":["a.py"],"modified":["b.py"],
    "removed":[],"unchanged":2,"failed":[],"nodesRemoved":1,"edgesReattached":0,"referencesResurrected":0,
    "extraction":{"success":true,"cancelled":false,"filesDiscovered":2,"filesIndexed":2,"filesUnsupported":0,
    "filesSkipped":0,"filesErrored":0,"nodesCreated":7,"edgesCreated":3,"referencesStored":5,"errors":[],
    "resolutionError":null,"totalMs":12.5,"warnings":[]},"warnings":["owner warning"],"notRead":[]}"#;

fn answer() -> SyncAnswer {
    SyncAnswer {
        success: true, cancelled: false, files_checked: 4, added: vec!["a.py".into()], modified: vec!["b.py".into()],
        removed: vec![], unchanged: 2, failed: vec![], nodes_removed: 1, edges_reattached: 0,
        references_resurrected: 0,
        extraction: BuildAnswer {
            success: true, cancelled: false, files_discovered: 2, files_indexed: 2, files_unsupported: 0,
            files_skipped: 0, files_errored: 0, nodes_created: 7, edges_created: 3, references_stored: 5,
            errors: vec![], resolution_error: None, total_ms: 12.5, warnings: vec![],
        },
        warnings: vec!["owner warning".into()],
        not_read: vec![],
    }
}

#[test]
fn a_sync_result_is_the_routed_answer_or_the_failure_to_print() {
    let sync: serde_json::Value = serde_json::from_str(SYNC).unwrap();
    let failed = |message: &str| Err(ControlFailure::Failed(message.to_string()));
    let rows = [
        ("routed with sync", json!({"routed": true, "result": {"filesChanged": 2, "sync": sync}}),
            Ok(WriteAnswer::Done(answer()))),
        ("building", json!({"routed": true, "result": {"building": true}}),
            Ok(WriteAnswer::Building(None))),
        ("queued", json!({"routed": true, "result": {"building": true, "queuePlace": 2}}),
            Ok(WriteAnswer::Building(Some(QueuedPlace { jobs_ahead: 2, cold_builds_ahead: 0 })))),
        ("cold build queued", json!({"routed": true, "result": {"building": true, "queuePlace": 2, "coldBuildsAhead": 3}}),
            Ok(WriteAnswer::Building(Some(QueuedPlace { jobs_ahead: 2, cold_builds_ahead: 3 })))),
        ("past the lineage ceiling", json!({"lineageGuidance": "/r has 9 lineage levels"}),
            Ok(WriteAnswer::Guidance("/r has 9 lineage levels".to_string()))),
        ("not routed", json!({"routed": false, "reason": "no builder"}), failed("no builder")),
        ("routed without sync", json!({"routed": true, "result": {"filesChanged": 0}}),
            failed("the Ting server's sync reply is not a sync answer")),
        ("malformed sync", json!({"routed": true, "result": {"filesChanged": 1, "sync": {"success": true}}}),
            failed("the Ting server's sync reply is not a sync answer")),
    ];
    for (name, result, expected) in rows {
        assert_eq!(sync_reply_answer(result), expected, "{name}");
    }
}
