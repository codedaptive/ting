// codechi:test rit
use super::sync_answer::sync_answer;
use ::builder::{BuildAnswer, SyncAnswer};
use ::server_core::protocol::{ErrorCode, QueuePlace};
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

/// A sync that added two files, modified one and removed one; its other counts differ so a wrong sum shows.
fn synced() -> SyncAnswer {
    SyncAnswer {
        success: true,
        cancelled: false,
        files_checked: 9,
        added: vec!["src/a.rs".into(), "src/b.rs".into()],
        modified: vec!["src/c.rs".into()],
        removed: vec!["src/d.rs".into()],
        unchanged: 5,
        failed: vec!["src/e.rs".into()],
        nodes_removed: 3,
        edges_reattached: 2,
        references_resurrected: 1,
        extraction: BuildAnswer {
            success: true,
            cancelled: false,
            files_discovered: 3,
            files_indexed: 3,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 7,
            edges_created: 6,
            references_stored: 4,
            errors: vec![],
            resolution_error: None,
            total_ms: 12.5,
            warnings: vec![],
        },
        warnings: vec!["w".into()],
    }
}

#[test]
fn zut_sync_answer_replies_for_each_builder_outcome() {
    let synced_json = json!({
        "success": true, "cancelled": false, "filesChecked": 9,
        "added": ["src/a.rs", "src/b.rs"], "modified": ["src/c.rs"], "removed": ["src/d.rs"],
        "unchanged": 5, "failed": ["src/e.rs"], "nodesRemoved": 3, "edgesReattached": 2, "referencesResurrected": 1,
        "extraction": {
            "success": true, "cancelled": false, "filesDiscovered": 3, "filesIndexed": 3, "filesUnsupported": 0,
            "filesSkipped": 0, "filesErrored": 0, "nodesCreated": 7, "edgesCreated": 6, "referencesStored": 4,
            "errors": [], "resolutionError": null, "totalMs": 12.5, "warnings": []
        },
        "warnings": ["w"]
    });
    let rows: [(&str, Option<Result<Option<SyncAnswer>, WatchSyncError>>, Option<QueuePlace>, Result<Value, (ErrorCode, String, Option<&str>)>); 9] = [
        ("no builder", None, None, Ok(json!({"routed": false, "reason": "the index builder is not running"}))),
        ("a sync", Some(Ok(Some(synced()))), None, Ok(json!({"routed": true, "result": {"filesChanged": 4, "sync": synced_json}}))),
        ("a root another process owns", Some(Ok(None)), None, Err((ErrorCode::InternalError, "held by PID 7".into(), Some("LockUnavailableError")))),
        ("not held, absent", Some(Err(WatchSyncError::NotHeld("root is absent".into()))), None, Ok(json!({"routed":false,"reason":"root is absent"}))),
        ("not held, other writer", Some(Err(WatchSyncError::NotHeld("held by another writer".into()))), None, Ok(json!({"routed":false,"reason":"held by another writer"}))),
        ("not held, queued", Some(Err(WatchSyncError::NotHeld("root is absent".into()))), Some(QueuePlace::Queued { jobs_ahead: 1, cold_builds_ahead: 0 }), Ok(json!({"routed":true,"result":{"building":true,"queuePlace":1}}))),
        ("not held, running", Some(Err(WatchSyncError::NotHeld("root is absent".into()))), Some(QueuePlace::Running), Ok(json!({"routed":true,"result":{"building":true}}))),
        ("a held lock", Some(Err(WatchSyncError::LockUnavailable("held".into()))), None, Err((ErrorCode::InternalError, "held".into(), Some("LockUnavailableError")))),
        ("a failure", Some(Err(WatchSyncError::Failed("boom".into()))), None, Err((ErrorCode::InternalError, "boom".into(), Some("Error")))),
    ];
    for (case, outcome, place, expected) in rows {
        assert_eq!(sync_answer(outcome, &|| "held by PID 7".to_string(), &|| place.clone()), expected, "{case}");
    }
}
