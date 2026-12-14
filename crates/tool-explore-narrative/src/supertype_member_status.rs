//! A shared lifecycle base dispatches only members it or an ancestor actually declares.
use tool_protocol::ProjectHandle;
use crate::MemberDeclaration;
use shared_model::{EdgeKind, NodeKind};
use std::collections::HashSet;
fn visit(
    project: &dyn ProjectHandle,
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
    let node = project.reader().node_by_id(id);
    let edges = project.reader().outgoing_edges(id, &[]);
    let mut own = 0;
    for e in &edges {
        if e.kind != EdgeKind::Contains {
            continue;
        }
        if let Some(child) = project.reader().node_by_id(&e.target) {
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
    project: &dyn ProjectHandle,
    type_id: &str,
    name: &str,
    callable: bool,
) -> MemberDeclaration {
    let root = project.reader().node_by_id(type_id);
    let namesakes = root.as_ref().map_or(Vec::new(), |r| {
        project
            .reader()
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
