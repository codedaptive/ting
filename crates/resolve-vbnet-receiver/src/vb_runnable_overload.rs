//! `vb_runnable_overload`: the overload of a VB.NET method that runs where it is named without parentheses.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node, NodeKind};

use resolve_vbnet_binding::vb_takes_no_arguments;
use resolve_vbnet_source::{VB_TYPE_KINDS, vb_members_named, vb_project_of};

/// The overload of `member` (a method) VB.NET runs where `r` names it without parentheses (fork `runnableOverload`,
/// vbnet-receivers.ts:1626-1646): among the methods of its name on its owning type in its project, never the member
/// the reference is in, those that take no arguments (all of them when none does); `member` itself when it is among
/// them, else the first. `member` when it has no other overload; `None` when the only one is the member the reference
/// is in.
pub fn vb_runnable_overload(member: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<Node> {
    let owner = member.qualified_name.rfind("::").filter(|&cut| cut > 0).and_then(|cut| {
        ctx.get_nodes_by_qualified_name(&member.qualified_name[..cut])
            .into_iter()
            .find(|n| n.language == Language::Vbnet && VB_TYPE_KINDS.contains(&n.kind))
    });
    let project = vb_project_of(&member.file_path, ctx);
    let others: Vec<Node> = owner
        .map(|owner| vb_members_named(&owner, &member.name, ctx))
        .unwrap_or_default()
        .into_iter()
        .filter(|n| {
            n.kind == NodeKind::Method && vb_project_of(&n.file_path, ctx) == project && n.id != r.from_node_id
        })
        .collect();
    if others.is_empty() {
        return (member.id != r.from_node_id).then(|| member.clone());
    }
    let runnable: Vec<Node> = others.iter().filter(|n| vb_takes_no_arguments(n, ctx)).cloned().collect();
    let pool = if runnable.is_empty() { others } else { runnable };
    pool.iter().find(|n| n.id == member.id).or_else(|| pool.first()).cloned()
}
