//! `vb_module_members_named`: the members of one name of the project's `Module`s.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node};

use crate::prefer_vb_project::prefer_vb_project;
use resolve_vbnet_kinds::is_vb_module;

/// The VB.NET nodes named `name`, case aside, whose owner (the qualified name up to its last `::`, not empty) is a
/// `Module`, which code reaches without a qualifier; ordered by `prefer_vb_project` (fork `moduleMembersNamed`,
/// vbnet-receivers.ts:510-517).
pub fn vb_module_members_named(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<Node> {
    let members = ctx
        .shared_nodes_by_lower_name(&name.to_lowercase())
        .iter()
        .filter(|n| {
            n.language == Language::Vbnet
                && n.qualified_name
                    .rfind("::")
                    .is_some_and(|cut| cut > 0 && is_vb_module(&n.qualified_name[..cut], ctx))
        })
        .cloned()
        .collect();
    prefer_vb_project(members, r, ctx)
}
