//! `is_fuzzy_survivor`: whether the fuzzy matcher's one survivor may be taken.

use resolve_base_model::context::ResolutionContext;
use resolve_go_memo::GoMemo;
use resolve_visibility::is_lexically_reachable;
use resolve_visibility::is_visible_across_files;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Whether `only`, the one candidate left on the fuzzy path, may answer `r`: the reference's file can name it
/// (`is_visible_across_files`, reading Go package clauses through the caller's `go` memo; `is_cross_file_reachable`,
/// read through the caller's `exact` memo, fork name-matcher.ts:32193) and its scope reaches it
/// (`is_lexically_reachable`). These checks sit on the one survivor, never on the candidate set: dropping an
/// unreachable namesake from a crowd would leave a lone guess and hand it every call of the name (vite's `resolve`,
/// #1709).
pub(crate) fn is_fuzzy_survivor(
    only: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    languages: &[&dyn resolve_language_api::LanguageResolver],
    go: &GoMemo,
) -> bool {
    is_visible_across_files(only, r, ctx, go)
        && languages.iter().find(|l| l.languages().contains(&only.language)).is_none_or(|l| l.reachable(only, r, ctx))
        && is_lexically_reachable(only, r, ctx)
}
