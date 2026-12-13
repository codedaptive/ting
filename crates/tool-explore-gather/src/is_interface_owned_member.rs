//! Interface signatures are members of a shape, not callable implementations.
use graph::graph::reader::GraphReader;
use shared::{EdgeKind, Node, NodeKind};
use tool_support_project::IndexedProject;
pub fn is_interface_owned_member(project: &IndexedProject, node: &Node) -> bool {
    matches!(node.kind, NodeKind::Method | NodeKind::Property)
        && project
            .graph()
            .incoming_edges(&node.id, &[EdgeKind::Contains])
            .iter()
            .any(|e| project.graph().node_by_id(&e.source).is_some_and(|n| n.kind == NodeKind::Interface))
}
