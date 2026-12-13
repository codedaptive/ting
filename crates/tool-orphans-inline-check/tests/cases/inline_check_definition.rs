use tool_orphans_inline_check::inline_check_definition;
use serde_json::json;

#[test]
fn zut_inline_check_definition() {
    let definition = inline_check_definition();
    let rows = [
        ("/name", json!("inline_check")),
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
