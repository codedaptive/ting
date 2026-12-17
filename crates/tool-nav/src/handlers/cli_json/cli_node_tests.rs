// codechi:test rit
use super::cli_node;
use ::shared::{Node, NodeKind};
use ::tool_support::handlers::test_graph::symbol;
use serde_json::Value;

#[test]
fn name_kind_path_and_start_line_in_the_clis_order() {
    let cases: [(&str, Node, &str); 2] = [
        (
            "function",
            symbol("a.rs:f", NodeKind::Function, "f", "src/a.rs", 7),
            r#"{"name":"f","kind":"function","filePath":"src/a.rs","startLine":7}"#,
        ),
        (
            "method",
            symbol("b.rs:m", NodeKind::Method, "m", "b.rs", 1),
            r#"{"name":"m","kind":"method","filePath":"b.rs","startLine":1}"#,
        ),
    ];
    for (label, node, expected) in cases {
        let actual = serde_json::to_string(&Value::Object(cli_node(&node))).unwrap();
        assert_eq!(actual, expected, "{label}");
    }
}
