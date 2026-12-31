// codechi:test rit
use std::cell::Cell;

use serde_json::json;
use shared::{Edge, EdgeKind, Node, NodeKind};
use store::{EdgeReads, NameSubstringMatch, NameSubstringOptions, NodeReads, StoreError};

#[derive(Default)]
pub(super) struct Reads {
    pub(super) nodes: Vec<Node>,
    pub(super) edges: Vec<Edge>,
    pub(super) edge_calls: Cell<usize>,
}

impl NodeReads for Reads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> { Ok(self.nodes.iter().find(|n| n.id == id).cloned()) }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> { Ok(self.nodes.iter().filter(|n| ids.contains(&n.id.as_str())).cloned().collect()) }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> { Ok(self.nodes.iter().filter(|n| n.file_path == path).cloned().collect()) }
    fn nodes_by_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_name_substring(&self, _: &str, _: &NameSubstringOptions) -> Result<Vec<NameSubstringMatch>, StoreError> { unimplemented!() }
}

impl EdgeReads for Reads {
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { unimplemented!() }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { unimplemented!() }
    fn edges_out_of(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { unimplemented!() }
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> {
        self.edge_calls.set(self.edge_calls.get() + 1);
        Ok(self.edges.iter().filter(|e| ids.contains(&e.target.as_str()) && (kinds.is_empty() || kinds.contains(&e.kind))).cloned().collect())
    }
    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { Ok(self.edges.iter().filter(|e| kinds.is_empty() || kinds.contains(&e.kind)).cloned().collect()) }
}

pub(super) fn node(id: &str, kind: &str, path: &str, start: u32, end: u32) -> Node {
    serde_json::from_value(json!({"id": id, "kind": kind, "name": id, "qualifiedName": id,
        "filePath": path, "language": "rust", "startLine": start, "endLine": end,
        "startColumn": 0, "endColumn": 0, "updatedAt": 0})).unwrap()
}

pub(super) fn edge(source: &str, target: &str, kind: EdgeKind, resolved_by: Option<&str>) -> Edge {
    Edge { source: source.into(), target: target.into(), kind,
        metadata: resolved_by.map(|r| json!({"resolvedBy":r}).as_object().unwrap().clone()),
        line: None, column: None, provenance: None }
}

pub(super) fn ids(values: &[&str]) -> Vec<String> { values.iter().map(|v| (*v).into()).collect() }

#[test]
fn edges_of_kind_filters_by_kind_in_stored_order() {
    let reads = Reads {
        edges: vec![
            edge("d", "b", EdgeKind::Calls, None),
            edge("a", "c", EdgeKind::References, None),
            edge("a", "b", EdgeKind::Calls, None),
            edge("b", "b", EdgeKind::Calls, None),
        ],
        ..Default::default()
    };

    let calls = reads.edges_of_kind(&[EdgeKind::Calls]).unwrap();
    let all = reads.edges_of_kind(&[]).unwrap();
    let absent = reads.edges_of_kind(&[EdgeKind::Contains]).unwrap();

    assert_eq!(reads.edge_calls.get(), 0);
    assert_eq!(
        calls.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect::<Vec<_>>(),
        vec![("d", "b"), ("a", "b"), ("b", "b")]
    );
    assert_eq!(
        all.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect::<Vec<_>>(),
        vec![("d", "b"), ("a", "c"), ("a", "b"), ("b", "b")]
    );
    assert!(absent.is_empty());
}
