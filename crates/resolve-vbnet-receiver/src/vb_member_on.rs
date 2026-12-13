//! `vb_member_on`: a VB.NET member of one name on a type or a project type it inherits.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

use crate::vb_member_found::VbMemberFound;
use resolve_vbnet_lookup::{vb_ancestry, vb_type_parameters_of};
use resolve_vbnet_source::{prefer_vb_project, vb_members_named};
use resolve_vbnet_types::{VbType, vb_substitute};
use resolve_vbnet_kinds::VB_VALUE_KINDS;

/// A member named `name` on one of `owners` (the type `typed` names) or a project type they inherit, with what the
/// type parameters of the type declaring it stand for (fork `memberOn`, vbnet-receivers.ts:1125-1152). It must pass
/// `fits`; with none, a method, or with `with_values` a field, property, constant or variable. The owners' own
/// members are searched first (each owner in `prefer_vb_project` order), then their ancestors'; on one type, the
/// `prefer_vb_project` first of its fitting members. On an owner the arguments are those `typed` writes for its
/// parameters by position; on an ancestor, the ancestry's arguments with those substituted.
pub fn vb_member_on(
    owners: &[Node],
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    with_values: bool,
    typed: Option<&VbType>,
    fits: Option<&dyn Fn(&Node) -> bool>,
) -> Option<VbMemberFound> {
    let default = |n: &Node| n.kind == NodeKind::Method || (with_values && VB_VALUE_KINDS.contains(&n.kind));
    let fits = fits.unwrap_or(&default);
    let owners = prefer_vb_project(owners.to_vec(), r, ctx);
    for level in [0, 1] {
        for owner in &owners {
            let given: HashMap<String, VbType> = vb_type_parameters_of(owner, ctx)
                .into_iter()
                .enumerate()
                .filter_map(|(i, (p, _))| Some((p, typed?.args.as_ref()?.get(i)?.clone())))
                .collect();
            let ancestors = vb_ancestry(owner, ctx);
            let searched = if level == 0 { &ancestors[..ancestors.len().min(1)] } else { ancestors.get(1..).unwrap_or(&[]) };
            for ancestor in searched {
                let fitting = vb_members_named(&ancestor.node, name, ctx).into_iter().filter(|n| fits(n)).collect();
                let Some(node) = prefer_vb_project(fitting, r, ctx).into_iter().next() else {
                    continue;
                };
                let args = if level == 0 {
                    given
                } else {
                    ancestor.args.iter().map(|(p, t)| (p.clone(), vb_substitute(t, &given))).collect()
                };
                return Some(VbMemberFound { node, args });
            }
        }
    }
    None
}
