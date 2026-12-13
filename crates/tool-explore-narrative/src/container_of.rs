//! The indexed lexical owner of one family member, when present.
use graph::graph::reader::GraphReader;
use shared::{EdgeKind, Node};
use tool_support_project::IndexedProject;
pub(crate) fn container_of(project: &IndexedProject, node: &Node) -> Option<Node> {
    project
        .graph()
        .incoming_edges(&node.id, &[EdgeKind::Contains])
        .first()
        .and_then(|e| project.graph().node_by_id(&e.source))
}
