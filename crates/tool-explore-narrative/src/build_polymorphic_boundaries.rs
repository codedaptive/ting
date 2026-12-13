//! Report a named method's real implementing family, not unrelated classes sharing a lifecycle base.
use crate::{container_of, supertype_member_status, MemberDeclaration};
use graph::graph::reader::GraphReader;
use graph::graph::type_hierarchy::count_implementers;
use shared::{EdgeKind, Node, NodeKind};
use std::collections::HashSet;
use tool_explore_flow::ExploreFlow;
use tool_support_project::IndexedProject;
pub(crate) fn build_polymorphic_boundaries(project: &IndexedProject, flow: &ExploreFlow) -> String {
    let classy = |kind| {
        matches!(
            kind,
            NodeKind::Class | NodeKind::Struct | NodeKind::Interface | NodeKind::Trait | NodeKind::Protocol
        )
    };
    let path = flow.chain.iter().map(|s| s.node.id.as_str()).collect::<HashSet<_>>();
    let mut notes = Vec::new();
    let mut seen = HashSet::new();
    for (token, family) in &flow.families {
        if notes.len() >= 3 {
            break;
        }
        if family.len() < 8
            || flow
                .token_nodes
                .iter()
                .find(|(t, _)| t == token)
                .is_some_and(|(_, ids)| ids.iter().any(|id| path.contains(id.as_str())))
        {
            continue;
        }
        let Some(first) = family.first() else {
            continue;
        };
        let callable = matches!(first.kind, NodeKind::Method | NodeKind::Function);
        let mut supers: Vec<(Node, usize, Vec<Node>)> = Vec::new();
        for m in family.iter().take(40) {
            let Some(owner) = container_of(project, m).filter(|n| classy(n.kind)) else {
                continue;
            };
            for e in project.graph().outgoing_edges(&owner.id, &[EdgeKind::Extends, EdgeKind::Implements]) {
                let Some(s) =
                    project.graph().node_by_id(&e.target).filter(|n| classy(n.kind) && n.name.len() >= 3)
                else {
                    continue;
                };
                if let Some((_, count, targets)) = supers.iter_mut().find(|(n, _, _)| n.id == s.id) {
                    *count += 1;
                    if targets.len() < 6 {
                        targets.push(m.clone());
                    }
                } else {
                    supers.push((s, 1, vec![m.clone()]));
                }
            }
        }
        let mut best: Option<(Node, usize, Vec<Node>)> = None;
        for (node, support, targets) in supers {
            if support < 2 {
                continue;
            }
            let count = count_implementers(project.graph(), &node.id);
            if count < 8
                || best.as_ref().is_some_and(|(_, n, _)| count <= *n)
                || supertype_member_status(project, &node.id, &first.name, callable) == MemberDeclaration::Absent
            {
                continue;
            }
            best = Some((node, count, targets));
        }
        let Some((node, count, targets)) = best else {
            continue;
        };
        if !seen.insert(node.id.clone()) {
            continue;
        }
        let examples = targets
            .iter()
            .take(4)
            .map(|m| {
                let owner = container_of(project, m);
                let display = owner.as_ref().map_or_else(
                    || {
                        if m.qualified_name.is_empty() {
                            m.name.clone()
                        } else {
                            m.qualified_name.clone()
                        }
                    },
                    |c| format!("{}.{}", c.name, m.name),
                );
                let mark = owner.as_ref().is_some_and(|c| flow.named.iter().any(|n| n.name == c.name));
                format!(
                    "`{display}` ({}:{}){}",
                    m.file_path,
                    m.start_line,
                    if mark { " ← you named this" } else { "" }
                )
            })
            .collect::<Vec<_>>();
        let more =
            if count > examples.len() { format!(" +{} more", count - examples.len()) } else { String::new() };
        notes.push(format!("- `{token}` → runtime dispatch to **{count}** types implementing `{}` — the static path ends here, the target is chosen at runtime. e.g. {}{more}",node.name,examples.join(", ")));
    }
    if notes.is_empty() {
        String::new()
    } else {
        format!("**Interface dispatch (a named method has many implementations)**\n\n{}\n\n> The method above is dispatched at runtime to one of the listed implementations (a registry / plugin / strategy interface) — there is no single static caller→callee edge; the implementations ARE the continuations. To follow one, run explore on a listed target.\n",notes.join("\n"))
    }
}
