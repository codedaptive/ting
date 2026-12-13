//! `is_go_locally_bound`: whether a Go reference's name is a parameter or local where it is written.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use crate::go_ref_local_decl::go_ref_local_decl;
use resolve_go_memo::GoMemo;

/// Whether `r`'s name is a parameter or local of the function around it, which shadows every declaration of its
/// package: `init := func(t *testing.T) {…}` then `init(t)` (fork `isGoLocallyBound`,
/// `src/resolution/name-matcher.ts:3404-3406`).
pub fn is_go_locally_bound(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &GoMemo) -> bool {
    go_ref_local_decl(&r.reference_name, r, ctx, memo).is_some()
}
