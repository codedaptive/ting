//! `dart_prefixed_decls`: the top-level Dart declarations an import prefix brings in by name.

use resolve_dart_scope::is_dart_library_decl;
use resolve_dart_library::dart_prefix_sees;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The top-level Dart declarations named `name` that the imports written with `prefix` bring into the library of
/// `r`'s file (fork `dartPrefixedDecls`, `name-matcher.ts:5284-5286`): each `is_dart_library_decl` that
/// `dart_prefix_sees` lets `prefix.name` mean, in the order the index holds them.
pub fn dart_prefixed_decls(
    prefix: &str,
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> Vec<Node> {
    ctx.get_nodes_by_name(name)
        .into_iter()
        .filter(|n| is_dart_library_decl(n) && dart_prefix_sees(&r.file_path, prefix, &n.file_path, name, ctx, memo))
        .collect()
}
