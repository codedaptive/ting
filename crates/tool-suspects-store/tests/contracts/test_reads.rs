use serde_json::{json, Value};
use shared::{Edge, EdgeKind, Node, NodeKind};
use store::{EdgeReads, NameSubstringMatch, NameSubstringOptions, NodeReads, GraphError, StoreError};

#[derive(Default)]
pub(crate) struct FakeReads {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub fail_name: bool,
    pub fail_file: bool,
    pub fail_ids: bool,
    pub fail_edges: bool,
}

impl NodeReads for FakeReads {
    fn node_by_id(&self, id: &str) -> Result<Option<Node>, GraphError> {
        Ok(self.nodes.iter().find(|n| n.id == id).cloned())
    }
    fn nodes_by_ids(&self, ids: &[&str]) -> Result<Vec<Node>, GraphError> {
        if self.fail_ids {
            return Err(GraphError::ReadOnly);
        }
        Ok(self
            .nodes
            .iter()
            .filter(|n| ids.contains(&n.id.as_str()))
            .cloned()
            .collect())
    }
    fn nodes_by_file(&self, file: &str) -> Result<Vec<Node>, GraphError> {
        if self.fail_file {
            return Err(StoreError::InvalidPath {
                path: "file-error".into(),
            }.into());
        }
        Ok(self.nodes.iter().filter(|n| n.file_path == file).cloned().collect())
    }
    fn nodes_by_name(&self, name: &str) -> Result<Vec<Node>, GraphError> {
        if self.fail_name {
            return Err(StoreError::NoIndex {
                path: "name-error".into(),
            }.into());
        }
        Ok(self.nodes.iter().filter(|n| n.name == name).cloned().collect())
    }
    fn nodes_by_qualified_name(&self, _: &str) -> Result<Vec<Node>, GraphError> {
        Ok(vec![])
    }
    fn nodes_by_lower_name(&self, _: &str) -> Result<Vec<Node>, GraphError> {
        Ok(vec![])
    }
    fn nodes_by_kind(&self, _: NodeKind) -> Result<Vec<Node>, GraphError> {
        Ok(vec![])
    }
    fn nodes_by_name_prefix(&self, _: &str, _: usize) -> Result<Vec<Node>, GraphError> {
        Ok(vec![])
    }
    fn nodes_by_name_substring(
        &self,
        _: &str,
        _: &NameSubstringOptions,
    ) -> Result<Vec<NameSubstringMatch>, GraphError> {
        Ok(vec![])
    }
}

impl EdgeReads for FakeReads {
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(vec![])
    }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(vec![])
    }
    fn edges_out_of(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(vec![])
    }
    fn edges_into(&self, _: &[&str], _: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        Ok(vec![])
    }
    fn edges_of_kind(&self, kinds: &[EdgeKind]) -> Result<Vec<Edge>, GraphError> {
        if self.fail_edges {
            return Err(StoreError::InvalidPath {
                path: "edge-error".into(),
            }.into());
        }
        Ok(self
            .edges
            .iter()
            .filter(|e| kinds.is_empty() || kinds.contains(&e.kind))
            .cloned()
            .collect())
    }
}

pub(crate) fn node(id: &str, name: &str, kind: &str, language: &str, file: &str, line: u32) -> Node {
    serde_json::from_value(json!({"id": id, "kind": kind, "name": name,
        "qualifiedName": format!("Q::{name}"), "filePath": file, "language": language,
        "startLine": line, "endLine": line, "startColumn": 0, "endColumn": 0, "updatedAt": 0}))
    .unwrap()
}

pub(crate) fn edge(source: &str, target: &str, metadata: Value, line: u32) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind: EdgeKind::Calls,
        metadata: metadata.as_object().cloned(),
        line: Some(line),
        column: None,
        provenance: None,
    }
}
