// codechi:test zut
use super::references_definition;
use serde_json::json;

#[test]
fn zut_references_definition() {
    let definition = references_definition();
    let rows = [
        ("/name", json!("references")),
        ("/inputSchema/required", json!(["symbol"])),
        ("/inputSchema/properties/symbol/type", json!("string")),
        ("/inputSchema/properties/format/enum", json!(["json"])),
        ("/inputSchema/properties/projectPath/type", json!("string")),
        ("/annotations/readOnlyHint", json!(true)),
    ];
    for (pointer, expected) in rows {
        assert_eq!(definition.pointer(pointer), Some(&expected), "{pointer}");
    }
}
