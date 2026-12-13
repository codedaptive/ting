//! `vb_member_around`: the member a receiver-less VB.NET name reads where it is written.

use std::collections::HashMap;

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Node, NodeKind};

use crate::vb_member_found::VbMemberFound;
use resolve_vbnet_lookup::vb_ancestry;
use resolve_vbnet_source::{vb_members_named, vb_module_members_named, vb_types_around};
use resolve_vbnet_kinds::VB_VALUE_KINDS;

/// The member a receiver-less `name` reads at `r` (fork `memberAround`, vbnet-receivers.ts:1026-1041): the first field,
/// property, constant, variable or method named `name` of a type around the reference (innermost first) or of one it
/// inherits (nearest first), with what that type's parameters stand for there; else the first such member of a
/// `Module` (`vb_module_members_named`), with none.
pub(crate) fn vb_member_around(name: &str, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<VbMemberFound> {
    let fits = |n: &Node| VB_VALUE_KINDS.contains(&n.kind) || n.kind == NodeKind::Method;
    for around in vb_types_around(&r.file_path, r.line, ctx) {
        for ancestor in vb_ancestry(&around, ctx) {
            if let Some(node) = vb_members_named(&ancestor.node, name, ctx).into_iter().find(|n| fits(n)) {
                return Some(VbMemberFound { node, args: ancestor.args });
            }
        }
    }
    let node = vb_module_members_named(name, r, ctx).into_iter().find(|n| fits(n))?;
    Some(VbMemberFound { node, args: HashMap::new() })
}
