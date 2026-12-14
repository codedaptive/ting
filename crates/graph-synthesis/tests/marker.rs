use graph_synthesis::is_synthesized;
use serde_json::json;

#[test]
fn only_a_non_null_top_level_marker_counts() {
    assert!(!is_synthesized(None));
    for (key, value, expected) in [
        ("other", json!({"synthesizedBy": "pass"}), false),
        ("synthesizedBy", json!(null), false),
        ("synthesizedBy", json!(false), true),
        ("synthesizedBy", json!(0), true),
        ("synthesizedBy", json!("pass"), true),
    ] {
        let metadata = [(key.into(), value)].into_iter().collect();
        assert_eq!(is_synthesized(Some(&metadata)), expected);
    }
}
