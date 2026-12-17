// codechi:test zut
use super::bot_frame;
use serde_json::{json, Value};

#[test]
fn a_frame_is_one_compact_json_rpc_request() {
    let frame = bot_frame(3, "tools/list", json!({"cursor": "c"}));
    assert!(!frame.contains('\n'));
    let parsed: Value = serde_json::from_str(&frame).unwrap();
    assert_eq!(
        parsed,
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/list", "params": {"cursor": "c"}})
    );
}
