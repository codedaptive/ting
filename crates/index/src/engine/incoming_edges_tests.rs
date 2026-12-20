// codechi:test rit
use std::collections::HashSet;

use super::engine_test_support::{call, node};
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
