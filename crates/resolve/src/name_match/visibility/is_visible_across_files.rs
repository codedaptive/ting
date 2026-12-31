use super::is_visible_target_with_rust_checked::is_visible_target_with_rust_checked;
use crate::driver::go::GoMemo;
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

pub(crate) fn is_visible_across_files(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> bool {
    is_visible_target_with_rust_checked(candidate, r, ctx, &RustMemo::default(), go, false)
}
