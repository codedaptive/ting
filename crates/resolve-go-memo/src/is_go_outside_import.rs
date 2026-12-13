//! `is_go_outside_import`: whether a Go import names a package from outside the project's modules.

use resolve_base_model::context::ResolutionContext;

use resolve_go_packages::GoImport;
use crate::go_memo::GoMemo;

/// Whether `imp`, imported from `file_path`, names a package no project module declares: the standard library or a
/// third-party module. A relative or `/internal/` path is the project's own whether a module maps it or not, since Go
/// lets only its own module tree import an internal package (fork `isGoOutsideImport`,
/// `src/resolution/name-matcher.ts:3235-3238`).
pub fn is_go_outside_import(
    imp: &GoImport,
    file_path: &str,
    ctx: &dyn ResolutionContext,
    memo: &GoMemo,
) -> bool {
    !(imp.source.starts_with('.')
        || imp.source.contains("/internal/")
        || memo.packages.package_dir(ctx, &imp.source, file_path).is_some())
}
