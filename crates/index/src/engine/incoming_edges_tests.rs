// codechi:test rit
use std::collections::HashSet;

use super::engine_test_support::{call, hand_store, node};
use super::incoming_edges::incoming_edges;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};
use ::store::{EdgeReads, NameSubstringMatch, NameSubstringOptions, NodeReads, StoreError};

use super::layered_test_reader::LayeredTestReader;

struct NodeEdgeOnly(LayeredTestReader);

impl NodeReads for NodeEdgeOnly {
    fn node_by_id(&self, _: &str) -> Result<Option<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> {
        self.0.nodes_by_ids(ids)
    }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> {
        self.0.nodes_by_file(path)
    }
    fn nodes_by_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> {
        unimplemented!()
    }
    fn nodes_by_name_substring(
        &self,
        _: &str,
        _: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, StoreError> {
        unimplemented!()
    }
}
impl EdgeReads for NodeEdgeOnly {
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        unimplemented!()
    }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        unimplemented!()
    }
    fn edges_out_of(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        unimplemented!()
    }
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.0.edges_into(ids, kinds)
    }
    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.0.edges_of_kind(kinds)
    }
}

#[test]
fn layered_read_incoming_edges_excludes_rewritten_sources() {
    let fake = NodeEdgeOnly(LayeredTestReader {
        nodes: vec![
            node("a1", "a.rs", "a", 1),
            node("c1", "c.rs", "c", 1),
            node("b1", "b.rs", "b", 1),
            node("b2", "b.rs", "other", 2),
        ],
        edges: vec![
            call("a1", "b1", Some("b")),
            call("c1", "b1", Some("b")),
            call("b2", "b1", Some("b")),
            call("ghost", "b2", Some("other")),
        ],
        ..Default::default()
    });
    let (prior, incoming) = incoming_edges(&fake, "b.rs", &HashSet::from(["c.rs".into()])).unwrap();
    assert_eq!(
        prior.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
        ["b1", "b2"]
    );
    assert_eq!(incoming.len(), 1);
    assert_eq!(incoming[0].edge, call("a1", "b1", Some("b")));
    assert_eq!(
        (
            incoming[0].source_file.as_str(),
            incoming[0].source_language
        ),
        ("a.rs", Language::Rust)
    );
}

#[test]
fn rit_only_edges_from_other_files_come_back_with_their_source_file() {
    let nodes = [node("a1", "a.rs", "a", 1), node("b1", "b.rs", "b", 1), node("b2", "b.rs", "c", 3)];
    let edges = [call("a1", "b1", Some("b")), call("b2", "b1", Some("b")), call("ghost", "b2", Some("c"))];
    let (_dir, store) = hand_store("incoming-edges", &nodes, &edges);
    let (prior, incoming) = incoming_edges(&store, "b.rs", &HashSet::new()).unwrap();
    assert_eq!(prior.iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["b1", "b2"]);
    assert_eq!(incoming.len(), 1, "the in-file edge and the one from no stored node are left out: {incoming:?}");
    assert_eq!(incoming[0].edge, edges[0]);
    assert_eq!((incoming[0].source_file.as_str(), incoming[0].source_language), ("a.rs", Language::Rust));
}

#[test]
fn rit_edges_from_a_rewritten_file_are_left_out() {
    let nodes = [node("a1", "a.rs", "a", 1), node("c1", "c.rs", "c", 1), node("b1", "b.rs", "b", 1)];
    let edges = [call("a1", "b1", Some("b")), call("c1", "b1", Some("b"))];
    let (_dir, store) = hand_store("incoming-edges-rewritten", &nodes, &edges);
    let rewritten: HashSet<String> = ["c.rs".to_string()].into();
    let (prior, incoming) = incoming_edges(&store, "b.rs", &rewritten).unwrap();
    assert_eq!(prior.len(), 1);
    let sources: Vec<&str> = incoming.iter().map(|i| i.source_file.as_str()).collect();
    assert_eq!(sources, ["a.rs"]);
}

#[test]
fn rit_a_file_with_nothing_stored_has_nothing_incoming() {
    let (_dir, store) = hand_store("incoming-edges-none", &[node("a1", "a.rs", "a", 1)], &[]);
    let (prior, incoming) = incoming_edges(&store, "new.rs", &HashSet::new()).unwrap();
    assert!(prior.is_empty() && incoming.is_empty());
}
