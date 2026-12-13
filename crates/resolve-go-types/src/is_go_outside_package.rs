//! `is_go_outside_package`: whether a name is a Go file's import of a package from outside the project.

use resolve_base_model::context::ResolutionContext;

use resolve_go_memo::{GoMemo, is_go_outside_import};

/// Whether `name` is `file_path`'s import of a package from outside the project: `context` in
/// `context.WithTimeout(…)` (fork `isGoOutsidePackage`, `src/resolution/name-matcher.ts:3264-3268`). False when no
/// import of the file binds `name`.
pub fn is_go_outside_package(name: &str, file_path: &str, ctx: &dyn ResolutionContext, go: &GoMemo) -> bool {
    go.packages
        .imports(ctx, file_path)
        .iter()
        .find(|i| i.local_name == name)
        .is_some_and(|i| is_go_outside_import(i, file_path, ctx, go))
}
