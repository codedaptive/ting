// codechi:test zut
use serde_json::json;

use super::marked_stale;

#[test]
fn marked_stale_lists_distinct_paths_in_answer_order() {
    for (answer, expected) in [
        (json!({"file": "top.rs", "stale": true}), vec!["top.rs"]),
        (
            json!({"files": [
                {"file": "b.rs", "stale": true},
                {"file": "fresh.rs", "stale": false},
                {"file": 42, "stale": true},
                {"file": "a.rs", "stale": true}
            ]}),
            vec!["b.rs", "a.rs"],
        ),
        (
            json!({"file": "top.rs", "stale": true, "files": [
                {"file": "other.rs", "stale": true},
                {"file": "top.rs", "stale": true}
            ]}),
            vec!["top.rs", "other.rs"],
        ),
        (json!({"file": "fresh.rs", "stale": false}), vec![]),
        (json!({"file": "unknown.rs"}), vec![]),
        (json!({}), vec![]),
    ] {
        assert_eq!(marked_stale(&answer), expected, "{answer}");
    }
}
