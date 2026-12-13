use graph_synthesis::is_synthesized;
use serde_json::json;
use shared_model::{Edge, EdgeKind};

#[test]
fn only_a_non_null_top_level_marker_counts() {
    let mut edge = Edge {
        source: "a".into(), target: "b".into(), kind: EdgeKind::Calls,
        metadata: None, line: None, column: None, provenance: None,
    };
    assert!(!is_synthesized(&edge));
    for (key, value, expected) in [
        ("other", json!({"synthesizedBy": "pass"}), false),
        ("synthesizedBy", json!(null), false),
        ("synthesizedBy", json!(false), true),
        ("synthesizedBy", json!(0), true),
        ("synthesizedBy", json!("pass"), true),
    ] {
        edge.metadata = Some([(key.into(), value)].into_iter().collect());
        assert_eq!(is_synthesized(&edge), expected);
    }
}
