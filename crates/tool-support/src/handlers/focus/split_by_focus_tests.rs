// codechi:test zit
use super::split_by_focus;
use ::shared::NodeKind;
use crate::handlers::test_graph::symbol;

#[test]
fn partitions_stably_without_losing_outside_nodes() {
    let nodes = [
        symbol("a", NodeKind::Function, "a", "src/a.rs", 1),
        symbol("b", NodeKind::Function, "b", "lib/b.rs", 2),
        symbol("c", NodeKind::Function, "c", "src/c.rs", 3),
    ];
    let (inside, outside) = split_by_focus(&nodes, Some(&["src".into()]));
    assert_eq!(
        inside.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
        ["a", "c"]
    );
    assert_eq!(outside[0].id, "b");
    assert_eq!(split_by_focus(&nodes, None), (nodes.to_vec(), vec![]));
    assert_eq!(split_by_focus(&nodes, Some(&[])), (vec![], nodes.to_vec()));
}
