//! The indexed lexical owner of one family member, when present.
use tool_protocol::ProjectHandle;
use shared_model::{EdgeKind, Node};
pub(crate) fn container_of(project: &dyn ProjectHandle, node: &Node) -> Option<Node> {
    project
        .reader()
        .incoming_edges(&node.id, &[EdgeKind::Contains])
        .first()
        .and_then(|e| project.reader().node_by_id(&e.source))
}
