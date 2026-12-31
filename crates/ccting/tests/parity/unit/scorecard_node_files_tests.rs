// codechi:test zut
use std::collections::HashMap;

use serde_json::json;

use crate::scorecard::node_files;

#[test]
fn zut_node_files() {
    for (answer, expected) in [
        (
            json!({"nodes": [
                {"id": "a", "filePath": "a.rs"},
                {"id": "b", "filePath": "b.rs"}
            ]}),
            HashMap::from([("a", "a.rs"), ("b", "b.rs")]),
        ),
        (json!({"id": "missing"}), HashMap::new()),
        (
            json!([
                {"id": "a", "filePath": "first.rs"},
                {"id": "a", "filePath": "second.rs"}
            ]),
            HashMap::from([("a", "first.rs")]),
        ),
    ] {
        assert_eq!(node_files(&answer), expected, "{answer}");
    }
}
