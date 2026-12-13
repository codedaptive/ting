//! `prefer_own_dart_library`: a Dart library's own declaration shadows imported namesakes.

use crate::is_dart_library_decl::is_dart_library_decl;
use resolve_dart_library::in_same_dart_library;
use resolve_visibility::is_lexically_reachable;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The candidates left once a library's own top-level declaration shadows every import of its name (fork
/// `preferOwnDartLibrary`, `name-matcher.ts:5253-5258`): with two or more top-level declarations among them, those in
/// the reference's library (`in_same_dart_library`) that it can reach lexically (a function nested in another body is
/// not the library's) are the only top-level ones kept, when there are any. Other candidates stay.
pub(crate) fn prefer_own_dart_library(
    candidates: Vec<Node>,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Vec<Node> {
    if candidates.iter().filter(|n| is_dart_library_decl(n)).count() < 2 {
        return candidates;
    }
    let own: Vec<bool> = candidates
        .iter()
        .map(|n| {
            is_dart_library_decl(n)
                && in_same_dart_library(&r.file_path, &n.file_path, ctx, memo)
                && is_lexically_reachable(n, r, ctx)
        })
        .collect();
    if !own.contains(&true) {
        return candidates;
    }
    candidates.into_iter().zip(own).filter(|(n, own)| *own || !is_dart_library_decl(n)).map(|(n, _)| n).collect()
}
