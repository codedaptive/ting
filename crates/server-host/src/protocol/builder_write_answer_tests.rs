// codechi:test rit
use super::builder_write_answer::builder_write_answer;
use ::server_core::protocol::ErrorCode;
use ::watch_sync::WatchSyncError;
use serde_json::{json, Value};

type Reply = Result<Value, (ErrorCode, String, Option<&'static str>)>;

#[test]
fn each_builder_outcome_becomes_its_reply() {
    let unexpected: fn() -> Option<u32> = || panic!("unexpected queue lookup");
    let rows: [(&str, Option<Result<Value, WatchSyncError>>, fn() -> Option<u32>, Reply); 6] = [
        ("not running", None, unexpected, Ok(json!({"routed":false,"reason":"the index builder is not running"}))),
        ("answered", Some(Ok(json!({"removed":true}))), unexpected, Ok(json!({"routed":true,"result":{"removed":true}}))),
        (
            "lock unavailable",
            Some(Err(WatchSyncError::LockUnavailable("held".into()))),
            unexpected,
            Err((ErrorCode::InternalError, "held".to_string(), Some("LockUnavailableError"))),
        ),
        (
            "failed",
            Some(Err(WatchSyncError::Failed("boom".into()))),
            unexpected,
            Err((ErrorCode::InternalError, "boom".to_string(), Some("Error"))),
        ),
        (
            "not held",
            Some(Err(WatchSyncError::NotHeld("x".into()))),
            || None,
            Ok(json!({"routed":false,"reason":"x"})),
        ),
        (
            "not held, queued",
            Some(Err(WatchSyncError::NotHeld("x".into()))),
            || Some(3),
            Ok(json!({"routed":true,"result":{"building":true,"queuePlace":3}})),
        ),
    ];
    for (case, outcome, queue_place, expected) in rows {
        assert_eq!(builder_write_answer(outcome, &queue_place), expected, "{case}");
    }
}
