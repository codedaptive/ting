// codechi:test zut
use super::module_path_definition;
use serde_json::json;

#[test]
fn zut_module_path_definition() {
    let definition = module_path_definition();
    let description = definition["description"].as_str().unwrap();
    for token in ["not_indexed in a flat sparse folder", "from the view in a layered one"] {
        assert!(description.contains(token), "{token}");
    }
    let rows = [
        ("/name", json!("module_path")),
        ("/inputSchema/required", json!(["file", "language"])),
        ("/inputSchema/properties/file/type", json!("string")),
        ("/inputSchema/properties/language/type", json!("string")),
        ("/inputSchema/properties/projectPath/type", json!("string")),
        ("/annotations/readOnlyHint", json!(true)),
    ];
    for (pointer, expected) in rows {
        assert_eq!(definition.pointer(pointer), Some(&expected), "{pointer}");
    }
}
