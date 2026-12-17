// codechi:test zut
use super::parse_check_definition;
use serde_json::json;

#[test]
fn zut_parse_check_definition() {
    let definition = parse_check_definition();
    let rows = [
        ("name", "/name", json!("parse_check")),
        ("schema type", "/inputSchema/type", json!("object")),
        ("required", "/inputSchema/required", json!(["path", "content"])),
        ("project path", "/inputSchema/properties/projectPath", ::tool_support::handlers::project_path_property()),
        ("path", "/inputSchema/properties/path/type", json!("string")),
        ("content", "/inputSchema/properties/content/type", json!("string")),
        ("annotations", "/annotations", ::tool_support::handlers::read_only_annotations()),
    ];
    let failures: Vec<_> = rows.iter().filter_map(|(name, pointer, expected)| {
        let actual = definition.pointer(pointer);
        (actual != Some(expected)).then(|| format!("{name}: expected {expected}, got {actual:?}"))
    }).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
