use super::is_name_pick_eligible_with_rust::is_name_pick_eligible_with_rust;
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

pub(super) fn is_name_pick_eligible(node: &Node, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> bool {
    is_name_pick_eligible_with_rust(node, r, ctx, &RustMemo::default())
}
