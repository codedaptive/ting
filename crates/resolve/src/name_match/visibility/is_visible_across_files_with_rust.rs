use super::is_visible_target_with_rust_checked::is_visible_target_with_rust_checked;
use crate::driver::go::GoMemo;
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

pub(crate) fn is_visible_across_files_with_rust(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    rust: &RustMemo,
    go: &GoMemo,
) -> bool {
    is_visible_target_with_rust_checked(candidate, r, ctx, rust, go, false)
}
