// codechi:test rit
use super::definition_node;
use ::shared::{Node, NodeKind};
use ::tool_support::handlers::test_graph::symbol;
use serde_json::Value;

#[test]
fn compact_node_then_id_qualified_name_and_language() {
    let cases: [(&str, Node, &str); 2] = [
        (
            "qualified name is the name",
            symbol("a.rs:f", NodeKind::Function, "f", "src/a.rs", 7),
            r#"{"name":"f","kind":"function","filePath":"src/a.rs","startLine":7,"id":"a.rs:f","qualifiedName":"f","language":"rust"}"#,
        ),
        (
            "qualified name differs",
            Node { qualified_name: "Shape::area".into(), ..symbol("s.rs:area", NodeKind::Method, "area", "s.rs", 3) },
            r#"{"name":"area","kind":"method","filePath":"s.rs","startLine":3,"id":"s.rs:area","qualifiedName":"Shape::area","language":"rust"}"#,
        ),
    ];
    for (label, node, expected) in cases {
        let actual = serde_json::to_string(&Value::Object(definition_node(&node))).unwrap();
        assert_eq!(actual, expected, "{label}");
    }
}
