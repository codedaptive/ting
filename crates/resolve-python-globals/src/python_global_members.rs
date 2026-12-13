//! The methods a call through a Python module global can reach.

use std::collections::{HashSet, VecDeque};

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

use crate::python_derives_from::python_derives_from;
use crate::python_external_writes::python_external_writes;
use crate::python_global_classes::python_global_classes;
use crate::python_own_global_writes::python_own_global_writes;
use resolve_python_builtins::{python_bases, python_members};

/// Declarations read up the hierarchy before giving up, the fork's bound.
const MAX_DECLARATIONS: usize = 32;

/// What `member` names through module global `global` at `r` (fork `pythonGlobalMembers`, name-matcher.ts:1421-1447):
/// `python_members` of every class the global can hold (`python_global_classes`), each node once. Several targets
/// bind to the nearest declaration every class inherits, whether or not a class overrides it; with no single nearest
/// one, all of them. Nothing when its own module leaves the type unknown, when `r`'s file is a test writer of it (it
/// sees its own double), or when the classes are unknown. The test-writer check is kept for parity: writers exclude
/// the global's own file, and `r` is in that file for the receiver step, so it cannot hold there.
pub(crate) fn python_global_members(
    global: &Node,
    member: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    if python_own_global_writes(global, ctx).is_none()
        || python_external_writes(global, ctx).writers.contains(&r.file_path)
    {
        return Vec::new();
    }
    let Some(classes) = python_global_classes(global, r, ctx) else {
        return Vec::new();
    };
    let mut ids = HashSet::new();
    let targets: Vec<Node> = classes
        .iter()
        .flat_map(|cls| python_members(cls, member, ctx))
        .filter(|n| ids.insert(n.id.clone()))
        .collect();
    if targets.len() <= 1 {
        return targets;
    }
    nearest_shared_declaration(&classes, &targets, member, r, ctx).map_or(targets, |decl| vec![decl])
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
