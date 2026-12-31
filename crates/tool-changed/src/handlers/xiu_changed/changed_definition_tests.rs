// codechi:test zut
use super::changed_definition;
use serde_json::{json, Value};

#[test]
fn zut_changed_definition() {
    let definition = changed_definition();
    for (name, pointer, expected) in [
        ("name", "/name", json!("changed")),
        ("required", "/inputSchema/required", json!(["paths"])),
        (
            "paths type",
            "/inputSchema/properties/paths/type",
            json!("array"),
        ),
        (
            "paths items type",
            "/inputSchema/properties/paths/items/type",
            json!("string"),
        ),
        ("readOnlyHint", "/annotations/readOnlyHint", json!(false)),
    ] {
        assert_eq!(
            definition.pointer(pointer),
            Some(&expected as &Value),
            "{name}"
        );
    }
}
