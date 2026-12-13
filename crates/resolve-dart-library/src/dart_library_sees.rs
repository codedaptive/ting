//! `dart_library_sees`: can a Dart file name a top-level declaration without a prefix?

use crate::imported_filters::imported_filters;
use resolve_dart_packages::LibraryCx;
use crate::scope_of::scope_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// Whether the library of `from_file` can name `name`, declared at the top level of `decl_file`, without a prefix
/// (fork `dartLibrarySees`, `dart-libraries.ts:747-754`): `decl_file` is one of the library's own files, or a library
/// it imports unprefixed exports the name, `show` / `hide` and `export` chains followed. A `_name` never crosses a
/// library. True when the library of `from_file` cannot be established (`scope_of`).
pub fn dart_library_sees(
    from_file: &str,
    decl_file: &str,
    name: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    if from_file == decl_file {
        return true;
    }
    LibraryCx::with(ctx, memo, |cx| {
        let Some(scope) = scope_of(from_file, cx) else {
            return true;
        };
        if scope.own.contains(decl_file) {
            return true;
        }
        !name.starts_with('_')
            && imported_filters(from_file, &scope, "", decl_file, cx).unwrap_or_default().iter().any(|f| f.lets(name))
    })
}
