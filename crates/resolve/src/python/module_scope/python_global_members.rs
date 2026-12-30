use std::collections::{HashSet, VecDeque};

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

use super::python_derives_from;
use crate::python::class_members::{python_bases, python_members};

const MAX_DECLARATIONS: usize = 32;

pub(crate) fn python_global_members(
    classes: &[Node],
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    let mut ids = HashSet::new();
    let targets: Vec<Node> = classes
        .iter()
        .flat_map(|cls| python_members(cls, member, ctx))
        .filter(|n| ids.insert(n.id.clone()))
        .collect();
    if targets.len() <= 1 {
        return targets;
    }
    nearest_shared_declaration(classes, &targets, member, r, ctx).map_or(targets, |decl| vec![decl])
}

/// The one nearest declaration of `member` that every class of `classes` inherits (or is): the targets' owners and
/// their bases' declarations, breadth first, up to 32; `None` when no single one is nearest.
fn nearest_shared_declaration(
    classes: &[Node],
    targets: &[Node],
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let owner = |n: &Node| {
        ctx.get_nodes_in_file(&n.file_path)
            .into_iter()
            .find(|c| c.kind == NodeKind::Class && n.qualified_name == format!("{}::{member}", c.qualified_name))
    };
    let mut declarations: Vec<(Node, Node)> = Vec::new();
    let mut queue: VecDeque<Node> = targets.iter().cloned().collect();
    while declarations.len() < MAX_DECLARATIONS {
        let Some(decl) = queue.pop_front() else { break };
        let Some(cls) = owner(&decl) else { continue };
        if declarations.iter().any(|(d, _)| d.id == decl.id) {
            continue;
        }
        queue.extend(python_bases(&cls, ctx).iter().flat_map(|base| python_members(base, member, ctx)));
        declarations.push((decl, cls));
    }
    let inherits = |cls: &Node, base: &Node| cls.id == base.id || python_derives_from(cls, base, r, ctx);
    let shared: Vec<&(Node, Node)> = declarations
        .iter()
        .filter(|(_, cls)| classes.iter().all(|c| inherits(c, cls)))
        .collect();
    let mut nearest = shared
        .iter()
        .filter(|(_, cls)| shared.iter().all(|(_, other)| inherits(cls, other)));
    match (nearest.next(), nearest.next()) {
        (Some((decl, _)), None) => Some(decl.clone()),
        _ => None,
    }
}
