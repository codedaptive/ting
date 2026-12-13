//! `is_go_external_qualified`: whether a Go reference is written through a package from outside the project.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

use crate::go_ref_qualification::go_ref_qualification;
use resolve_go_memo::{GoMemo, is_go_outside_import};

/// Whether `r` is written through an import of a package outside the project's modules (`context.Context`,
/// `http.Handler`, a third-party `gin.H`), or is a call on a variable whose type comes from such a package
/// (`clock.Now()` on a parameter `clock clock.PassiveClock`) (fork `isGoExternalQualified`,
/// `src/resolution/name-matcher.ts:3224-3228`).
pub(crate) fn is_go_external_qualified(r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &GoMemo) -> bool {
    let q = go_ref_qualification(r, ctx, memo);
    q.imported
        .or(q.type_package)
        .is_some_and(|pkg| is_go_outside_import(&pkg, &r.file_path, ctx, memo))
}
