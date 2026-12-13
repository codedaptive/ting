//! `is_dart_top_level_visible`: can a Dart name written without a receiver mean a library's declaration?

use crate::is_dart_library_decl::is_dart_library_decl;
use resolve_dart_library::dart_library_sees;
use resolve_dart_library::dart_prefix_sees;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Whether a Dart name written without a receiver — a call, a type — can mean `candidate` when it is declared at the
/// top level of a library (fork `isDartTopLevelVisible`, `name-matcher.ts:5207-5212`): the caller's own library
/// declares it, or a library the caller imports without a prefix exports it (`dart_library_sees`). A name written
/// through an import prefix (`p.Report`) means only what the imports with that prefix export (`dart_prefix_sees`).
/// Anything not declared at a library's top level is visible.
pub(crate) fn is_dart_top_level_visible(
    candidate: &Node,
    r: &UnresolvedRef,
    prefix: Option<&str>,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if !is_dart_library_decl(candidate) {
        return true;
    }
    match prefix {
        None => dart_library_sees(&r.file_path, &candidate.file_path, &candidate.name, ctx, memo),
        Some(prefix) => dart_prefix_sees(&r.file_path, prefix, &candidate.file_path, &candidate.name, ctx, memo),
    }
}
