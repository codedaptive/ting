use ::resolve_base::context::ResolutionContext;
use crate::driver::go::GoMemo;
use crate::name_match::exact_name_filters::is_cross_file_reachable;
use crate::name_match::ExactNameMemo;
use crate::name_match::visibility::is_lexically_reachable;
use crate::name_match::visibility::is_visible_across_files_with_rust;
use crate::rust::RustMemo;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

pub(super) fn is_fuzzy_survivor(
    only: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    rust: &RustMemo,
    exact: &ExactNameMemo,
    go: &GoMemo,
) -> bool {
    is_visible_across_files_with_rust(only, r, ctx, rust, go)
        && is_cross_file_reachable(only, r, ctx, exact)
        && is_lexically_reachable(only, r, ctx)
}
