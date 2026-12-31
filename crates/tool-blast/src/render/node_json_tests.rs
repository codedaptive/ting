// codechi:test zit
use super::node_json::node_json;
use crate::test_support::node;
use serde_json::Value;

#[test]
fn keys_follow_the_fork_node_order() {
    let json = serde_json::to_string(&Value::from(node_json(&node(
        "n", "a.rs", "method", "L2-L4",
    ))))
    .unwrap();
    assert_eq!(
        json,
        r#"{"id":"n","name":"n","kind":"method","path":"a.rs","span":"L2-L4"}"#
    );
}
