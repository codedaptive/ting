use shared_model::{Language, Node, NodeKind};

use shared_model::fixtures::node;

pub(super) fn n(id: &str, kind: NodeKind) -> Node {
    Node { end_line: 2, ..node(id, kind, id, id, &format!("src/{id}.rs"), Language::Rust, 1) }
}
