// codechi:test zit
use super::fake_store_reads_tests::{ids, node, Reads};
use super::{store_over, BlastNode, BlastStore};

#[test]
fn store_over_uses_the_supplied_reads_for_nodes_by_ids() {
    let first = Reads {
        nodes: vec![node("item", "function", "first.rs", 2, 4)],
        ..Default::default()
    };
    let second = Reads {
        nodes: vec![node("item", "method", "second.rs", 5, 9)],
        ..Default::default()
    };
    assert_eq!(store_over(&first).nodes_by_ids(&ids(&["item"])).unwrap(), vec![BlastNode {
        id: "item".into(), name: "item".into(), kind: "function".into(), path: "first.rs".into(), span: "L2-L4".into(),
    }]);
    assert_eq!(store_over(&second).nodes_by_ids(&ids(&["item"])).unwrap(), vec![BlastNode {
        id: "item".into(), name: "item".into(), kind: "method".into(), path: "second.rs".into(), span: "L5-L9".into(),
    }]);
}
