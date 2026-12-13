//! `vb_call_on_value`: what a VB.NET call on a value of a known type reaches.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use shared_model::{EdgeKind, Node};

use crate::vb_extension_for::vb_extension_for;
use resolve_vbnet_receiver::vb_member_on;
use resolve_vbnet_types::VbType;

/// A call of `method` on a value of type `t`, `owners` being the project types `t` names (none for an outside type)
/// (fork `callOnValue`, vbnet-receivers.ts:1384-1408): the method the type has or inherits at 0.9 by instance method;
/// else a field or property it indexes (`x.Items(0)`, which VB.NET writes as a call), read as a `references` edge at
/// 0.9, `None` when that member is the reading node; else the extension method `vb_extension_for` finds.
pub(crate) fn vb_call_on_value(
    t: &VbType,
    owners: &[Node],
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    is_std_method: &dyn Fn(&str) -> bool,
) -> Option<ResolvedRef> {
    if !owners.is_empty() {
        if let Some(own) = vb_member_on(owners, method, r, ctx, false, Some(t), None) {
            return Some(ResolvedRef::new(r, &own.node.id, 0.9, ResolvedBy::InstanceMethod));
        }
        if let Some(indexed) = vb_member_on(owners, method, r, ctx, true, Some(t), None) {
            if indexed.node.id == r.from_node_id {
                return None;
            }
            let mut read = ResolvedRef::new(r, &indexed.node.id, 0.9, ResolvedBy::InstanceMethod);
            read.edge_kind = Some(EdgeKind::References);
            return Some(read);
        }
    }
    vb_extension_for(t, owners, method, r, ctx, is_std_method)
}
