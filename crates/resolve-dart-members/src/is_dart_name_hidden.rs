//! `is_dart_name_hidden`: does a scope around a Dart reference bind a name?

use resolve_dart_locals::is_dart_locally_bound;
use crate::dart_enclosing_type::dart_enclosing_type;
use crate::is_qualified_member::is_qualified_member;
use resolve_member_types::class_member_type;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// Whether a parameter or local around byte offset `at` of `r`'s file (`is_dart_locally_bound`), or a member of the
/// type `r` is written in, is named `name`: it hides a library-level name there, an import prefix among them, as
/// Dart's scopes nest (fork `isDartNameHidden`, `name-matcher.ts:5315-5320`). A member counts when the type's own
/// lines declare it with a type (`class_member_type`) or a node of its file is qualified `<type>::<name>`.
pub fn is_dart_name_hidden(
    name: &str,
    r: &UnresolvedRef,
    at: usize,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if is_dart_locally_bound(&r.file_path, name, at, ctx, memo) {
        return true;
    }
    dart_enclosing_type(r, ctx).is_some_and(|own| {
        class_member_type(&own, name, ctx).is_some()
            || ctx
                .get_nodes_by_name(name)
                .iter()
                .any(|n| n.file_path == own.file_path && is_qualified_member(&n.qualified_name, &own.qualified_name, name))
    })
}
