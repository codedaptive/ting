// codechi:test zut
use super::imports_definition;
use serde_json::json;

#[test]
fn zut_imports_definition() {
    let definition = imports_definition();
    let rows = [
        ("/name", json!("imports")),
        ("/inputSchema/required", json!(["file"])),
        ("/inputSchema/properties/file/type", json!("string")),
        ("/inputSchema/properties/projectPath/type", json!("string")),
        ("/annotations/readOnlyHint", json!(true)),
    ];
    for (pointer, expected) in rows {
        assert_eq!(definition.pointer(pointer), Some(&expected), "{pointer}");
    }
}
