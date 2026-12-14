//! Interface signatures are members of a shape, not callable implementations.
use tool_protocol::ProjectHandle;
use shared_model::{EdgeKind, Node, NodeKind};
pub fn is_interface_owned_member(project: &dyn ProjectHandle, node: &Node) -> bool {
    matches!(node.kind, NodeKind::Method | NodeKind::Property)
        && project
            .reader()
            .incoming_edges(&node.id, &[EdgeKind::Contains])
            .iter()
            .any(|e| project.reader().node_by_id(&e.source).is_some_and(|n| n.kind == NodeKind::Interface))
}
