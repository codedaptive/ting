// codechi:test rit
use super::describe_symbol_node;
use ::shared::Node;
use serde_json::json;

fn node(name: &str, qualified_name: &str, kind: &str, language: &str, path: &str, line: u32) -> Node {
    serde_json::from_value(json!({
        "id": format!("{path}:{name}"), "kind": kind, "name": name, "qualifiedName": qualified_name,
        "filePath": path, "language": language, "startLine": line, "endLine": line + 1,
        "startColumn": 0, "endColumn": 0, "updatedAt": 0,
    }))
    .unwrap()
}

#[test]
fn kind_qualified_name_language_and_location() {
    assert_eq!(
        describe_symbol_node(&node("run", "Left::run", "method", "typescript", "scopes.ts", 3)),
        "method Left::run (typescript) — scopes.ts:3"
    );
}

#[test]
fn an_empty_qualified_name_falls_back_to_the_name_and_line_zero_is_printed() {
    assert_eq!(
        describe_symbol_node(&node("handle", "", "function", "javascript", "a/svc.js", 0)),
        "function handle (javascript) — a/svc.js:0"
    );
}
