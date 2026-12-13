//! `in_same_dart_library`: is a file one of a Dart file's library?

use resolve_dart_packages::LibraryCx;
use crate::scope_of::scope_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// Whether `decl_file` is a file of the library `from_file` belongs to (fork `inSameDartLibrary`,
/// `dart-libraries.ts:792-796`); false when that library is unknown (`scope_of`).
pub fn in_same_dart_library(
    from_file: &str,
    decl_file: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    from_file == decl_file
        || LibraryCx::with(ctx, memo, |cx| scope_of(from_file, cx).is_some_and(|scope| scope.own.contains(decl_file)))
}
