//! `is_go_qualifier_visible`: whether a Go reference's package qualifier lets it name a Go candidate.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::{Language, Node};

use crate::is_go_external_qualified::is_go_external_qualified;
use crate::is_in_go_qualifier_package::is_in_go_qualifier_package;
use resolve_go_memo::GoMemo;

/// Whether `r` may name `candidate` by its package qualifier: a Go name written through a package from outside the
/// module names nothing in the project, not even a method in the same file (`context.Context` beside
/// `Stream.Context`), and one written through a project package names only that package's symbol (fork
/// `isVisibleAcrossFiles`, `src/resolution/name-matcher.ts:4194-4200`). The check runs before any same-file
/// allowance. True unless both `r` and `candidate` are Go.
pub fn is_go_qualifier_visible(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> bool {
    if r.language != Language::Go || candidate.language != Language::Go {
        return true;
    }
    !is_go_external_qualified(r, ctx, memo) && is_in_go_qualifier_package(candidate, r, ctx, memo)
}
