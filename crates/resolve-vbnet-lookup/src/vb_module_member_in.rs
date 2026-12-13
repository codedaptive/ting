//! `vb_module_member_in`: a member of a `Module` declared directly in a namespace.

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Node, NodeKind};

use resolve_vbnet_source::{vb_full_segments, vb_module_members_named};
use resolve_vbnet_kinds::VB_VALUE_KINDS;

/// The first `Module` member named `name` (in `vb_module_members_named`'s order) that is a field, property,
/// constant, variable or method of a `Module` declared directly in namespace `ns` (full segments), which VB.NET reads
/// through the namespace: `Assets.Logo` (fork `moduleMemberIn`, vbnet-receivers.ts:927-932).
pub fn vb_module_member_in(
    ns: &[String],
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<Node> {
    let key = ns.join(".");
    vb_module_members_named(name, r, ctx).into_iter().find(|n| {
        let segments = vb_full_segments(n, ctx);
        (VB_VALUE_KINDS.contains(&n.kind) || n.kind == NodeKind::Method)
            && segments[..segments.len().saturating_sub(2)].join(".") == key
    })
}
