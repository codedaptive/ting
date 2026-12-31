// codechi:test rit
use std::collections::HashSet;

use super::engine_test_support::{call, hand_store, node};
use super::layered_test_reader::LayeredTestReader;
use super::remove_tracked::remove_tracked;
use ::shared::EdgeKind;
use ::store::{EdgeKey, IndexRead};

#[test]
fn rit_stamped_edges_into_a_removed_file_come_back_as_references_and_the_store_is_untouched() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b1", "b.rs", "helper", 1)];
    let mut unstamped = call("a1", "b1", None);
    unstamped.line = Some(2);
    let edges = [call("a1", "b1", Some("helper")), unstamped];
    let (_dir, store) = hand_store("remove-tracked", &nodes, &edges);
    let (references, _) = remove_tracked(&store, "b.rs", &HashSet::new()).unwrap();
    let found: Vec<(&str, &str)> =
        references.iter().map(|r| (r.from_node_id.as_str(), r.reference_name.as_str())).collect();
    assert_eq!(found, [("a1", "helper")], "the unstamped edge is dropped with its target");
    assert_eq!(store.nodes_by_file("b.rs").unwrap().len(), 1, "the delete is remove_files' write");
    assert_eq!(store.counts().unwrap().edges, 2);
    assert_eq!(store.counts().unwrap().pending_references, 0);
}

#[test]
fn rit_an_edge_from_a_file_this_sync_rewrites_gives_nothing_back() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b1", "b.rs", "helper", 1)];
    let (_dir, store) = hand_store("remove-tracked-rewritten", &nodes, &[call("a1", "b1", Some("helper"))]);
    let rewritten: HashSet<String> = ["a.rs".to_string(), "b.rs".to_string()].into();
    assert_eq!(remove_tracked(&store, "b.rs", &rewritten).unwrap(), (vec![], vec![]));
}

#[test]
fn layered_read_remove_tracked_resurrects_stamped_references() {
    let mut unstamped = call("a1", "b1", None);
    unstamped.line = Some(2);
    let fake = LayeredTestReader {
        nodes: vec![node("a1", "a.rs", "a", 1), node("b1", "b.rs", "helper", 1)],
        edges: vec![call("a1", "b1", Some("helper")), unstamped],
        ..Default::default()
    };
    let reader: &dyn IndexRead = &fake;
    let (references, keys) = remove_tracked(reader, "b.rs", &HashSet::new()).unwrap();
    let found: Vec<(&str, &str)> = references
        .iter()
        .map(|r| (r.from_node_id.as_str(), r.reference_name.as_str()))
        .collect();
    assert_eq!(found, [("a1", "helper")]);
    assert_eq!(keys.len(), 2);
    for line in [1, 2] {
        assert!(keys.contains(&EdgeKey {
            source: "a1".into(),
            target: "b1".into(),
            kind: EdgeKind::Calls,
            line: Some(line),
            col: Some(0),
        }));
    }
}

#[test]
fn rit_a_path_with_nothing_stored_gives_nothing_back() {
    let (_dir, store) = hand_store("remove-tracked-none", &[node("a1", "a.rs", "a", 1)], &[]);
    assert_eq!(remove_tracked(&store, "gone.rs", &HashSet::new()).unwrap(), (vec![], vec![]));
    assert_eq!(store.counts().unwrap().nodes, 1);
}
