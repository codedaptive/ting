//! `dart_private_visible`: can a Dart file name another file's `_name`?

use resolve_dart_packages::LibraryCx;
use crate::library_of::library_of;
use crate::members_of::members_of;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;

/// Whether a private `_name` declared in `decl_file` can be named in `from_file`: both are files of one library, the
/// library file and its parts (fork `dartPrivateVisible`, `dart-libraries.ts:806-811`). Dart keeps a `_name` to its
/// library, not its file. Unlike `in_same_dart_library` this needs no pubspec.yaml above the files: a part names its
/// library by a path or a library name. False when the library of `from_file` is unknown.
pub fn dart_private_visible(
    from_file: &str,
    decl_file: &str,
    ctx: &dyn ResolutionContext,
    memo: &ExactNameMemo,
) -> bool {
    from_file == decl_file
        || LibraryCx::with(ctx, memo, |cx| {
            library_of(from_file, cx).is_some_and(|library| members_of(&library, cx).iter().any(|f| f == decl_file))
        })
}
