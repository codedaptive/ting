// codechi:test zit
use super::routed_write_result::routed_write_result;
use super::ControlFailure;
use serde_json::json;

#[test]
fn a_routed_write_result_is_the_builders_answer_or_the_failure_to_print() {
    let failed = |message: &str| Err(ControlFailure::Failed(message.to_string()));
    let rows = [
        ("routed with a result", json!({"routed": true, "result": {"removed": true}}), Ok(json!({"removed": true}))),
        ("not routed", json!({"routed": false, "reason": "no builder"}), failed("no builder")),
        ("not routed without a reason", json!({"routed": false}), failed("")),
        ("routed without a result", json!({"routed": true}), failed("the Ting server's uninit reply is not routed")),
        ("result without routed", json!({"result": {"removed": true}}),
            failed("the Ting server's uninit reply is not routed")),
        ("not an object", json!("done"), failed("the Ting server's uninit reply is not routed")),
    ];
    for (name, result, expected) in rows {
        assert_eq!(routed_write_result(result, "uninit"), expected, "{name}");
    }
}
