//! `dart_prefix_sees`: can a Dart file's `prefix.name` mean a top-level declaration?

use crate::imported_filters::imported_filters;
use resolve_dart_packages::LibraryCx;
use crate::scope_of::scope_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// Whether `prefix.name` written in `from_file` can mean `name` declared at the top level of `decl_file` (fork
/// `dartPrefixSees`, `dart-libraries.ts:761-767`): a library imported `as prefix` exports it, and it is no `_name`.
/// True when no import of the file's library has that prefix, or the library is unknown.
pub fn dart_prefix_sees(
    from_file: &str,
    prefix: &str,
    decl_file: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    LibraryCx::with(ctx, memo, |cx| {
        let Some(scope) = scope_of(from_file, cx) else {
            return true;
        };
        imported_filters(from_file, &scope, prefix, decl_file, cx)
            .is_none_or(|filters| !name.starts_with('_') && filters.iter().any(|f| f.lets(name)))
    })
}
