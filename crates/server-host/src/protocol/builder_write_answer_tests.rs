// codechi:test rit
use super::builder_write_answer::builder_write_answer;
use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

type Reply = Result<Value, (ErrorCode, String, Option<&'static str>)>;

#[test]
fn each_builder_outcome_becomes_its_reply() {
    let rows: [(&str, Option<Result<Value, WatchSyncError>>, Reply); 5] = [
        ("not running", None, Ok(json!({"routed":false,"reason":"the index builder is not running"}))),
        ("answered", Some(Ok(json!({"removed":true}))), Ok(json!({"routed":true,"result":{"removed":true}}))),
        (
            "lock unavailable",
            Some(Err(WatchSyncError::LockUnavailable("held".into()))),
            Err((ErrorCode::InternalError, "held".to_string(), Some("LockUnavailableError"))),
        ),
        (
            "failed",
            Some(Err(WatchSyncError::Failed("boom".into()))),
            Err((ErrorCode::InternalError, "boom".to_string(), Some("Error"))),
        ),
        (
            "not held",
            Some(Err(WatchSyncError::NotHeld("x".into()))),
            Ok(json!({"routed":false,"reason":"the index builder does not hold the root"})),
        ),
    ];
    for (case, outcome, expected) in rows {
        assert_eq!(builder_write_answer(outcome), expected, "{case}");
    }
}
