// codechi:test zut
use super::reply_outcome::reply_outcome;
use super::ControlFailure;
use serde_json::{json, Value};

#[test]
fn zut_reply_outcome_maps_a_reply_to_its_result_or_failure() {
    let failed = |m: &str| Err(ControlFailure::Failed(m.to_string()));
    let rows: [(Value, Result<Value, ControlFailure>); 6] = [
        (json!({"id": "x", "result": {"stdout": "a"}}), Ok(json!({"stdout": "a"}))),
        (json!({"id": "x"}), Ok(Value::Null)),
        (
            json!({"id": "x", "error": {"code": -32602, "message": "m", "data": {"errorName": "notInitialized"}}}),
            Err(ControlFailure::NotInitialized),
        ),
        (
            json!({"id": "x", "error": {"code": -32602, "message": "m", "data": {"errorName": "notInitialized", "notReadInTime": ["lineage"]}}}),
            Err(ControlFailure::NotInitializedWithUnreadLineage),
        ),
        (
            json!({"id": "x", "error": {"code": -32603, "message": "held", "data": {"errorName": "LockUnavailableError"}}}),
            failed("held"),
        ),
        (json!({"id": "x", "error": {"code": -32601, "message": "no such tool"}}), failed("no such tool")),
    ];
    for (reply, expected) in rows {
        assert_eq!(reply_outcome(reply.clone()), expected, "{reply}");
    }
}
