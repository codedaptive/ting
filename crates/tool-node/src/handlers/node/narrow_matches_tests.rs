// codechi:test rit
use ::shared::Node;
use ::shared::NodeKind;
use ::tool_support::handlers::test_graph::symbol;

use super::narrow_matches::narrow_matches;

fn polls() -> Vec<Node> {
    vec![
        symbol("a", NodeKind::Method, "poll", "src/Harness.rs", 153),
        symbol("b", NodeKind::Method, "poll", "src/harness.rs", 300),
        symbol("c", NodeKind::Method, "poll", "src/task.rs", 10),
    ]
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn file_then_line_narrow_and_a_miss_is_ignored() {
    assert_eq!(
        ids(&narrow_matches(polls(), Some("HARNESS.rs"), None)),
        ["a", "b"]
    );
    assert_eq!(
        ids(&narrow_matches(polls(), Some("harness"), Some(154.0))),
        ["a"]
    );
    assert_eq!(
        ids(&narrow_matches(polls(), Some("harness"), Some(250.0))),
        ["b"]
    );
    assert_eq!(
        ids(&narrow_matches(polls(), Some("nowhere.rs"), None)),
        ["a", "b", "c"]
    );
    assert_eq!(ids(&narrow_matches(polls(), None, Some(11.0))), ["c"]);
}
