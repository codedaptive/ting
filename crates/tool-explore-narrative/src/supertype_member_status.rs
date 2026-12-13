//! A shared lifecycle base dispatches only members it or an ancestor actually declares.
use crate::MemberDeclaration;
use graph::graph::reader::GraphReader;
use shared::{EdgeKind, NodeKind};
use std::collections::HashSet;
use tool_support_project::IndexedProject;
fn visit(
    project: &IndexedProject,
    id: &str,
    name: &str,
    callable: bool,
    depth: usize,
    seen: &mut HashSet<String>,
    saw: &mut bool,
    opaque: &mut bool,
) -> bool {
    if !seen.insert(id.into()) {
        return false;
    }
    let node = project.graph().node_by_id(id);
    let edges = project.graph().outgoing_edges(id, &[]);
    let mut own = 0;
    for e in &edges {
        if e.kind != EdgeKind::Contains {
            continue;
        }
        if let Some(child) = project.graph().node_by_id(&e.target) {
            if child.name == name {
                return true;
            }
            if !callable || matches!(child.kind, NodeKind::Method | NodeKind::Function) {
                own += 1;
            }
        }
    }
    if own > 0 {
        *saw = true;
    } else if node.is_some_and(|n| matches!(n.kind, NodeKind::Interface | NodeKind::Protocol | NodeKind::Trait)) {
        *opaque = true;
    }
    depth < 3
        && edges
            .iter()
            .filter(|e| matches!(e.kind, EdgeKind::Extends | EdgeKind::Implements))
            .any(|e| visit(project, &e.target, name, callable, depth + 1, seen, saw, opaque))
}
pub(crate) fn supertype_member_status(
    project: &IndexedProject,
    type_id: &str,
    name: &str,
    callable: bool,
) -> MemberDeclaration {
    let root = project.graph().node_by_id(type_id);
    let namesakes = root.as_ref().map_or(Vec::new(), |r| {
        project
            .graph()
            .nodes_by_name(&r.name)
            .into_iter()
            .filter(|n| {
                n.language == r.language
                    && matches!(
                        n.kind,
                        NodeKind::Class
                            | NodeKind::Struct
                            | NodeKind::Interface
                            | NodeKind::Trait
                            | NodeKind::Protocol
                    )
            })
            .collect()
    });
    let mut seen = HashSet::new();
    let (mut saw, mut opaque) = (false, false);
    if visit(project, type_id, name, callable, 0, &mut seen, &mut saw, &mut opaque)
        || namesakes.iter().any(|n| visit(project, &n.id, name, callable, 0, &mut seen, &mut saw, &mut opaque))
    {
        MemberDeclaration::Declared
    } else if saw && !opaque {
        MemberDeclaration::Absent
    } else {
        MemberDeclaration::Unknown
    }
}
