// codechi:test rit
use std::collections::{BTreeSet, HashSet};

use super::engine_test_support::{call, hand_store, node};
use super::layered_test_reader::LayeredTestReader;
use super::prepare_replacement::prepare_replacement;
use super::replacement_report::ReplacementReport;
use ::shared::{EdgeKind, Node};
use ::store::layer_file::LayerHides;
use ::store::EdgeKey;
use ::store::IndexRead;
use crate::FileBundle;
use crate::FileOutcome;

fn bundle(path: &str, nodes: Vec<Node>) -> FileBundle {
    FileBundle {
        path: path.into(),
        outcome: FileOutcome::Indexed,
        nodes,
        edges: Vec::new(),
        references: Vec::new(),
        record: None,
        errors: Vec::new(),
        text: None,
    }
}

#[test]
fn rit_other_files_edges_follow_their_target_or_become_references_and_the_store_is_untouched() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b-keep", "b.rs", "keep", 1), node("b-gone", "b.rs", "gone", 3)];
    let edges = [call("a1", "b-keep", Some("keep")), call("a1", "b-gone", Some("gone"))];
    let (_dir, store) = hand_store("prepare-replacement", &nodes, &edges);
    let mut new = bundle("b.rs", vec![node("b-keep-moved", "b.rs", "keep", 7)]);
    let (report, _) = prepare_replacement(&store, &mut new, &HashSet::new(), None).unwrap();
    assert_eq!(report, ReplacementReport { edges_reattached: 1, references_resurrected: 1 });
    assert_eq!(store.nodes_by_file("b.rs").unwrap().len(), 2, "the old rows go with the bundle's write, not here");
    assert_eq!(store.edges_out("a1", &[]).unwrap().len(), 2);
    assert_eq!(new.edges, [call("a1", "b-keep-moved", Some("keep"))]);
    assert_eq!(new.references[0].reference_name, "gone");
}

#[test]
fn rit_edges_from_a_file_this_sync_rewrites_are_neither_moved_nor_resurrected() {
    let nodes = [node("a1", "a.rs", "a", 1), node("c1", "c.rs", "c", 1), node("b1", "b.rs", "keep", 1)];
    let edges = [call("a1", "b1", Some("keep")), call("c1", "b1", Some("keep"))];
    let (_dir, store) = hand_store("prepare-replacement-rewritten", &nodes, &edges);
    let mut new = bundle("b.rs", vec![node("b1-moved", "b.rs", "keep", 4)]);
    let rewritten: HashSet<String> = ["b.rs".to_string(), "c.rs".to_string()].into();
    let (report, _) = prepare_replacement(&store, &mut new, &rewritten, None).unwrap();
    assert_eq!(report, ReplacementReport { edges_reattached: 1, references_resurrected: 0 });
    assert_eq!(new.edges, [call("a1", "b1-moved", Some("keep"))], "c.rs's old node goes in this sync");
}

#[test]
fn layered_read_prepare_replacement_reattaches_and_resurrects() {
    let fake = LayeredTestReader {
        nodes: vec![
            node("a1", "a.rs", "a", 1),
            node("b-keep", "b.rs", "keep", 1),
            node("b-gone", "b.rs", "gone", 3),
        ],
        edges: vec![
            call("a1", "b-keep", Some("keep")),
            call("a1", "b-gone", Some("gone")),
        ],
        ..Default::default()
    };
    let reader: &dyn IndexRead = &fake;
    let mut new = bundle("b.rs", vec![node("b-keep-moved", "b.rs", "keep", 7)]);
    let (report, _) = prepare_replacement(reader, &mut new, &HashSet::new(), None).unwrap();
    assert_eq!(
        report,
        ReplacementReport {
            edges_reattached: 1,
            references_resurrected: 1
        }
    );
    assert_eq!(new.edges, [call("a1", "b-keep-moved", Some("keep"))]);
    assert_eq!(new.references.len(), 1);
    assert_eq!(new.references[0].reference_name, "gone");
    assert_eq!(new.references[0].from_node_id, "a1");
}

#[test]
fn rit_on_a_layer_only_a_held_files_edge_is_moved() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b-keep", "b.rs", "keep", 1)];
    let (_dir, store) = hand_store("prepare-replacement-held", &nodes, &[call("a1", "b-keep", Some("keep"))]);
    let hides = LayerHides {
        held_paths: Vec::new(),
        tombstones: Vec::new(),
        pairs: Vec::new(),
        hidden_edges: Vec::new(),
        hidden_references: Vec::new(),
    };
    let moved = call("a1", "b-keep-moved", Some("keep"));
    let own = EdgeKey::from(&call("a1", "b-keep", Some("keep")));
    for (message, held, edges, edges_reattached, obsolete) in [
        ("the caller's file is held", BTreeSet::from(["a.rs".to_string()]), vec![moved], 1, vec![own]),
        ("the caller's file is below", BTreeSet::new(), vec![], 0, vec![]),
    ] {
        let mut new = bundle("b.rs", vec![node("b-keep-moved", "b.rs", "keep", 7)]);
        let (report, keys) = prepare_replacement(&store, &mut new, &HashSet::new(), Some((&held, &hides))).unwrap();
        assert_eq!(report, ReplacementReport { edges_reattached, references_resurrected: 0 }, "{message}");
        assert_eq!(keys, obsolete, "{message}");
        assert_eq!(new.edges, edges, "{message}");
        assert!(new.references.is_empty(), "{message}");
    }
}

#[test]
fn rit_a_new_file_adds_nothing() {
    let (_dir, store) = hand_store("prepare-replacement-new", &[node("a1", "a.rs", "a", 1)], &[]);
    let mut new = bundle("new.rs", vec![node("n1", "new.rs", "n", 1)]);
    assert_eq!(prepare_replacement(&store, &mut new, &HashSet::new(), None).unwrap(), (ReplacementReport::default(), vec![]));
    assert!(new.edges.is_empty() && new.references.is_empty());
    assert_eq!(store.counts().unwrap().nodes, 1);
}

#[test]
fn only_incoming_keys_whose_target_id_disappears_are_obsolete() {
    let reader = LayeredTestReader {
        nodes: vec![node("a1", "a.rs", "a", 1), node("b1", "b.rs", "b", 1)],
        edges: vec![call("a1", "b1", Some("b"))],
        ..Default::default()
    };
    let old = EdgeKey {
        source: "a1".into(),
        target: "b1".into(),
        kind: EdgeKind::Calls,
        line: Some(1),
        col: Some(0),
    };
    for (id, expected) in [("b1", vec![]), ("b2", vec![old])] {
        let mut new = bundle("b.rs", vec![node(id, "b.rs", "b", 2)]);
        let (_, keys) = prepare_replacement(&reader, &mut new, &HashSet::new(), None).unwrap();
        assert_eq!(keys, expected, "replacement id {id}");
    }
}
