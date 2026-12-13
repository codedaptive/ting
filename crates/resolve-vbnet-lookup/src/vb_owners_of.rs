//! `vb_owners_of`: the project types a VB.NET type names where it is written.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::vb_types_named_at::vb_types_named_at;
use resolve_vbnet_source::VB_TYPE_KINDS;
use resolve_vbnet_types::{VbType, is_vb_builtin};

/// The project types `t` names where it is written (`vb_types_named_at` over `VB_TYPE_KINDS`): none for an array or a
/// built-in type, `None` when the name leaves different types (fork `ownersOf`, vbnet-receivers.ts:1114-1123).
pub fn vb_owners_of(t: &VbType, ctx: &dyn ResolutionContext) -> Option<Vec<Node>> {
    if t.array || is_vb_builtin(t) {
        return Some(Vec::new());
    }
    let found = vb_types_named_at(t, ctx, &VB_TYPE_KINDS);
    (!found.ambiguous).then_some(found.owners)
}
