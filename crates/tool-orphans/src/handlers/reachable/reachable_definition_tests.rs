// codechi:test zut
use super::reachable_definition;
use serde_json::{json, Value};

#[test]
fn zut_reachable_definition() {
    let definition = reachable_definition();
    for (name, pointer, expected) in [
        ("name", "/name", json!("reachable")),
        ("required", "/inputSchema/required", json!(["symbol"])),
        ("symbol property", "/inputSchema/properties/symbol/type", json!("string")),
        ("format enum", "/inputSchema/properties/format/enum", json!(["json"])),
        ("format default", "/inputSchema/properties/format/default", json!("json")),
        ("read-only", "/annotations/readOnlyHint", json!(true)),
    ] {
        assert_eq!(definition.pointer(pointer), Some(&expected as &Value), "{name}");
    }
}
