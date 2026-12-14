//! Checks for the graph read by the blast walk.
use crate::{BlastNode, BlastStore, IncomingEdge};
use std::collections::{BTreeSet, HashMap};

/// Build a file, two overlapping definitions and a caller, then check all six queries.
pub fn blast_store<S: BlastStore>(make: impl FnOnce(Vec<BlastNode>, Vec<IncomingEdge>) -> S) {
    let node = |id: &str, path: &str, kind: &str, span: &str| BlastNode {
        id: id.into(), name: id.into(), path: path.into(), kind: kind.into(), span: span.into(),
    };
    let file = node("file:a.rs", "a.rs", "file", "L1-L9");
    let outer = node("outer", "a.rs", "class", "L1-L8");
    let inner = node("inner", "a.rs", "method", "L3-L5");
    let caller = node("caller", "b.rs", "function", "L1-L4");
    let edge = IncomingEdge {
        source: caller.id.clone(), target: inner.id.clone(), kind: "calls".into(), questionable: true,
    };
    let store = make(vec![inner.clone(), caller, outer.clone(), file.clone()], vec![edge.clone()]);
    assert_eq!(store.file_node("a.rs").unwrap(), Some(file));
    assert_eq!(store.file_node("b.rs").unwrap(), None);
    assert_eq!(store.symbols_overlapping("a.rs", 5, 5).unwrap(), [outer, inner.clone()]);
    assert!(store.symbols_overlapping("a.rs", 9, 10).unwrap().is_empty());
    let ids = ["missing".to_string(), "inner".to_string()];
    assert_eq!(store.nodes_by_ids(&ids).unwrap(), [inner]);
    assert_eq!(store.incoming_edges(&ids, &["calls"]).unwrap(), [edge]);
    assert!(store.incoming_edges(&ids, &["imports"]).unwrap().is_empty());
    assert!(store.incoming_edges(&ids, &[]).unwrap().is_empty());
    assert_eq!(store.in_degree(&ids).unwrap(), HashMap::from([("inner".into(), 1)]));
    assert_eq!(store.incoming_source_paths(&ids).unwrap(),
        HashMap::from([("inner".into(), BTreeSet::from(["b.rs".into()]))]));
}
