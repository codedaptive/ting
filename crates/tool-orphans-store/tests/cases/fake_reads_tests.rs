use graph_api::{FileWrites, ReferenceWrites};
use graph_data::{ReferenceKey, StoreBatch};
use graph_memory::MemoryGraph;
use shared_model::{Edge, EdgeKind, Node, ReferenceKind, UnresolvedReference};
use serde_json::json;

#[derive(Default)]
pub(crate) struct Reads {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub failed: Vec<UnresolvedReference>,
}

impl Reads {
    pub fn graph(&self) -> MemoryGraph {
        let graph = MemoryGraph::default();
        graph.write_batch(&StoreBatch {
            nodes: &self.nodes, edges: &self.edges, references: &self.failed, files: &[],
        }).unwrap();
        let keys = self.failed.iter().map(ReferenceKey::from).collect::<Vec<_>>();
        graph.park_references_by_key(&keys).unwrap();
        graph
    }
}

pub(crate) fn node(id: &str, name: &str, kind: &str, path: &str) -> Node {
    serde_json::from_value(json!({"id":id,"name":name,"kind":kind,"qualifiedName":name,"filePath":path,"language":"rust","startLine":10,"endLine":20,"startColumn":2,"endColumn":9,"updatedAt":0})).unwrap()
}
pub(crate) fn edge(source: &str, target: &str, kind: EdgeKind) -> Edge {
    Edge { source: source.into(), target: target.into(), kind, line: None, column: None, metadata: None, provenance: None }
}
pub(crate) fn reference(from: &str, name: &str, kind: EdgeKind, path: Option<&str>) -> UnresolvedReference {
    UnresolvedReference { from_node_id: from.into(), reference_name: name.into(), reference_kind: ReferenceKind::Edge(kind), line: 14, column: 3, file_path: path.map(str::to_owned), language: Some(shared_model::Language::Rust), candidates: None, row_id: None }
}
pub(crate) fn ids(values: &[&str]) -> Vec<String> { values.iter().map(|s| (*s).into()).collect() }
