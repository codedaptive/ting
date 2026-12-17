// codechi:test zit
use super::unique_nodes::unique_nodes;
use crate::search::corpus::corpus_test_support::node;

#[test]
fn a_repeated_id_keeps_the_last_node_at_the_first_place() {
    let nodes = [
        node("a", "one", "f"),
        node("b", "two", "f"),
        node("a", "three", "f"),
    ];
    let names: Vec<&str> = unique_nodes(&nodes)
        .iter()
        .map(|n| n.name.as_str())
        .collect();
    assert_eq!(names, ["three", "two"]);
}
