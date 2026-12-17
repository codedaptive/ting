// codechi:test zut
use super::result_reply;
use serde_json::json;

#[test]
fn echoes_the_id_and_carries_the_result() {
    assert_eq!(
        result_reply(json!(7), json!({})),
        json!({"jsonrpc": "2.0", "id": 7, "result": {}})
    );
    assert_eq!(
        result_reply(json!("a"), json!([])),
        json!({"jsonrpc": "2.0", "id": "a", "result": []})
    );
}
