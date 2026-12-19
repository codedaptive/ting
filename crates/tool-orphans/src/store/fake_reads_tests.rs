use std::cell::Cell;
use shared::{Edge, EdgeKind, Node, NodeKind, ReferenceKind, UnresolvedReference};
use ::store::{EdgeReads, NameSubstringMatch, NameSubstringOptions, NodeReads, ReferenceReads, StoreError};
use serde_json::json;

#[derive(Default)]
pub(super) struct Reads {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub failed: Vec<UnresolvedReference>,
    pub calls: Cell<usize>,
}
impl NodeReads for Reads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.nodes.iter().find(|n| n.id == id).cloned()) }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.nodes.iter().filter(|n| ids.contains(&n.id.as_str())).cloned().collect()) }
    fn nodes_by_file(&self, path: &str) -> Result<Vec<Node>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.nodes.iter().filter(|n| n.file_path == path).cloned().collect()) }
    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.nodes.iter().filter(|n| n.name == name).cloned().collect()) }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_kind(&self, kind: NodeKind) -> Result<Vec<Node>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.nodes.iter().filter(|n| n.kind == kind).cloned().collect()) }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, StoreError> { unimplemented!() }
    fn nodes_by_name_substring(&self, _: &str, _: &NameSubstringOptions) -> Result<Vec<NameSubstringMatch>, StoreError> { unimplemented!() }
}
impl EdgeReads for Reads {
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { self.edges_out_of(&[id], kinds) }
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { self.edges_into(&[id], kinds) }
    fn edges_out_of(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.edges.iter().filter(|e| ids.contains(&e.source.as_str()) && (kinds.is_empty() || kinds.contains(&e.kind))).cloned().collect()) }
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.edges.iter().filter(|e| ids.contains(&e.target.as_str()) && (kinds.is_empty() || kinds.contains(&e.kind))).cloned().collect()) }
    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, StoreError> { self.calls.set(self.calls.get()+1); Ok(self.edges.iter().filter(|e| kinds.is_empty() || kinds.contains(&e.kind)).cloned().collect()) }
}
impl ReferenceReads for Reads {
    fn references_from(&self, _: &str, _: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, StoreError> { unimplemented!() }
    fn pending_references_after(&self, _: i64, _: usize, _: Option<bool>) -> Result<Vec<UnresolvedReference>, StoreError> { unimplemented!() }
    fn failed_references_named(&self, tails: &[&str]) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        self.calls.set(self.calls.get()+1);
        Ok(self.failed.iter().filter(|r| tails.contains(&::store::reference_tail::reference_name_tail(&r.reference_name, Some(r.reference_kind.as_str())).as_str())).filter_map(|r| self.nodes.iter().find(|n| n.id == r.from_node_id).map(|n| (r.clone(), n.clone()))).collect())
    }
    fn failed_references_from_nodes(&self, ids: &[&str], kinds: &[ReferenceKind]) -> Result<Vec<UnresolvedReference>, StoreError> {
        self.calls.set(self.calls.get()+1);
        Ok(self.failed.iter().filter(|r| ids.contains(&r.from_node_id.as_str()) && kinds.contains(&r.reference_kind)).cloned().collect())
    }
}
pub(super) fn node(id: &str, name: &str, kind: &str, path: &str) -> Node {
    serde_json::from_value(json!({"id":id,"name":name,"kind":kind,"qualifiedName":name,"filePath":path,"language":"rust","startLine":10,"endLine":20,"startColumn":2,"endColumn":9,"updatedAt":0})).unwrap()
}
pub(super) fn edge(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, line: None, column: None, metadata: None, provenance: None }
}
pub(super) fn reference(from: &str, name: &str, kind: EdgeKind, path: Option<&str>) -> UnresolvedReference {
    UnresolvedReference { from_node_id: from.into(), reference_name: name.into(), reference_kind: ReferenceKind::Edge(kind), line: 14, column: 3, file_path: path.map(str::to_owned), language: Some(shared::Language::Rust), candidates: None, row_id: None, ..Default::default() }
}
pub(super) fn ids(values: &[&str]) -> Vec<String> { values.iter().map(|s| (*s).into()).collect() }
