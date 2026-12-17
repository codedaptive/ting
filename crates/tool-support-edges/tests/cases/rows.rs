use graph_api::FileWrites;
use graph_data::StoreBatch;
use graph_memory::MemoryGraph;
use serde_json::json;
use shared_model::{Edge, EdgeKind, Node};

pub(super) fn graph(nodes: &[Node], edges: &[Edge]) -> MemoryGraph {
    let graph = MemoryGraph::default();
    graph.write_batch(&StoreBatch { nodes, edges, ..Default::default() }).unwrap();
    graph
}

pub(super) fn node(id: &str, kind: &str, path: &str, start: u32, end: u32) -> Node {
    serde_json::from_value(json!({"id": id, "kind": kind, "name": id, "qualifiedName": id,
        "filePath": path, "language": "rust", "startLine": start, "endLine": end,
        "startColumn": 0, "endColumn": 0, "updatedAt": 0}))
    .unwrap()
}

pub(super) fn edge(source: &str, target: &str, kind: EdgeKind, resolved_by: Option<&str>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: resolved_by.map(|r| json!({"resolvedBy":r}).as_object().unwrap().clone()),
        line: None,
        column: None,
        provenance: None,
    }
}

pub(super) fn ids(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).into()).collect()
}
