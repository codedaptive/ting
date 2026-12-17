// codechi:test rit
use super::orphaned_by_definition;
use serde_json::{json, Value};

#[test]
fn zut_orphaned_by_definition() {
    let definition = orphaned_by_definition();
    for (name, pointer, expected) in [
        ("name", "/name", json!("orphaned_by")),
        ("required", "/inputSchema/required", json!(["symbols"])),
        ("symbols type", "/inputSchema/properties/symbols/type", json!("array")),
        ("symbols items", "/inputSchema/properties/symbols/items/type", json!("string")),
        ("symbols non-empty", "/inputSchema/properties/symbols/minItems", json!(1)),
        ("format enum", "/inputSchema/properties/format/enum", json!(["json"])),
        ("format default", "/inputSchema/properties/format/default", json!("json")),
        ("projectPath", "/inputSchema/properties/projectPath/type", json!("string")),
        ("read-only", "/annotations/readOnlyHint", json!(true)),
    ] {
        assert_eq!(definition.pointer(pointer), Some(&expected as &Value), "{name}");
    }
    let description = definition["description"].as_str().unwrap_or_default();
    assert!(description.contains("one step"), "{description}");
}
