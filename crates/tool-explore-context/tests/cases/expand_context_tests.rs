use shared::{Edge, EdgeKind, Language, Node, NodeKind};

use ::tool_support_project::test_project::node;

pub(super) fn n(id: &str, kind: NodeKind) -> Node {
    node(id, kind, &format!("src/{id}.rs"), Language::Rust)
}
pub(super) fn edge(a: &str, b: &str, kind: EdgeKind) -> Edge {
    Edge { source: a.into(), target: b.into(), kind, line: None, column: None, provenance: None, metadata: None }
}
